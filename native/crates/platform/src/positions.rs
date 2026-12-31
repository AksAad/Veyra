//! Explicit workspace layout actions. Never start an app or read a window title.
use crate::{taskbar, util, wins};
use smooth_core::workspace::Placement;
use std::collections::HashMap;
use windows::Win32::{Foundation::RECT, UI::WindowsAndMessaging::*};

struct Screen {
    id: isize,
    key: String,
    origin: [i32; 2],
    size: [i32; 2],
}
fn screens() -> Vec<Screen> {
    let names = util::monitor_names();
    util::monitors()
        .into_iter()
        .filter_map(|m| {
            let (x, y, r, b) = taskbar::work_area(m.id)?;
            let key = names.get(&m.name).filter(|n| !n.path.is_empty()).map_or(m.name, |n| n.path.clone());
            (r > x && b > y).then_some(Screen { id: m.id, key, origin: [m.x, m.y], size: [r - x, b - y] })
        })
        .collect()
}
fn visible(w: &wins::Win) -> bool {
    let h = util::hwnd(w.hwnd);
    unsafe { !w.minimized && w.pid != 0 && wins::pid(h) == w.pid && IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() && GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0 }
}
pub fn capture(list: &[wins::Win], owners: &HashMap<isize, String>) -> Vec<Placement> {
    let screens = screens();
    list.iter()
        .filter(|w| visible(w))
        .filter_map(|w| {
            let app = owners.get(&w.hwnd).filter(|s| !s.is_empty())?.clone();
            let m = screens.iter().find(|s| s.id == w.monitor)?;
            let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            let h = util::hwnd(w.hwnd);
            unsafe {
                GetWindowPlacement(h, &mut p).ok()?;
            }
            let r = p.rcNormalPosition;
            let bounds = [r.left - m.origin[0], r.top - m.origin[1], r.right - r.left, r.bottom - r.top];
            (bounds[2] > 0 && bounds[3] > 0).then_some(Placement { app, monitor: m.key.clone(), area: m.size, bounds, maximized: unsafe { IsZoomed(h).as_bool() }, pid: w.pid, handle: w.hwnd as i64 })
        })
        .collect()
}
fn fit(origin: i32, space: i32, old: i32, start: i32, width: i32) -> (i32, i32) {
    let scale = |x: i32| (x as f64 * space as f64 / old.max(1) as f64).round() as i32;
    let width = scale(width).clamp(1, space);
    let at = origin + scale(start).clamp(0, space - width);
    (at, at + width)
}
pub fn restore(saved: &[Placement], list: &[wins::Win], owners: &HashMap<isize, String>) -> usize {
    let screens = screens();
    let Some(primary) = screens.first() else { return 0 };
    let mut count = 0;
    for p in saved {
        let same = |w: &&wins::Win| owners.get(&w.hwnd) == Some(&p.app);
        let exact = list.iter().filter(same).find(|w| w.pid == p.pid && w.hwnd as i64 == p.handle);
        // A reopened single window is unambiguous. Never guess between documents.
        let Some(w) = exact.or_else(|| {
            let mut candidates = list.iter().filter(same);
            let one = candidates.next()?;
            (candidates.next().is_none() && saved.iter().filter(|s| s.app == p.app).count() == 1).then_some(one)
        }) else {
            continue;
        };
        if !visible(w) || p.area.iter().any(|v| *v <= 0) || p.bounds[2] <= 0 || p.bounds[3] <= 0 {
            continue;
        }
        let m = screens.iter().find(|s| s.key == p.monitor).unwrap_or(primary);
        let axis = |i: usize| fit(m.origin[i], m.size[i], p.area[i], p.bounds[i], p.bounds[i + 2]);
        let (left, right) = axis(0);
        let (top, bottom) = axis(1);
        let placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            flags: WPF_ASYNCWINDOWPLACEMENT,
            showCmd: if p.maximized { SW_SHOWMAXIMIZED } else { SW_SHOWNOACTIVATE }.0 as u32,
            rcNormalPosition: RECT { left, top, right, bottom },
            ..Default::default()
        };
        if unsafe { SetWindowPlacement(util::hwnd(w.hwnd), &placement) }.is_ok() {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::w;
    #[test]
    fn scale_and_clamp_on_smaller_or_negative_monitor() {
        assert_eq!(fit(-1000, 1000, 2000, 500, 1000), (-750, -250));
        assert_eq!(fit(0, 800, 800, -200, 1200), (0, 800));
        assert_eq!(fit(0, 800, 800, 750, 200), (600, 800));
    }
    #[test]
    fn only_restore_the_selected_test_window() {
        let m = screens().remove(0);
        unsafe {
            let h = CreateWindowExW(WS_EX_APPWINDOW, w!("STATIC"), w!("Layout test"), WS_OVERLAPPEDWINDOW | WS_VISIBLE, m.origin[0] + 80, m.origin[1] + 80, 360, 240, None, None, None, None).unwrap();
            let hwnd = h.0 as isize;
            let list = [wins::Win { hwnd, title: "Title".into(), aumid: String::new(), exe: String::new(), pid: wins::pid(h), minimized: false, monitor: m.id }];
            let owners = HashMap::from([(hwnd, "test".to_string())]);
            let saved = capture(&list, &owners);
            assert_eq!(saved.len(), 1);
            SetWindowPos(h, None, m.origin[0] + 160, m.origin[1] + 160, 400, 260, SWP_NOZORDER | SWP_NOACTIVATE).unwrap();
            assert_ne!(capture(&list, &owners)[0].bounds, saved[0].bounds);
            assert_eq!(restore(&saved, &list, &HashMap::new()), 0);
            let mut ambiguous = vec![saved[0].clone(); 2];
            for p in &mut ambiguous {
                p.handle = 0;
            }
            assert_eq!(restore(&ambiguous, &list, &owners), 0);
            assert_eq!(restore(&saved, &list, &owners), 1);
            let actual = capture(&list, &owners);
            DestroyWindow(h).unwrap();
            assert_eq!(actual[0].bounds, saved[0].bounds);
        }
    }
}
