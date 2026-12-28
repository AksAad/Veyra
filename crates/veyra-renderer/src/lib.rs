//! One top-down DIB per visible surface. GDI+ writes premultiplied pixels for DWM.
use std::ptr::null_mut;
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Gdi::*, GdiPlus::*},
        UI::WindowsAndMessaging::*,
    },
    core::w,
};
const GEIST: &[u8] = include_bytes!("../../../assets/Geist-Medium.ttf");
const PARGB: i32 = 0x000e200b;

pub struct Engine {
    token: usize,
    collection: *mut GpFontCollection,
    face: *mut GpFontFamily,
    icons: *mut GpFontFamily,
}
impl Engine {
    pub fn start() -> Result<Self, &'static str> {
        unsafe {
            let mut token = 0;
            let input = GdiplusStartupInput {
                GdiplusVersion: 1,
                SuppressExternalCodecs: 1,
                ..Default::default()
            };
            if GdiplusStartup(&mut token, &input, null_mut()) != 0 {
                return Err("GDI+ startup failed");
            }
            let mut e = Self {
                token,
                collection: null_mut(),
                face: null_mut(),
                icons: null_mut(),
            };
            let mut found = 0;
            // GDI+ owns entries returned from the private collection. Clone
            // the family before taking responsibility for its destruction.
            let mut borrowed = null_mut();
            if GdipNewPrivateFontCollection(&mut e.collection) != 0
                || GdipPrivateAddMemoryFont(e.collection, GEIST.as_ptr().cast(), GEIST.len() as i32)
                    != 0
                || GdipGetFontCollectionFamilyList(e.collection, 1, &mut borrowed, &mut found) != 0
                || found != 1
                || GdipCloneFontFamily(borrowed, &mut e.face) != 0
            {
                return Err("Could not load Geist");
            }
            if GdipCreateFontFamilyFromName(w!("Segoe Fluent Icons"), null_mut(), &mut e.icons) != 0
                && GdipCreateFontFamilyFromName(w!("Segoe MDL2 Assets"), null_mut(), &mut e.icons)
                    != 0
            {
                return Err("System icons unavailable");
            }
            Result::Ok(e)
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            for f in [self.face, self.icons] {
                if !f.is_null() {
                    GdipDeleteFontFamily(f);
                }
            }
            if !self.collection.is_null() {
                GdipDeletePrivateFontCollection(&mut self.collection);
            }
            GdiplusShutdown(self.token);
        }
    }
}
#[derive(Clone, Copy)]
pub struct Paint(pub f32, pub u32, pub bool);
pub struct Surface<'a> {
    engine: &'a Engine,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    image: *mut GpBitmap,
    g: *mut GpGraphics,
    size: SIZE,
    scale: f32,
}
impl<'a> Surface<'a> {
    pub fn new(
        engine: &'a Engine,
        width: i32,
        height: i32,
        scale: f32,
    ) -> Result<Self, &'static str> {
        let cx = (width as f32 * scale).ceil() as i32;
        let cy = (height as f32 * scale).ceil() as i32;
        if !(1..=8192).contains(&cx) || !(1..=4096).contains(&cy) {
            return Err("Invalid dimensions");
        }
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return Err("No display context");
            }
            let mut s = Self {
                engine,
                dc,
                dib: null_mut(),
                old: null_mut(),
                image: null_mut(),
                g: null_mut(),
                size: SIZE { cx, cy },
                scale,
            };
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: cx,
                    biHeight: -cy,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut data = null_mut();
            s.dib = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
            if s.dib.is_null() {
                return Err("No bitmap");
            }
            s.old = SelectObject(dc, s.dib);
            if s.old.is_null()
                || GdipCreateBitmapFromScan0(cx, cy, cx * 4, PARGB, data.cast(), &mut s.image) != 0
                || GdipGetImageGraphicsContext(s.image.cast(), &mut s.g) != 0
            {
                return Err("No graphics surface");
            }
            GdipSetPageUnit(s.g, UnitPixel);
            GdipScaleWorldTransform(s.g, scale, scale, MatrixOrderPrepend);
            GdipSetSmoothingMode(s.g, SmoothingModeAntiAlias);
            GdipSetTextRenderingHint(s.g, TextRenderingHintAntiAliasGridFit);
            GdipSetInterpolationMode(s.g, InterpolationModeHighQualityBicubic);
            Result::Ok(s)
        }
    }
    pub fn clear(&self) {
        unsafe {
            GdipGraphicsClear(self.g, 0);
        }
    }
    pub fn dimensions(&self) -> (i32, i32) {
        (self.size.cx, self.size.cy)
    }
    /// Export just the rendered layer for visual regression tests.
    pub fn snapshot(&self, file: &str) -> bool {
        let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
        let path: Vec<_> = file.encode_utf16().chain([0]).collect();
        unsafe {
            GdipFlush(self.g, FlushIntentionSync);
            GdipSaveImageToFile(self.image.cast(), path.as_ptr(), &png, std::ptr::null()) == 0
        }
    }
    pub fn rect(&self, [x, y, w, h]: [f32; 4], radius: f32, color: u32) {
        unsafe {
            let mut brush = null_mut();
            let mut path = null_mut();
            if GdipCreateSolidFill(color, &mut brush) != 0 {
                return;
            }
            if GdipCreatePath(FillModeWinding, &mut path) == 0 {
                let d = (2. * radius).min(w).min(h);
                for (u, v, a) in [
                    (x, y, 180.),
                    (x + w - d, y, 270.),
                    (x + w - d, y + h - d, 0.),
                    (x, y + h - d, 90.),
                ] {
                    GdipAddPathArc(path, u, v, d, d, a, 90.);
                }
                GdipClosePathFigure(path);
                GdipFillPath(self.g, brush.cast(), path);
                GdipDeletePath(path);
            }
            GdipDeleteBrush(brush.cast());
        }
    }
    pub fn text(&self, b: [f32; 4], s: &str, p: Paint) {
        self.label(b, s, p, self.engine.face)
    }
    pub fn glyph(&self, b: [f32; 4], s: &str, size: f32, c: u32) {
        self.label(b, s, Paint(size, c, true), self.engine.icons)
    }
    fn label(
        &self,
        [x, y, w, h]: [f32; 4],
        s: &str,
        Paint(size, color, center): Paint,
        face: *mut GpFontFamily,
    ) {
        unsafe {
            let mut font = null_mut();
            let mut brush = null_mut();
            let mut format = null_mut();
            if GdipCreateFont(face, size, FontStyleRegular, UnitPixel, &mut font) != 0 {
                return;
            }
            if GdipCreateSolidFill(color, &mut brush) == 0 {
                if GdipCreateStringFormat(StringFormatFlagsNoWrap, 0, &mut format) == 0 {
                    if center {
                        GdipSetStringFormatAlign(format, StringAlignmentCenter);
                    }
                    GdipSetStringFormatLineAlign(format, StringAlignmentCenter);
                    GdipSetStringFormatTrimming(format, StringTrimmingEllipsisCharacter);
                    let text: Vec<_> = s.encode_utf16().collect();
                    let bounds = RectF {
                        X: x,
                        Y: y,
                        Width: w,
                        Height: h,
                    };
                    GdipDrawString(
                        self.g,
                        text.as_ptr(),
                        text.len() as i32,
                        font,
                        &bounds,
                        format,
                        brush.cast(),
                    );
                    GdipDeleteStringFormat(format);
                }
                GdipDeleteBrush(brush.cast());
            }
            GdipDeleteFont(font);
        }
    }
    /// # Safety
    /// The caller owns a live icon for the duration of this call.
    pub unsafe fn icon(&self, icon: HICON, x: f32, y: f32, size: f32) {
        unsafe {
            let mut image = null_mut();
            if !icon.is_null() && GdipCreateBitmapFromHICON(icon, &mut image) == 0 {
                GdipDrawImageRect(self.g, image.cast(), x, y, size, size);
                GdipDisposeImage(image.cast());
            }
        }
    }
    /// # Safety
    /// hwnd must be a live layered window owned by this UI thread.
    pub unsafe fn present(&self, hwnd: HWND, x: i32, y: i32) -> bool {
        unsafe {
            GdipFlush(self.g, FlushIntentionSync);
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &POINT { x, y },
                &self.size,
                self.dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            ) != 0
        }
    }
    pub fn dip(&self, px: i32) -> f32 {
        px as f32 / self.scale
    }
}
impl Drop for Surface<'_> {
    fn drop(&mut self) {
        unsafe {
            if !self.g.is_null() {
                GdipDeleteGraphics(self.g);
            }
            if !self.image.is_null() {
                GdipDisposeImage(self.image.cast());
            }
            if !self.old.is_null() {
                SelectObject(self.dc, self.old);
            }
            if !self.dib.is_null() {
                DeleteObject(self.dib);
            }
            DeleteDC(self.dc);
        }
    }
}
