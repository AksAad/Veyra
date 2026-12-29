#![windows_subsystem = "windows"]
use std::ptr::{null, null_mut};
use veyra_modules::{Config, Reading, Sample, Widget};
use veyra_platform as os;
use veyra_renderer::{Engine, Paint, Surface};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::w,
};
const CLASS: *const u16 = w!("Veyra.Modules.1");
unsafe extern "system" fn procedure(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            WM_CLOSE | WM_RBUTTONUP => {
                PostQuitMessage(0);
                0
            }
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => {
                PostMessageW(h, WM_APP, 0, 0);
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}
fn load() -> Result<Config, &'static str> {
    let path = os::data().join("modules.json");
    if !path.exists() {
        let config = Config::default();
        std::fs::create_dir_all(os::data()).map_err(|_| "Cannot create VEYRA folder")?;
        std::fs::write(path, serde_json::to_vec_pretty(&config).unwrap())
            .map_err(|_| "Cannot save Modules configuration")?;
        return Ok(config);
    }
    let bytes = std::fs::read(path).map_err(|_| "Cannot read modules.json")?;
    if bytes.len() > 32768 {
        return Err("Oversized modules.json");
    }
    let config: Config = serde_json::from_slice(&bytes).map_err(|_| "Invalid modules.json")?;
    if config.widgets.is_empty() || config.widgets.len() > 16 {
        return Err("Use 1 to 16 widgets");
    }
    Ok(config)
}
fn run(h: HWND) -> Result<(), &'static str> {
    let engine = Engine::start()?;
    let mut config = load()?;
    let mut metrics = os::Metrics::default();
    let mut prior: Vec<Reading> = vec![];
    let mut previous = (0, 0, 0, 0.);
    let mut force = true;
    loop {
        let mut screens = os::screens();
        screens.sort_by_key(|s| (!s.primary, s.work.left, s.work.top));
        let screen = *screens
            .get(config.monitor)
            .or_else(|| screens.first())
            .ok_or("No monitor")?;
        if os::fullscreen(screen) {
            unsafe {
                ShowWindow(h, SW_HIDE);
            }
            force = true;
        } else {
            metrics.sample();
            let stats = os::stats();
            let sample = Sample {
                stats: &stats,
                device: &metrics,
                shell: os::bridge::read(),
            };
            let readings: Vec<_> = config
                .widgets
                .iter()
                .filter_map(|m| m.read(&sample))
                .collect();
            let r = screen.work;
            let pos = (
                r.left,
                r.right,
                if config.bottom { r.bottom } else { r.top },
                screen.scale,
            );
            if force || prior != readings || previous != pos {
                let slot = |v: &Reading| 48 + 8 * v.text.chars().count() as i32;
                let width = (readings.iter().map(slot).sum::<i32>() + 40)
                    .min(((r.right - r.left) as f32 / screen.scale) as i32);
                let c = Surface::new(&engine, width, 48, screen.scale)?;
                c.clear();
                let fg = if config.light { 0xff191822 } else { 0xfff7f5ff };
                let bg = if config.light { 0xf5eeeef5 } else { 0xf31a192d };
                let accent = config
                    .accent
                    .strip_prefix('#')
                    .filter(|s| s.len() == 6)
                    .and_then(|s| u32::from_str_radix(s, 16).ok())
                    .map_or(fg, |v| v | 0xff000000);
                let mut x = 2.;
                for v in &readings {
                    let w = slot(v) as f32;
                    if x + w > width as f32 - 38. {
                        break;
                    }
                    c.rect([x, 5., w - 6., 38.], 11., bg);
                    c.glyph([x + 3., 5., 32., 38.], v.icon, 14., accent);
                    c.text([x + 32., 5., w - 40., 38.], &v.text, Paint(11., fg, false));
                    x += w;
                }
                c.rect([x, 5., 36., 38.], 11., bg);
                c.glyph([x, 5., 36., 38.], "\u{E713}", 15., fg);
                let (cx, cy) = c.dimensions();
                unsafe {
                    if !c.present(
                        h,
                        r.left + (r.right - r.left - cx) / 2,
                        if config.bottom {
                            r.bottom - cy - 4
                        } else {
                            r.top + 4
                        },
                    ) {
                        return Err("Could not show Modules");
                    }
                    ShowWindow(h, SW_SHOWNOACTIVATE);
                }
                previous = pos;
                prior = readings;
                force = false;
            }
        }
        loop {
            let mut msg = MSG::default();
            if unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } <= 0 {
                return Ok(());
            }
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            match msg.message {
                WM_TIMER | WM_APP => break,
                WM_LBUTTONUP => {
                    if std::process::Command::new(os::builtin("notepad.exe"))
                        .arg(os::data().join("modules.json"))
                        .spawn()
                        .is_err()
                    {
                        os::alert("Cannot open modules.json in Notepad")
                    }
                }
                WM_MBUTTONUP => match load() {
                    Ok(new) => {
                        config = new;
                        force = true;
                        break;
                    }
                    Err(e) => os::alert(e),
                },
                _ => {}
            }
        }
    }
}
fn main() {
    if os::setup::handle("Veyra Modules") {
        return;
    }
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let existing = FindWindowW(CLASS, null());
        if !existing.is_null() {
            if std::env::args().nth(1).as_deref() == Some("--quit") {
                PostMessageW(existing, WM_CLOSE, 0, 0);
            }
            return;
        }
        if std::env::args().len() > 1 {
            return;
        }
        let instance = GetModuleHandleW(null());
        let wc = WNDCLASSW {
            hInstance: instance,
            lpfnWndProc: Some(procedure),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        let h = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS,
            w!("Veyra Modules"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if !h.is_null() {
            SetTimer(h, 1, 3000, None);
            if let Err(e) = run(h) {
                os::alert(e)
            }
            DestroyWindow(h);
        }
    }
}
