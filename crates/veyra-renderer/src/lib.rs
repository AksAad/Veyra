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
const PARGB: i32 = 0x000e200b;

pub struct Engine {
    token: usize,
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
                face: null_mut(),
                icons: null_mut(),
            };
            let families = [
                w!("Futura"),
                w!("Futura PT"),
                w!("Futura Std"),
                w!("Futura Now Text"),
                w!("Futura BT"),
                w!("Futura Md BT"),
                w!("Futura Book"),
                w!("Century Gothic"),
                w!("Tw Cen MT"),
                w!("Segoe UI"),
            ];
            for name in families {
                let mut candidate = null_mut();
                if GdipCreateFontFamilyFromName(name, null_mut(), &mut candidate) == 0
                    && !candidate.is_null()
                {
                    e.face = candidate;
                    break;
                }
            }
            if e.face.is_null() {
                return Err("No usable Windows font");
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
    pixels: *mut u8,
    underlay: Vec<u8>,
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
                pixels: null_mut(),
                underlay: Vec::new(),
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
            s.pixels = data.cast();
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
            GdipSetTextRenderingHint(s.g, TextRenderingHintAntiAlias);
            GdipSetInterpolationMode(s.g, InterpolationModeHighQualityBicubic);
            Result::Ok(s)
        }
    }
    pub fn clear(&self) {
        unsafe {
            GdipGraphicsClear(self.g, 0);
        }
    }
    // The DIB owns a top-down, tightly packed BGRA buffer. Only this UI
    // thread draws into it. Synchronize GDI+ before touching its memory.
    pub fn cache_background(&mut self) {
        let len = (self.size.cx * self.size.cy * 4) as usize;
        if len > 16 * 1024 * 1024 {
            return;
        }
        self.underlay.resize(len, 0);
        unsafe {
            GdipFlush(self.g, FlushIntentionSync);
            std::ptr::copy_nonoverlapping(self.pixels, self.underlay.as_mut_ptr(), len);
        }
    }
    pub fn restore_background(&mut self) -> bool {
        if self.underlay.is_empty() {
            return false;
        }
        unsafe {
            GdipFlush(self.g, FlushIntentionSync);
            std::ptr::copy_nonoverlapping(self.underlay.as_ptr(), self.pixels, self.underlay.len());
        }
        true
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
    pub fn glass_fill(&self, b: [f32; 4], r: f32, from: u32, to: u32) {
        unsafe {
            GdipSetCompositingMode(self.g, CompositingModeSourceCopy);
        }
        self.gradient(b, r, from, to);
        unsafe {
            GdipSetCompositingMode(self.g, CompositingModeSourceOver);
        }
    }
    pub fn rect(&self, [x, y, w, h]: [f32; 4], radius: f32, color: u32) {
        self.gradient([x, y, w, h], radius, color, color);
    }
    pub fn gradient(&self, [x, y, w, h]: [f32; 4], radius: f32, color: u32, end: u32) {
        if w <= 0. || h <= 0. {
            return;
        }
        unsafe {
            let mut brush: *mut GpBrush = null_mut();
            let mut path = null_mut();
            let area = RectF {
                X: x,
                Y: y,
                Width: w,
                Height: h,
            };
            let status = if color == end {
                GdipCreateSolidFill(color, (&mut brush as *mut *mut GpBrush).cast())
            } else {
                GdipCreateLineBrushFromRect(
                    &area,
                    color,
                    end,
                    LinearGradientModeForwardDiagonal,
                    WrapModeTileFlipXY,
                    (&mut brush as *mut *mut GpBrush).cast(),
                )
            };
            if status != 0 {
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
    pub fn stroke(&self, points: &[[f32; 2]], width: f32, color: u32) {
        unsafe {
            let mut pen = null_mut();
            if GdipCreatePen1(color, width, UnitPixel, &mut pen) == 0 {
                for pair in points.windows(2) {
                    GdipDrawLine(self.g, pen, pair[0][0], pair[0][1], pair[1][0], pair[1][1]);
                }
                GdipDeletePen(pen);
            }
        }
    }
    pub fn arc(&self, [x, y, d]: [f32; 3], value: f32, width: f32, color: u32) {
        unsafe {
            let mut pen = null_mut();
            if GdipCreatePen1(color, width, UnitPixel, &mut pen) == 0 {
                GdipDrawArc(self.g, pen, x, y, d, d, -90., 360. * value.clamp(0., 1.));
                GdipDeletePen(pen);
            }
        }
    }
    pub fn transform(&self, x: f32, y: f32, k: f32) {
        unsafe {
            GdipResetWorldTransform(self.g);
            GdipScaleWorldTransform(self.g, self.scale, self.scale, MatrixOrderPrepend);
            GdipTranslateWorldTransform(self.g, x, y, MatrixOrderPrepend);
            GdipScaleWorldTransform(self.g, k, k, MatrixOrderPrepend);
        }
    }
    pub fn text(&self, b: [f32; 4], s: &str, p: Paint) {
        self.label(b, s, p, self.engine.face, p.0 >= 14.)
    }
    pub fn strong(&self, b: [f32; 4], s: &str, p: Paint) {
        self.label(b, s, p, self.engine.face, true)
    }
    pub fn glyph(&self, b: [f32; 4], s: &str, size: f32, c: u32) {
        self.label(b, s, Paint(size, c, true), self.engine.icons, false)
    }
    fn label(
        &self,
        [x, y, w, h]: [f32; 4],
        s: &str,
        Paint(size, color, center): Paint,
        face: *mut GpFontFamily,
        bold: bool,
    ) {
        unsafe {
            let mut font = null_mut();
            let mut brush = null_mut();
            let mut format = null_mut();
            let size = if face == self.engine.face {
                size + if size <= 13. { 0.7 } else { 0. }
            } else {
                size
            };
            if GdipCreateFont(
                face,
                size,
                if bold {
                    FontStyleBold
                } else {
                    FontStyleRegular
                },
                UnitPixel,
                &mut font,
            ) != 0
                && GdipCreateFont(face, size, FontStyleRegular, UnitPixel, &mut font) != 0
            {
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
            // FromHICON discards alpha on some packaged-app icons. Prefer
            // their native 32-bit DIB and keep the legacy mask fallback.
            let mut desc = ICONINFO::default();
            if GetIconInfo(icon, &mut desc) != 0 {
                let mut bm = BITMAP::default();
                let ok = GetObjectW(
                    desc.hbmColor,
                    size_of::<BITMAP>() as i32,
                    (&mut bm as *mut BITMAP).cast(),
                ) != 0;
                let (w, h) = (bm.bmWidth, bm.bmHeight);
                let mut drawn = false;
                if ok && bm.bmBitsPixel == 32 && (1..=512).contains(&w) && (1..=512).contains(&h) {
                    let mut data = vec![0u8; (w * h * 4) as usize];
                    let mut info = BITMAPINFO {
                        bmiHeader: BITMAPINFOHEADER {
                            biSize: size_of::<BITMAPINFOHEADER>() as u32,
                            biWidth: w,
                            biHeight: -h,
                            biPlanes: 1,
                            biBitCount: 32,
                            ..Default::default()
                        },
                        ..Default::default()
                    };
                    let mut image = null_mut();
                    if GetDIBits(
                        self.dc,
                        desc.hbmColor,
                        0,
                        h as u32,
                        data.as_mut_ptr().cast(),
                        &mut info,
                        DIB_RGB_COLORS,
                    ) == h
                        && data.as_chunks::<4>().0.iter().any(|p| p[3] != 0)
                        && GdipCreateBitmapFromScan0(w, h, w * 4, PARGB, data.as_ptr(), &mut image)
                            == 0
                    {
                        drawn = GdipDrawImageRect(self.g, image.cast(), x, y, size, size) == 0;
                        GdipDisposeImage(image.cast());
                    }
                }
                for bitmap in [desc.hbmColor, desc.hbmMask] {
                    if !bitmap.is_null() {
                        DeleteObject(bitmap);
                    }
                }
                if drawn {
                    return;
                }
            }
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
