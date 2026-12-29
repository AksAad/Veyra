pub mod bridge;
mod forecast;
pub mod glass;
mod internal;
pub mod setup;
pub use forecast::*;
mod integrations;
pub use integrations::*;
use std::{
    ffi::OsStr,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        Networking::WinInet::*,
        System::{Power::*, Registry::*, SystemInformation::*, Threading::*},
        UI::{Accessibility::*, HiDpi::*, Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
pub fn data() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA")).join("Veyra")
}
pub fn log(event: &str) {
    use std::io::Write;
    let dir = data();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let file = dir.join("preview.log");
    if file.metadata().is_ok_and(|m| m.len() > 64000) {
        let _ = std::fs::rename(&file, dir.join("previous.log"));
    }
    if let Ok(mut out) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
    {
        let now = unsafe {
            {
                let mut t = SYSTEMTIME::default();
                GetLocalTime(&mut t);
                t
            }
        };
        let _ = writeln!(
            out,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {}",
            now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond, event
        );
    }
}
pub fn alert(s: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(s).as_ptr(),
            w!("VEYRA"),
            MB_OK | MB_ICONWARNING,
        );
    }
}
pub fn open(target: &Path) -> bool {
    unsafe {
        ShellExecuteW(
            null_mut(),
            w!("open"),
            wide(target).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        ) as usize
            > 32
    }
}
pub fn builtin(name: &str) -> PathBuf {
    let windows = PathBuf::from(std::env::var_os("SystemRoot").expect("SystemRoot"));
    if name == "explorer.exe" {
        windows.join(name)
    } else {
        windows.join("System32").join(name)
    }
}
#[derive(Clone, Copy)]
pub struct Screen {
    pub id: HMONITOR,
    pub work: RECT,
    pub bounds: RECT,
    pub scale: f32,
    pub primary: bool,
}
pub fn screens() -> Vec<Screen> {
    unsafe extern "system" fn add(id: HMONITOR, _: HDC, _: *mut RECT, p: LPARAM) -> i32 {
        unsafe {
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(id, &mut info) != 0 {
                let (mut dx, mut dy) = (96, 96);
                GetDpiForMonitor(id, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
                (*(p as *mut Vec<Screen>)).push(Screen {
                    id,
                    work: info.rcWork,
                    bounds: info.rcMonitor,
                    scale: dx.max(96) as f32 / 96.,
                    primary: info.dwFlags & MONITORINFOF_PRIMARY != 0,
                });
            }
        }
        1
    }
    let mut v = Vec::new();
    unsafe {
        EnumDisplayMonitors(null_mut(), null(), Some(add), &mut v as *mut _ as isize);
    }
    v
}
pub fn fullscreen(screen: Screen) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        let mut r = RECT::default();
        let b = screen.bounds;
        h != GetShellWindow()
            && !h.is_null()
            && GetWindowRect(h, &mut r) != 0
            && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION == 0
            && r.left <= b.left
            && r.right >= b.right
            && r.top <= b.top
            && r.bottom >= b.bottom
    }
}
pub fn preferences() -> (bool, bool, bool) {
    unsafe {
        let mut light = 0u32;
        let mut len = 4;
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut light as *mut u32).cast(),
            &mut len,
        );
        let mut motion = 0i32;
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut motion as *mut i32).cast(),
            0,
        );
        let mut hc = HIGHCONTRASTW {
            cbSize: size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            (&mut hc as *mut HIGHCONTRASTW).cast(),
            0,
        );
        (
            light != 0,
            motion != 0,
            hc.dwFlags & HCF_HIGHCONTRASTON != 0,
        )
    }
}
#[derive(Default, PartialEq, Eq)]
pub struct Stats {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: u16,
    pub time: String,
    pub date: String,
    pub memory: Option<u32>,
    pub battery: Option<u8>,
    pub plugged: bool,
    pub online: bool,
}
impl Stats {
    pub fn battery_icon(&self) -> &'static str {
        let Some(n) = self.battery else {
            return "\u{E945}";
        };
        let levels = if self.plugged {
            [
                "\u{E85A}", "\u{E85B}", "\u{E85C}", "\u{E85D}", "\u{E85E}", "\u{E85F}", "\u{E860}",
                "\u{E861}", "\u{E862}", "\u{E83E}", "\u{EA93}",
            ]
        } else {
            [
                "\u{E850}", "\u{E851}", "\u{E852}", "\u{E853}", "\u{E854}", "\u{E855}", "\u{E856}",
                "\u{E857}", "\u{E858}", "\u{E859}", "\u{E83F}",
            ]
        };
        levels[(n.min(100) as usize + 5) / 10]
    }
}
pub fn stats() -> Stats {
    unsafe {
        let t = {
            let mut t = SYSTEMTIME::default();
            GetLocalTime(&mut t);
            t
        };
        let mut mem = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        let mut power = SYSTEM_POWER_STATUS::default();
        let day = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][t.wDayOfWeek as usize];
        let month = [
            "", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ][t.wMonth as usize];
        Stats {
            year: t.wYear as i32,
            month: t.wMonth as i32,
            day: t.wDay as i32,
            hour: t.wHour,
            time: format!("{:02}:{:02}", t.wHour, t.wMinute),
            date: format!("{day}, {month} {}", t.wDay),
            memory: (GlobalMemoryStatusEx(&mut mem) != 0).then_some(mem.dwMemoryLoad),
            battery: (GetSystemPowerStatus(&mut power) != 0
                && power.BatteryLifePercent <= 100
                && power.BatteryFlag & 128 == 0)
                .then_some(power.BatteryLifePercent),
            plugged: power.ACLineStatus == 1,
            online: InternetGetConnectedState(null_mut(), 0) != 0,
        }
    }
}
pub struct Icon(HICON);
impl Icon {
    fn packaged(name: &str) -> Option<Self> {
        let id = match name {
            "wt.exe" => r"shell:AppsFolder\Microsoft.WindowsTerminal_8wekyb3d8bbwe!App",
            "mspaint.exe" => r"shell:AppsFolder\Microsoft.Paint_8wekyb3d8bbwe!App",
            "calc.exe" => r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
            "notepad.exe" => r"shell:AppsFolder\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
            _ => return None,
        };
        unsafe {
            let mut pidl = null_mut();
            if SHParseDisplayName(wide(id).as_ptr(), null_mut(), &mut pidl, 0, null_mut()) < 0
                || pidl.is_null()
            {
                return None;
            }
            let mut info = SHFILEINFOW::default();
            SHGetFileInfoW(
                pidl.cast(),
                0,
                &mut info,
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_PIDL | SHGFI_ICON | SHGFI_LARGEICON,
            );
            windows_sys::Win32::System::Com::CoTaskMemFree(pidl.cast());
            (!info.hIcon.is_null()).then_some(Self(info.hIcon))
        }
    }
    pub fn file(path: &Path) -> Option<Self> {
        if let Some(name) = path.file_name().and_then(OsStr::to_str)
            && let Some(icon) = Self::packaged(name)
        {
            return Some(icon);
        }
        let mut info = SHFILEINFOW::default();
        unsafe {
            SHGetFileInfoW(
                wide(path).as_ptr(),
                0,
                &mut info,
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            );
        }
        (!info.hIcon.is_null()).then_some(Self(info.hIcon))
    }
    pub fn raw(&self) -> HICON {
        self.0
    }
}
impl Drop for Icon {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                DestroyIcon(self.0);
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    pub handle: HWND,
    pub title: String,
    pub image: Option<PathBuf>,
    pub monitor: HMONITOR,
    pid: u32,
}
impl Window {
    pub fn snap(&self, screen: Screen, side: u8) -> bool {
        if !self.valid() || side > 1 {
            return false;
        }
        let area = screen.work;
        let split = area.left + (area.right - area.left) / 2;
        let (x, width) = if side == 0 {
            (area.left, split - area.left)
        } else {
            (split, area.right - split)
        };
        unsafe {
            if IsZoomed(self.handle) != 0 || IsIconic(self.handle) != 0 {
                ShowWindowAsync(self.handle, SW_RESTORE);
            }
            SetWindowPos(
                self.handle,
                null_mut(),
                x,
                area.top,
                width,
                area.bottom - area.top,
                SWP_ASYNCWINDOWPOS | SWP_NOZORDER | SWP_NOACTIVATE,
            ) != 0
        }
    }
    fn valid(&self) -> bool {
        let mut pid = 0;
        unsafe {
            GetWindowThreadProcessId(self.handle, &mut pid);
        }
        pid == self.pid && pid != 0
    }
    pub fn icon(&self) -> Option<Icon> {
        if !self.valid() {
            return None;
        }
        unsafe {
            let h = GetClassLongPtrW(self.handle, GCLP_HICON) as HICON;
            if !h.is_null() {
                let copy = CopyIcon(h);
                if !copy.is_null() {
                    return Some(Icon(copy));
                }
            }
            Icon::file(self.image.as_deref()?)
        }
    }
    pub fn activate(&self) -> bool {
        if !self.valid() {
            return false;
        }
        unsafe {
            if IsIconic(self.handle) != 0 {
                ShowWindowAsync(self.handle, SW_RESTORE);
            }
            SetForegroundWindow(self.handle) != 0
        }
    }
}
pub fn windows() -> Vec<Window> {
    unsafe extern "system" fn add(h: HWND, p: LPARAM) -> i32 {
        unsafe {
            if IsWindowVisible(h) == 0
                || h == GetShellWindow()
                || GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
                || !GetWindow(h, GW_OWNER).is_null()
            {
                return 1;
            }
            let mut cloaked = 0u32;
            DwmGetWindowAttribute(
                h,
                DWMWA_CLOAKED as u32,
                (&mut cloaked as *mut u32).cast(),
                4,
            );
            if cloaked != 0 {
                return 1;
            }
            let mut buf = [0; 256];
            let n = GetWindowTextW(h, buf.as_mut_ptr(), 256);
            if n > 0 {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                (*(p as *mut Vec<Window>)).push(Window {
                    handle: h,
                    image: process_image(pid),
                    title: String::from_utf16_lossy(&buf[..n as usize]),
                    monitor: MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST),
                    pid,
                });
            }
            1
        }
    }
    let mut list = Vec::new();
    unsafe {
        EnumWindows(Some(add), &mut list as *mut _ as isize);
    }
    list
}

pub fn shortcuts() -> Vec<PathBuf> {
    fn scan(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
        if depth == 0 {
            return;
        }
        let Ok(entries) = dir.read_dir() else { return };
        for item in entries.flatten() {
            if out.len() >= 4096 {
                break;
            }
            let Ok(kind) = item.file_type() else { continue };
            let path = item.path();
            if kind.is_dir() {
                scan(&path, depth - 1, out)
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("lnk"))
            {
                out.push(path)
            }
        }
    }
    let mut result = vec![];
    for base in ["APPDATA", "ProgramData"]
        .into_iter()
        .filter_map(std::env::var_os)
    {
        scan(
            &PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs"),
            8,
            &mut result,
        )
    }
    result.sort_by_cached_key(|p| {
        p.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    });
    result
}
/// Read-only observation. Preview never changes Explorer state.
pub fn taskbar() -> Option<usize> {
    unsafe {
        let h = FindWindowW(w!("Shell_TrayWnd"), null());
        if h.is_null() {
            return None;
        }
        let mut d = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: h,
            ..Default::default()
        };
        Some(SHAppBarMessage(ABM_GETSTATE, &mut d))
    }
}
pub fn observe(pid: u32) {
    unsafe {
        let h = OpenProcess(
            PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
            0,
            pid,
        );
        if h.is_null() {
            return;
        }
        let mut buf = [0; 1024];
        let mut len = 1024;
        let valid = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0
            && std::env::current_exe().is_ok_and(|p| {
                p == Path::new(String::from_utf16_lossy(&buf[..len as usize]).as_str())
            });
        if valid {
            let before = taskbar();
            log(&format!("observer ready pid={pid} taskbar={before:?}"));
            if WaitForSingleObject(h, INFINITE) == WAIT_OBJECT_0 {
                let mut code = 0;
                GetExitCodeProcess(h, &mut code);
                log(&format!(
                    "observer exit pid={pid} status={code} taskbar={:?}",
                    taskbar()
                ));
            }
        }
        CloseHandle(h);
    }
}
pub fn process_image(pid: u32) -> Option<PathBuf> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return None;
        }
        let mut path = [0; 2048];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(p, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(p);
        (ok != 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..len as usize])))
    }
}
/// Read local shell link metadata without launching or repairing the target.
pub fn shortcut_target(path: &Path) -> Option<PathBuf> {
    use windows::{
        Win32::{
            System::Com::*,
            UI::Shell::{IShellLinkW, ShellLink},
        },
        core::{Interface, PCWSTR},
    };
    if !path.extension()?.eq_ignore_ascii_case("lnk") {
        return None;
    }
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(PCWSTR(wide(path).as_ptr()), STGM_READ).ok()?;
        let mut data = [0; 2048];
        link.GetPath(&mut data, null_mut(), 4).ok()?;
        let len = data.iter().position(|c| *c == 0)?;
        (len > 0).then(|| PathBuf::from(String::from_utf16_lossy(&data[..len])))
    }
}
pub fn toggle_desktop() -> bool {
    use windows::Win32::{
        System::Com::{CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, CoCreateInstance},
        UI::Shell::{IShellDispatch4, Shell},
    };
    unsafe {
        CoCreateInstance::<_, IShellDispatch4>(
            &Shell,
            None,
            CLSCTX_LOCAL_SERVER | CLSCTX_INPROC_SERVER,
        )
        .and_then(|shell| shell.ToggleDesktop())
        .is_ok()
    }
}
pub fn recent_input() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    unsafe {
        let mut input = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        GetLastInputInfo(&mut input) != 0
            && windows_sys::Win32::System::SystemInformation::GetTickCount()
                .wrapping_sub(input.dwTime)
                < 60_000
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battery_states() {
        let mut s = Stats {
            battery: Some(0),
            ..Default::default()
        };
        let empty = s.battery_icon();
        s.battery = Some(50);
        let half = s.battery_icon();
        s.battery = Some(100);
        let full = s.battery_icon();
        assert_ne!(empty, half);
        assert_ne!(half, full);
        s.plugged = true;
        assert_ne!(full, s.battery_icon());
    }
    #[test]
    fn display_metrics() {
        let s = screens();
        assert!(s.iter().any(|v| v.primary));
        assert!(
            s.iter()
                .all(|v| v.scale >= 1. && v.work.right > v.work.left)
        );
    }
    #[test]
    fn clock_and_memory() {
        let s = stats();
        assert_eq!(s.time.len(), 5);
        assert!(s.memory.is_some_and(|m| m <= 100));
    }
}
