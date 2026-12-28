#![windows_subsystem = "windows"]
mod view;
#[cfg(test)]
mod visual;
use std::{
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    time::Instant,
};
use veyra_core::{Focus, Layout, Mode, Settings, Spring, Theme};
use veyra_platform as os;
use veyra_renderer::{Engine, Surface};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};

const CLASS: *const u16 = w!("Veyra.Preview.1");
const REFLOW: u32 = WM_APP + 1;
const BLUR: u32 = WM_APP + 2;
const LEAVE: u32 = 0x02a3;
const QUICK: [(&str, &str, &str); 6] = [
    ("\u{E701}", "Network & Wi-Fi", "ms-settings:network-status"),
    ("\u{E702}", "Bluetooth", "ms-settings:bluetooth"),
    ("\u{E767}", "Sound & volume", "ms-settings:sound"),
    ("\u{E7F4}", "App mixer", "ms-settings:apps-volume"),
    ("\u{E706}", "Display & night light", "ms-settings:display"),
    ("\u{E945}", "Power & battery", "ms-settings:powersleep"),
];
#[derive(PartialEq, Clone, Copy, Default)]
enum Panel {
    #[default]
    Closed,
    Home,
    Quick,
    Apps,
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Apps,
    Pin(usize),
    Overflow,
    Switch(usize),
    Home,
    Memory,
    Quick,
    Focus,
    Setting(usize),
    Launch(usize),
    Customize,
    Quit,
}
struct App {
    path: PathBuf,
    name: String,
    icon: Option<os::Icon>,
}
impl App {
    fn new(path: PathBuf) -> Self {
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let icon = os::Icon::file(&path);
        Self { path, name, icon }
    }
}
struct State {
    prefs: Settings,
    safe: bool,
    can_save: bool,
    stats: os::Stats,
    system: (bool, bool, bool),
    pins: Vec<App>,
    running: Vec<(os::Window, Option<os::Icon>)>,
    focus: Focus,
    index: Vec<PathBuf>,
    query: String,
    results: Vec<App>,
    loading: bool,
    offset: usize,
}
impl State {
    fn new(safe: bool) -> Self {
        let file = os::data().join("settings.json");
        let loaded = if safe {
            Ok(Settings {
                motion: false,
                primary_only: true,
                ..Settings::default()
            })
        } else {
            Settings::load(&file)
        };
        let can_save = !safe && loaded.is_ok();
        if loaded.is_err() {
            os::alert("Invalid settings.json. Using defaults without overwriting the file.")
        }
        let prefs = loaded.unwrap_or_default();
        let mut s = Self {
            prefs,
            safe,
            can_save,
            stats: os::stats(),
            system: os::preferences(),
            pins: vec![],
            running: vec![],
            focus: Focus::default(),
            index: vec![],
            query: String::new(),
            results: vec![],
            loading: false,
            offset: 0,
        };
        s.pins = s.make_pins();
        s
    }
    fn make_pins(&self) -> Vec<App> {
        ["explorer.exe", "notepad.exe", "calc.exe"]
            .map(os::builtin)
            .into_iter()
            .chain(
                self.prefs
                    .pins
                    .iter()
                    .filter(|p| self.index.contains(p))
                    .cloned(),
            )
            .map(App::new)
            .collect()
    }
    fn save(&self) {
        if self.can_save && self.prefs.save(&os::data().join("settings.json")).is_err() {
            os::alert("Could not save preferences. Changes will last until you quit.")
        }
    }
    fn search(&mut self) {
        let mut found: Vec<_> = self
            .index
            .iter()
            .filter_map(|p| {
                let name = p.file_stem()?.to_string_lossy();
                Some((veyra_core::score(&name, &self.query)?, p))
            })
            .collect();
        found.sort_by_key(|(s, _)| *s);
        self.offset = self.offset.min(found.len().saturating_sub(1) / 6 * 6);
        self.results = found
            .into_iter()
            .skip(self.offset)
            .take(6)
            .map(|(_, p)| App::new(p.clone()))
            .collect();
    }
    fn refresh(&mut self) -> bool {
        let stats = os::stats();
        let mut changed = self.stats != stats;
        self.stats = stats;
        if !self.safe {
            let mut list = os::windows();
            list.sort_by_key(|w| w.handle as usize);
            if !list.iter().eq(self.running.iter().map(|(w, _)| w)) {
                let mut old = std::mem::take(&mut self.running);
                self.running = list
                    .into_iter()
                    .map(|w| {
                        let icon =
                            if let Some(i) = old.iter().position(|(v, _)| v.handle == w.handle) {
                                old.swap_remove(i).1
                            } else {
                                w.icon()
                            };
                        (w, icon)
                    })
                    .collect();
                changed = true
            }
        }
        changed
    }
    fn execute(&mut self, a: Action) {
        let path = match a {
            Action::Pin(i) => self.pins.get(i).map(|p| p.path.as_path()),
            Action::Launch(i) => self.results.get(i).map(|p| p.path.as_path()),
            Action::Setting(i) => Some(Path::new(QUICK[i].2)),
            Action::Memory => Some(Path::new("ms-settings:about")),
            Action::Switch(i) => {
                if let Some((w, _)) = self.running.get(i)
                    && !w.activate()
                {
                    os::log("foreground denied")
                }
                None
            }
            Action::Focus => {
                self.focus.toggle(self.prefs.focus_minutes);
                None
            }
            Action::Quit => {
                unsafe { PostQuitMessage(0) }
                None
            }
            _ => None,
        };
        if let Some(p) = path
            && !os::open(p)
        {
            os::alert("Windows could not open this item. Check that it is still installed.")
        }
    }
}
struct Bar<'a> {
    hwnd: HWND,
    screen: os::Screen,
    engine: &'a Engine,
    surface: Option<Surface<'a>>,
    panel: Panel,
    targets: Vec<([f32; 4], Action)>,
    hover: Option<Action>,
    selected: usize,
    keyboard: bool,
    springs: [Spring; 10],
    last: Instant,
    hidden: bool,
}
impl Drop for Bar<'_> {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}
impl<'a> Bar<'a> {
    fn create(engine: &'a Engine, screen: os::Screen) -> Result<Self, &'static str> {
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                CLASS,
                w!("Veyra preview"),
                WS_POPUP,
                screen.work.left,
                screen.work.top,
                1,
                1,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        if hwnd.is_null() {
            return Err("Could not create a taskbar window");
        }
        Ok(Self {
            hwnd,
            engine,
            screen,
            surface: None,
            panel: Panel::Closed,
            targets: vec![],
            hover: None,
            selected: 0,
            keyboard: false,
            springs: [Spring::default(); 10],
            last: Instant::now(),
            hidden: false,
        })
    }
    fn panel(&mut self, new: Panel) {
        self.panel = new;
        self.selected = 0;
        self.hover = None;
        self.keyboard = new != Panel::Closed;
    }
    fn hit(&self, l: isize) -> Option<Action> {
        let s = self.surface.as_ref()?;
        let x = s.dip(l as i16 as i32);
        let y = s.dip((l >> 16) as i16 as i32);
        self.targets
            .iter()
            .find(|([u, v, w, h], _)| x >= *u && x < u + w && y >= *v && y < v + h)
            .map(|(_, a)| *a)
    }
    fn menu(&self, s: &mut State, hit: Option<Action>) -> bool {
        unsafe {
            let menu = CreatePopupMenu();
            let mut pos = POINT::default();
            GetCursorPos(&mut pos);
            // Native submenus keep every item reachable at compact widths.
            // Escape access-key markers and prevent titles injecting shortcuts.
            let label =
                |text: &str| os::wide(text.replace('&', "&&").replace(['\t', '\r', '\n'], " "));
            let pinned = CreatePopupMenu();
            for (i, app) in s.pins.iter().enumerate() {
                AppendMenuW(pinned, MF_STRING, 100 + i, label(&app.name).as_ptr());
            }
            AppendMenuW(menu, MF_POPUP, pinned as usize, w!("Pinned applications"));
            if !s.running.is_empty() {
                let windows = CreatePopupMenu();
                for (i, (window, _)) in s.running.iter().take(32000).enumerate() {
                    AppendMenuW(windows, MF_STRING, 200 + i, label(&window.title).as_ptr());
                }
                AppendMenuW(menu, MF_POPUP, windows as usize, w!("Open windows"));
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            let pin = match hit {
                Some(Action::Launch(i)) => s.results.get(i),
                Some(Action::Pin(i)) if i >= 3 => s.pins.get(i),
                _ => None,
            }
            .map(|a| a.path.clone());
            if let Some(p) = &pin {
                let yes = s.prefs.pins.contains(p);
                AppendMenuW(
                    menu,
                    MF_STRING,
                    8,
                    if yes { w!("Unpin") } else { w!("Pin to bar") },
                );
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            for (i, (label, on)) in [
                ("Use Windows theme", s.prefs.theme == Theme::System),
                ("Dark", s.prefs.theme == Theme::Dark),
                ("Light", s.prefs.theme == Theme::Light),
                ("Place at top", s.prefs.top),
                ("Primary monitor only", s.prefs.primary_only),
                ("Show memory", s.prefs.memory),
                ("Animate icons", s.prefs.motion),
            ]
            .iter()
            .enumerate()
            {
                if i == 3 {
                    AppendMenuW(menu, MF_SEPARATOR, 0, null());
                }
                AppendMenuW(
                    menu,
                    if *on { MF_CHECKED } else { MF_STRING },
                    i + 1,
                    os::wide(label).as_ptr(),
                );
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, 9, w!("Quit Veyra"));
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                pos.x,
                pos.y,
                0,
                self.hwnd,
                null(),
            );
            DestroyMenu(menu);
            match cmd {
                100..=199 => {
                    s.execute(Action::Pin(cmd as usize - 100));
                    return false;
                }
                200.. => {
                    s.execute(Action::Switch(cmd as usize - 200));
                    return false;
                }
                1 => s.prefs.theme = Theme::System,
                2 => s.prefs.theme = Theme::Dark,
                3 => s.prefs.theme = Theme::Light,
                4 => s.prefs.top ^= true,
                5 => s.prefs.primary_only ^= true,
                6 => s.prefs.memory ^= true,
                7 => s.prefs.motion ^= true,
                8 => {
                    if let Some(p) = pin {
                        if s.prefs.pins.contains(&p) {
                            s.prefs.pins.retain(|v| v != &p)
                        } else if s.prefs.pins.len() < 5 {
                            s.prefs.pins.push(p)
                        } else {
                            os::alert("Unpin a shortcut before adding another.")
                        }
                        s.pins = s.make_pins();
                    }
                }
                9 => PostQuitMessage(0),
                _ => return false,
            }
            s.save();
            cmd == 5
        }
    }
}
unsafe extern "system" fn procedure(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            WM_CLOSE => {
                PostQuitMessage(0);
                0
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE | WM_THEMECHANGED => {
                PostMessageW(h, REFLOW, 0, 0);
                0
            }
            WM_ACTIVATE if w & 65535 == 0 => {
                PostMessageW(h, BLUR, 0, 0);
                0
            }
            WM_ERASEBKGND => 1,
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}
fn bars<'a>(engine: &'a Engine, s: &State) -> Result<Vec<Bar<'a>>, &'static str> {
    let mut v = Vec::new();
    for screen in os::screens()
        .into_iter()
        .filter(|m| m.primary || !s.prefs.primary_only)
    {
        let mut b = Bar::create(engine, screen)?;
        b.render(s)?;
        v.push(b);
    }
    let first = v.first().ok_or("No screen available")?;
    unsafe {
        SetTimer(first.hwnd, 1, 3000, None);
        if s.focus.remaining(Instant::now()).is_some() {
            SetTimer(first.hwnd, 3, 1000, None);
        }
    }
    Ok(v)
}

fn run(safe: bool) -> Result<(), &'static str> {
    let start = Instant::now();
    let engine = Engine::start()?;
    let mut state = State::new(safe);
    let mut views = bars(&engine, &state)?;
    os::log(&format!("first frame {} ms", start.elapsed().as_millis()));
    let (tx, rx) = std::sync::mpsc::channel();
    if !safe {
        state.loading = true;
        std::thread::spawn(move || {
            let _ = tx.send(os::shortcuts());
        });
        if let Ok(exe) = std::env::current_exe() {
            use std::os::windows::process::CommandExt;
            if std::process::Command::new(exe)
                .arg("--watch")
                .arg(std::process::id().to_string())
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .is_err()
            {
                os::log("observer unavailable")
            }
        }
    }
    let mut msg = MSG::default();
    loop {
        let ret = unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) };
        if ret == 0 {
            break;
        }
        if ret < 0 {
            return Err("Windows message loop failed");
        }
        let MSG {
            hwnd: h,
            message: m,
            wParam: w,
            lParam: l,
            ..
        } = msg;
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let clock = views[0].hwnd;
        let Some(b) = views.iter_mut().find(|v| v.hwnd == h) else {
            continue;
        };
        let mut action = None;
        let mut all = false;
        match m {
            REFLOW => {
                state.system = os::preferences();
                views = bars(&engine, &state)?;
                continue;
            }
            BLUR => {
                if unsafe { GetForegroundWindow() } == h {
                    continue;
                }
                b.panel(Panel::Closed);
            }
            WM_TIMER if w == 1 => {
                if let Ok(list) = rx.try_recv() {
                    state.index = list;
                    state.loading = false;
                    state.pins = state.make_pins();
                    if views.iter().any(|v| v.panel == Panel::Apps) {
                        state.search();
                    }
                    all = true;
                }
                all |= state.refresh();
                for v in &mut views {
                    if all || os::fullscreen(v.screen) != v.hidden {
                        v.render(&state)?
                    }
                }
                continue;
            }
            WM_TIMER if w == 3 => {
                if state.focus.finish(Instant::now()) {
                    unsafe {
                        KillTimer(h, 3);
                        windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(0);
                    }
                }
                all = true;
            }
            WM_TIMER if w == 2 => {}
            WM_MOUSEMOVE | LEAVE => {
                let next = if m == LEAVE { None } else { b.hit(l) };
                if m == WM_MOUSEMOVE {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: h,
                        dwHoverTime: 0,
                    };
                    unsafe {
                        TrackMouseEvent(&mut track);
                    }
                }
                if b.hover == next {
                    continue;
                }
                b.hover = next;
                b.keyboard = false;
            }
            WM_LBUTTONUP => action = b.hit(l),
            WM_RBUTTONUP => {
                if b.menu(&mut state, b.hit(l)) {
                    views = bars(&engine, &state)?;
                    continue;
                }
                all = true;
            }
            WM_CHAR if b.panel == Panel::Apps => {
                if w == 8 {
                    state.query.pop();
                } else if let Some(c) = char::from_u32(w as u32).filter(|c| !c.is_control())
                    && state.query.len() < 128
                {
                    state.query.push(c);
                } else {
                    continue;
                }
                state.offset = 0;
                state.search();
                b.selected = 0;
                b.keyboard = true;
            }
            WM_KEYDOWN => {
                let count = match b.panel {
                    Panel::Home => 3,
                    Panel::Quick => QUICK.len(),
                    Panel::Apps => state.results.len(),
                    Panel::Closed => b.targets.len(),
                };
                let len = count.max(1);
                b.keyboard = true;
                match w as u16 {
                    VK_ESCAPE => b.panel(Panel::Closed),
                    VK_RETURN | VK_SPACE
                        if count > 0 && (w as u16 != VK_SPACE || b.panel != Panel::Apps) =>
                    {
                        action = b.targets.get(b.selected).map(|(_, a)| *a)
                    }
                    VK_UP | VK_LEFT => b.selected = (b.selected + len - 1) % len,
                    VK_DOWN | VK_TAB | VK_RIGHT => b.selected = (b.selected + 1) % len,
                    VK_NEXT | VK_PRIOR if b.panel == Panel::Apps => {
                        state.offset = if w as u16 == VK_NEXT {
                            state.offset + 6
                        } else {
                            state.offset.saturating_sub(6)
                        };
                        state.search();
                        b.selected = 0;
                    }
                    VK_APPS => action = Some(Action::Customize),
                    _ => continue,
                }
            }
            _ => continue,
        }
        if let Some(a) = action {
            match a {
                Action::Apps | Action::Quick | Action::Home => {
                    let panel = match a {
                        Action::Apps => Panel::Apps,
                        Action::Quick => Panel::Quick,
                        _ => Panel::Home,
                    };
                    if panel == Panel::Apps {
                        state.query.clear();
                        state.offset = 0;
                        state.search();
                    }
                    b.panel(if b.panel == panel {
                        Panel::Closed
                    } else {
                        panel
                    });
                }
                Action::Customize | Action::Overflow => {
                    if b.menu(&mut state, b.targets.get(b.selected).map(|(_, a)| *a)) {
                        views = bars(&engine, &state)?;
                        continue;
                    }
                    all = true;
                }
                _ => {
                    if a != Action::Focus {
                        b.panel(Panel::Closed)
                    }
                    state.execute(a);
                    if a == Action::Focus {
                        unsafe {
                            if state.focus.remaining(Instant::now()).is_some() {
                                SetTimer(clock, 3, 1000, None);
                            } else {
                                KillTimer(clock, 3);
                            }
                        }
                    }
                    all = true;
                }
            }
        }
        if all {
            for v in &mut views {
                v.render(&state)?
            }
        } else {
            b.render(&state)?
        }
    }
    Ok(())
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let Some(mode) = veyra_core::parse(&args) else {
        os::alert("Use --try, --safe-mode, --restore or --quit. Explorer replacement is disabled.");
        std::process::exit(2)
    };
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        match mode {
            Mode::Watch(pid) => return os::observe(pid),
            Mode::Quit | Mode::Restore => {
                let h = FindWindowW(CLASS, null());
                if !h.is_null() {
                    PostMessageW(h, WM_CLOSE, 0, 0);
                }
                return;
            }
            _ => {}
        }
        let instance = CreateMutexW(null(), 0, w!("Local\\Veyra.Preview.1"));
        if instance.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let com = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: GetModuleHandleW(null()),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            os::alert("Could not register the preview window.");
            return;
        }
        os::log("starting preview");
        if let Err(e) = run(mode == Mode::Safe) {
            os::log(e);
            os::alert(e)
        }
        if com >= 0 {
            CoUninitialize()
        }
        CloseHandle(instance);
    }
}
