//! DWM owns the blur. The separate click-through window sits directly beneath
//! the input/foreground layer. No screenshot or desktop pixel readback.
use super::*;
use windows::{
    System::DispatcherQueueController,
    UI::Composition::{
        CompositionBackdropBrush, Compositor, ContainerVisual, Desktop::DesktopWindowTarget,
    },
    Win32::System::WinRT::{Composition::ICompositorDesktopInterop, *},
    core::{Interface, Result as WinResult},
};
use windows_numerics::{Vector2, Vector3};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;

pub fn start() -> Option<DispatcherQueueController> {
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(DefWindowProcW),
            hInstance: GetModuleHandleW(null()),
            lpszClassName: w!("Veyra.Glass"),
            ..Default::default()
        };
        RegisterClassW(&class);
        CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })
        .ok()
    }
}
struct Host(HWND);
impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}
pub struct Glass {
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    brush: CompositionBackdropBrush,
    compositor: Compositor,
    host: Host,
    prior: Vec<[f32; 5]>,
    position: Option<[i32; 4]>,
}
impl Glass {
    pub fn new() -> Option<Self> {
        unsafe {
            let compositor = Compositor::new().ok()?;
            let h = CreateWindowExW(
                WS_EX_NOACTIVATE
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOREDIRECTIONBITMAP
                    | WS_EX_LAYERED
                    | WS_EX_TOPMOST,
                w!("Veyra.Glass"),
                w!(""),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if h.is_null() {
                return None;
            }
            let host = Host(h);
            let on = 1u32;
            if SetLayeredWindowAttributes(h, 0, 255, LWA_ALPHA) == 0
                || DwmSetWindowAttribute(
                    h,
                    DWMWA_USE_HOSTBACKDROPBRUSH as u32,
                    (&on as *const u32).cast(),
                    4,
                ) < 0
            {
                return None;
            }
            let interop: ICompositorDesktopInterop = compositor.cast().ok()?;
            let target = interop
                .CreateDesktopWindowTarget(windows::Win32::Foundation::HWND(h), false)
                .ok()?;
            let root = compositor.CreateContainerVisual().ok()?;
            target.SetRoot(&root).ok()?;
            let brush = compositor.CreateHostBackdropBrush().ok()?;
            Some(Self {
                host,
                compositor,
                root,
                brush,
                _target: target,
                prior: vec![],
                position: None,
            })
        }
    }
    fn shape(&self, rects: &[[f32; 5]]) -> WinResult<()> {
        let c = &self.compositor;
        let children = self.root.Children()?;
        children.RemoveAll()?;
        for &[x, y, w, h, radius] in rects {
            let size = Vector2 { X: w, Y: h };
            let plate = c.CreateSpriteVisual()?;
            plate.SetOffset(Vector3 { X: x, Y: y, Z: 0. })?;
            plate.SetSize(size)?;
            let mask = c.CreateRoundedRectangleGeometry()?;
            mask.SetSize(size)?;
            mask.SetCornerRadius(Vector2 {
                X: radius,
                Y: radius,
            })?;
            plate.SetClip(&c.CreateGeometricClipWithGeometry(&mask)?)?;
            plate.SetBrush(&self.brush)?;
            children.InsertAtTop(&plate)?;
        }
        Ok(())
    }
    pub fn hide(&mut self) {
        unsafe {
            ShowWindow(self.host.0, SW_HIDE);
        }
        self.position = None;
    }
    /// # Safety
    /// The foreground window must belong to this thread and outlive the call.
    pub unsafe fn place(&mut self, front: HWND, area: [i32; 4], shapes: &[[f32; 5]]) -> bool {
        if self.prior != shapes {
            if self.shape(shapes).is_err() {
                self.hide();
                return false;
            }
            self.prior = shapes.to_vec();
        }
        let [x, y, w, h] = area;
        unsafe {
            if self.position != Some(area) || GetWindow(front, GW_HWNDNEXT) != self.host.0 {
                if self
                    .root
                    .SetSize(Vector2 {
                        X: w as f32,
                        Y: h as f32,
                    })
                    .is_err()
                    || SetWindowPos(
                        self.host.0,
                        front,
                        x,
                        y,
                        w,
                        h,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER,
                    ) == 0
                {
                    self.hide();
                    return false;
                }
                self.position = Some(area)
            }
        }
        true
    }
}
