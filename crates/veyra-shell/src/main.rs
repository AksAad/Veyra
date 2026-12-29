#![windows_subsystem = "windows"]
mod commands;
mod dock;
mod profiles;
mod stash;
mod view;
#[cfg(test)]
mod visual;
use std::{
    path::PathBuf,
    ptr::{null, null_mut},
    time::Instant,
};
use veyra_core::{Day, Focus, Journal, Layout, Mode, Settings, Spring, Theme};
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

const QUICK: [(&str, &str, &str); 14] = [
    ("\u{E701}", "Wi-Fi", "ms-settings:network-wifi"),
    ("\u{E702}", "Bluetooth", "ms-settings:bluetooth"),
    ("\u{E767}", "Sound", "ms-settings:sound"),
    ("\u{E945}", "Power", "ms-settings:powersleep"),
    ("\u{E706}", "Display", "ms-settings:display"),
    ("\u{E7F4}", "Mixer", "ms-settings:apps-volume"),
    ("\u{EA8F}", "Do not disturb", "ms-settings:quiethours"),
    ("\u{E722}", "Screenshot", "ms-screenclip:"),
    ("\u{E790}", "Personalization", "ms-settings:personalization"),
    ("\u{E708}", "Night light", "ms-settings:nightlight"),
    ("\u{E7F4}", "Cast", "ms-settings:display"),
    ("\u{E776}", "Accessibility", "ms-settings:easeofaccess"),
    ("\u{E91F}", "Notifications", "ms-settings:notifications"),
    ("\u{E713}", "Settings", "ms-settings:"),
];
#[derive(PartialEq, Clone, Copy, Default, Debug)]
enum Panel {
    #[default]
    Closed,
    Home,
    Quick,
    Clipboard,
    Apps,
    Weather,
    City,
    Guide,
    System,
    Options,
    Windows,
    PinMenu,
    Profiles,
}
impl Panel {
    fn size(self) -> [f32; 2] {
        match self {
            Self::Closed => [1., 1.],
            Self::Home => [456., 796.],
            Self::Quick => [384., 460.],
            Self::Apps => [640., 604.],
            Self::Guide => [430., 554.],
            Self::City => [400., 430.],
            Self::Weather => [400., 376.],
            Self::System => [400., 350.],
            Self::Options => [400., 518.],
            Self::Clipboard => [456., 498.],
            Self::Windows => [400., 404.],
            Self::PinMenu => [184., 64.],
            Self::Profiles => [320., 282.],
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Input {
    #[default]
    None,
    Task,
    Event,
    Filter,
    Town,
    Timer,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Calculation,
    Files,
    SetVolume(u32),
    Open(Panel),
    Pin(usize),
    Switch(usize),
    Group(usize),
    Recent(usize),
    Launch(usize),
    Setting(usize),
    Timer(u32),
    Toggle(u8),
    Quit,
    Tab(u8),
    Select(Day),
    Week(i32),
    Edit(Input),
    Submit,
    Delete(u8, usize),
    Copy(usize),
    Stash,
    Watch,
    Limit,
    Kind(usize),
    PinClip(usize),
    Clear,
    Media(os::Transport),
    Volume,
    Brightness,
    Page(i32),
    PinEdit,
    RunPin,
    Profile(usize),
    Snap(usize, u8),
    WeatherRefresh,
    ShowDesktop,
    FindTown,
    Shortcut(usize),
    ChooseTown(usize),
    DisableWeather,
}
struct App {
    id: String,
    path: PathBuf,
    name: String,
    icon: Option<os::Icon>,
}
impl App {
    fn new(path: PathBuf) -> Self {
        let name = match path.file_name().and_then(|s| s.to_str()) {
            Some("explorer.exe") => "Explorer".into(),
            Some("notepad.exe") => "Notepad".into(),
            Some("calc.exe") => "Calculator".into(),
            Some("mspaint.exe") => "Paint".into(),
            Some("wt.exe") => "Terminal".into(),
            _ => path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        };
        let icon = os::Icon::file(&path);
        let id = dock::identity(&path);
        Self {
            path,
            name,
            icon,
            id,
        }
    }
}
fn defaults() -> Vec<PathBuf> {
    let mut list = vec![
        os::builtin("explorer.exe"),
        os::builtin("notepad.exe"),
        os::builtin("calc.exe"),
    ];
    for name in ["mspaint.exe", "wt.exe"] {
        let alias = os::data()
            .with_file_name("Microsoft")
            .join("WindowsApps")
            .join(name);
        if alias.exists() {
            list.push(alias)
        } else if os::builtin(name).exists() {
            list.push(os::builtin(name))
        }
    }
    list
}
fn journal() -> std::io::Result<Journal> {
    let path = os::data().join("journal.dat");
    let bytes = match std::fs::read(path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Journal::default()),
        Err(e) => return Err(e),
    };
    Ok(serde_json::from_slice(&os::protect(&bytes, false)?)?)
}
struct State {
    watching: bool,
    sequence: u32,
    kind: usize,
    confirm_clear: bool,
    prefs: Settings,
    safe: bool,
    can_save: bool,
    stats: os::Stats,
    system: (bool, bool, bool),
    pins: Vec<App>,
    active: usize,
    running_ids: Vec<String>,
    running: Vec<(os::Window, Option<os::Icon>)>,
    focus: Focus,
    index: Vec<PathBuf>,
    query: String,
    results: Vec<App>,
    loading: bool,
    offset: usize,
    found: usize,
    metrics: os::Metrics,
    active_time: std::time::Duration,
    last_activity: Instant,
    volume: Option<u32>,
    brightness: Option<u32>,
    light_rx: Option<std::sync::mpsc::Receiver<Option<u32>>>,
    today: Day,
    day: Day,
    tab: u8,
    input: Input,
    draft: String,
    journal: Journal,
    writable: bool,
    recent: Vec<App>,
    context: Option<PathBuf>,
    notice: String,
    forecast: Option<os::Forecast>,
    towns: Vec<os::Town>,
    town_rx: Option<std::sync::mpsc::Receiver<Option<Vec<os::Town>>>>,
    updated: Option<Instant>,
    town_status: String,
    weather_rx: Option<std::sync::mpsc::Receiver<Option<os::Forecast>>>,
    media_rx: Option<std::sync::mpsc::Receiver<Option<os::Track>>>,
    track: Option<os::Track>,
    window_page: usize,
    scroll: usize,
    profiles: profiles::Profiles,
}
fn today(t: &os::Stats) -> Day {
    Day {
        year: t.year,
        month: t.month,
        day: t.day,
    }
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
        let stats = os::stats();
        let day = today(&stats);
        let data = if safe {
            Ok(Journal::default())
        } else {
            journal()
        };
        let writable = data.is_ok() && !safe;
        if data.is_err() {
            os::alert("Could not unlock local data. The saved journal will be left unchanged.")
        }
        let mut s = Self {
            watching: false,
            sequence: 0,
            kind: 0,
            confirm_clear: false,
            prefs,
            safe,
            can_save,
            stats,
            system: os::preferences(),
            pins: vec![],
            active: 0,
            running_ids: vec![],
            running: vec![],
            focus: Focus::default(),
            index: defaults(),
            query: String::new(),
            results: vec![],
            loading: false,
            offset: 0,
            found: 0,
            metrics: os::Metrics::default(),
            active_time: std::time::Duration::ZERO,
            last_activity: Instant::now(),
            volume: None,
            brightness: None,
            light_rx: None,
            today: day,
            day,
            tab: 0,
            input: Input::None,
            draft: String::new(),
            journal: data.unwrap_or_default(),
            writable,
            recent: vec![],
            context: None,
            notice: String::new(),
            forecast: None,
            weather_rx: None,
            towns: vec![],
            town_rx: None,
            updated: None,
            town_status: String::new(),
            track: None,
            media_rx: None,
            window_page: 0,
            scroll: 0,
            profiles: profiles::Profiles::load(safe),
        };
        s.volume = os::volume(None);
        s.metrics.sample();
        s.pins = s.make_pins();
        s
    }
    fn make_pins(&self) -> Vec<App> {
        let mut paths = defaults();
        paths.retain(|p| !self.prefs.unpinned.contains(p));
        for p in &self.prefs.pins {
            if self.index.contains(p) && !paths.contains(p) {
                paths.push(p.clone())
            }
        }
        paths.sort_by_key(|p| {
            self.prefs
                .pin_order
                .iter()
                .position(|v| v == p)
                .unwrap_or(usize::MAX)
        });
        paths
            .into_iter()
            .map(|path| {
                let mut app = App::new(path);
                if let Some(target) = os::shortcut_target(&app.path) {
                    app.id = dock::identity(&target)
                }
                app
            })
            .collect()
    }
    fn save(&self) {
        if self.can_save && self.prefs.save(&os::data().join("settings.json")).is_err() {
            os::alert("Could not save preferences. Changes will last until you quit.")
        }
    }
    fn store(&self) {
        if !self.writable {
            return;
        }
        let write = || -> std::io::Result<()> {
            let tmp = os::data().join("journal.new");
            std::fs::write(
                &tmp,
                os::protect(&serde_json::to_vec(&self.journal)?, true)?,
            )?;
            std::fs::rename(tmp, os::data().join("journal.dat"))
        };
        if write().is_err() {
            os::alert("Could not encrypt or save the local journal.")
        }
    }
    fn recent(&mut self) {
        self.recent = self
            .journal
            .recent
            .iter()
            .filter(|p| self.index.contains(p))
            .take(2)
            .cloned()
            .map(App::new)
            .collect()
    }
    fn search(&mut self) {
        let query = self.query.trim();
        let query = query.strip_prefix("open ").unwrap_or(query);
        if commands::resolve(query).is_some() && !self.query.trim().starts_with("open ") {
            self.results.clear();
            self.found = 0;
            self.offset = 0;
            return;
        }
        let mut found: Vec<_> = self
            .index
            .iter()
            .filter_map(|p| {
                let name = p.file_stem()?.to_string_lossy();
                let name = self
                    .pins
                    .iter()
                    .find(|app| app.path == *p)
                    .map_or(name.as_ref(), |app| app.name.as_str());
                Some((veyra_core::score(name, query)?, p))
            })
            .collect();
        found.sort_by_key(|(s, _)| *s);
        self.found = found.len();
        self.offset = self.offset.min(found.len().saturating_sub(1) / 12 * 12);
        self.results = found
            .into_iter()
            .skip(self.offset)
            .take(12)
            .map(|(_, p)| App::new(p.clone()))
            .collect();
    }
    fn fetch(&mut self) {
        if let Some(coords) = self.prefs.weather
            && self.weather_rx.is_none()
            && !self.safe
        {
            let (tx, rx) = std::sync::mpsc::channel();
            self.weather_rx = Some(rx);
            self.updated = Some(Instant::now());
            std::thread::spawn(move || {
                let _ = tx.send(os::forecast(coords));
            });
        }
    }
    fn transport(&mut self, command: os::Transport) {
        if self.safe || self.media_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.media_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(os::media(command));
        });
    }
    fn light(&mut self, display: usize, level: Option<u32>) {
        let (tx, rx) = std::sync::mpsc::channel();
        self.light_rx = Some(rx);
        self.brightness = level;
        std::thread::spawn(move || {
            let _ = tx.send(os::brightness(display, level));
        });
    }
    fn pending(&self) -> bool {
        self.town_rx.is_some()
            || self.media_rx.is_some()
            || self.weather_rx.is_some()
            || self.light_rx.is_some()
    }
    fn receive(&mut self) -> bool {
        let mut changed = false;
        if let Some(rx) = &self.town_rx
            && let Ok(results) = rx.try_recv()
        {
            self.town_status = match &results {
                None => "Search unavailable. Try again.",
                Some(items) if items.is_empty() => "No matching cities",
                _ => "Select a location",
            }
            .into();
            self.towns = results.unwrap_or_default();
            self.town_rx = None;
            changed = true;
        }
        if let Some(rx) = &self.light_rx
            && let Ok(v) = rx.try_recv()
        {
            self.brightness = v;
            self.light_rx = None;
            changed = true;
        }
        if let Some(rx) = &self.weather_rx
            && let Ok(f) = rx.try_recv()
        {
            self.forecast = f;
            self.weather_rx = None;
            changed = true
        }
        if let Some(rx) = &self.media_rx
            && let Ok(t) = rx.try_recv()
        {
            self.track = t;
            self.media_rx = None;
            changed = true
        }
        changed
    }
    fn refresh(&mut self) {
        self.stats = os::stats();
        let day = today(&self.stats);
        if self.day == self.today {
            self.day = day
        }
        self.today = day;
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.last_activity);
        self.last_activity = now;
        if !self.safe && self.prefs.active_time && elapsed.as_secs() < 10 && os::recent_input() {
            self.active_time += elapsed
        }
        self.metrics.sample();
        if !self.safe {
            let mut list = os::windows();
            if self.prefs.desktop_only {
                os::current_desktop(&mut list);
            }
            let foreground = unsafe { GetForegroundWindow() } as usize;
            if list.iter().any(|w| w.handle as usize == foreground) {
                self.active = foreground;
            }
            list.reverse();
            list.sort_by_key(|w| {
                self.running
                    .iter()
                    .position(|(v, _)| v.handle == w.handle)
                    .unwrap_or(usize::MAX)
            });
            if !list.iter().eq(self.running.iter().map(|(w, _)| w)) {
                self.running_ids = list
                    .iter()
                    .map(|w| {
                        w.image
                            .as_deref()
                            .map(dock::identity)
                            .unwrap_or_else(|| format!("hwnd:{:?}", w.handle))
                    })
                    .collect();
                let mut old = std::mem::take(&mut self.running);
                self.running = list
                    .into_iter()
                    .map(|w| {
                        let icon = if let Some(i) = old
                            .iter()
                            .position(|(v, _)| v.handle == w.handle && v.image == w.image)
                        {
                            old.swap_remove(i).1
                        } else {
                            w.icon()
                        };
                        (w, icon)
                    })
                    .collect();
            }
        }
    }
    fn launch(&mut self, path: PathBuf) {
        if !os::open(&path) {
            os::alert("Windows could not open this item. Check that it is still installed.")
        } else if self.index.contains(&path) {
            self.journal.record(path);
            self.store();
            self.recent();
        }
    }
    fn edit_pin(&mut self) {
        if let Some(path) = self.context.clone() {
            if defaults().contains(&path) {
                if self.prefs.unpinned.contains(&path) {
                    self.prefs.unpinned.retain(|p| p != &path)
                } else {
                    self.prefs.unpinned.push(path)
                }
            } else if self.prefs.pins.contains(&path) {
                self.prefs.pins.retain(|p| p != &path);
                self.prefs.pin_order.retain(|p| p != &path)
            } else if self.prefs.pins.len() < 12 && !defaults().contains(&path) {
                self.prefs.pins.push(path)
            } else {
                return;
            }
            self.pins = self.make_pins();
            self.save()
        }
    }
    fn submit(&mut self) -> Option<Action> {
        let text = self.draft.trim().to_owned();
        match self.input {
            Input::Timer => {
                if let Ok(v) = text.parse::<u32>()
                    && (1..=180).contains(&v)
                {
                    self.draft.clear();
                    self.input = Input::None;
                    return Some(Action::Timer(v));
                }
                self.notice = "Enter 1–180 minutes".into();
                return None;
            }
            Input::Task if !text.is_empty() && self.journal.tasks.len() < 128 => {
                self.journal.tasks.insert(0, text);
            }
            Input::Event => {
                if !self.journal.add_event(self.day, &text) {
                    self.notice = "Use 14:30 Meeting".into();
                    return None;
                }
            }
            _ => return None,
        }
        self.draft.clear();
        self.scroll = 0;
        self.input = Input::None;
        self.store();
        None
    }
}
struct Bar<'a> {
    hwnd: HWND,
    screen: os::Screen,
    glass: Option<os::glass::Glass>,
    engine: &'a Engine,
    surface: Option<Surface<'a>>,
    backdrop: Option<(Layout, Panel, [u32; 3], [f32; 5])>,
    panel: Panel,
    targets: Vec<([f32; 4], Action)>,
    hover: Option<Action>,
    selected: usize,
    keyboard: bool,
    springs: [Spring; 10],
    last: Instant,
    hidden: bool,
    anchor: f32,
    panel_count: usize,
    drag: Option<usize>,
    last_origin: f32,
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
            glass: os::glass::Glass::new(),
            engine,
            screen,
            surface: None,
            backdrop: None,
            panel: Panel::Closed,
            targets: vec![],
            hover: None,
            selected: 0,
            keyboard: false,
            springs: [Spring::default(); 10],
            last: Instant::now(),
            hidden: false,
            anchor: 0.,
            panel_count: 0,
            drag: None,
            last_origin: 0.,
        })
    }
    fn panel(&mut self, new: Panel) {
        self.panel = new;
        self.selected = 0;
        self.hover = None;
        self.keyboard = false;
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

    fn locate(&mut self, l: Option<isize>) {
        let target = if let Some(coord) = l {
            let Some(c) = &self.surface else { return };
            let x = c.dip(coord as i16 as i32);
            let y = c.dip((coord >> 16) as i16 as i32);
            self.targets
                .iter()
                .find(|([u, v, w, h], _)| x >= *u && x < u + w && y >= *v && y < v + h)
        } else {
            self.targets.get(self.selected)
        };
        if let Some(([x, _, width, _], _)) = target {
            self.anchor = self.last_origin + x + width / 2.
        }
    }
    fn position(&self, a: Action, l: isize) -> Option<u32> {
        let ([x, _, w, _], _) = self.targets.iter().find(|(_, v)| *v == a)?;
        let u = self.surface.as_ref()?.dip(l as i16 as i32);
        Some(((u - x) / w * 100.).clamp(0., 100.).round() as u32)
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
        if s.watching {
            windows_sys::Win32::System::DataExchange::AddClipboardFormatListener(first.hwnd);
        }
        if s.pending() {
            SetTimer(first.hwnd, 4, 160, None);
        }
        if s.focus.remaining(Instant::now()).is_some() {
            SetTimer(first.hwnd, 3, 1000, None);
        }
    }
    Ok(v)
}

fn shortcut_spec(index: usize) -> Option<(u32, u32)> {
    match index {
        1 => Some((MOD_ALT | MOD_NOREPEAT, VK_SPACE as u32)),
        2 => Some((MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'V' as u32)),
        _ => None,
    }
}
struct LauncherShortcut(usize);
impl LauncherShortcut {
    fn change(&mut self, index: usize) -> bool {
        if self.0 == index {
            return true;
        }
        unsafe {
            if index != 0 {
                let Some((mods, key)) = shortcut_spec(index) else {
                    return false;
                };
                if RegisterHotKey(null_mut(), index as i32, mods, key) == 0 {
                    return false;
                }
            }
            if self.0 != 0 {
                UnregisterHotKey(null_mut(), self.0 as i32);
            }
        }
        self.0 = index;
        true
    }
}
impl Drop for LauncherShortcut {
    fn drop(&mut self) {
        self.change(0);
    }
}

fn run(safe: bool) -> Result<(), &'static str> {
    let start = Instant::now();
    let engine = Engine::start()?;
    let _queue = os::glass::start();
    let mut state = State::new(safe);
    state.fetch();
    let bridge = if safe {
        None
    } else {
        os::bridge::Publisher::create()
    };
    let mut shortcut = LauncherShortcut(0);
    if !shortcut.change(state.prefs.shortcut) {
        state.prefs.shortcut = 0;
        os::alert("Launcher shortcut already in use. Choose another in Customize → Help.")
    }
    let mut views = bars(&engine, &state)?;
    os::log(if views.iter().all(|v| v.glass.is_some()) {
        "DWM backdrop ready"
    } else {
        "using fallback surface"
    });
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
        if let Some(link) = &bridge {
            link.publish(
                state.profiles.current,
                state.focus.remaining(Instant::now()).unwrap_or(0),
            );
        }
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
        let h = if m == WM_HOTKEY && shortcut.0 != 0 && w == shortcut.0 {
            views
                .iter()
                .find(|b| b.screen.primary)
                .map_or(clock, |b| b.hwnd)
        } else {
            h
        };
        let Some(b) = views.iter_mut().find(|v| v.hwnd == h) else {
            continue;
        };
        let mut action = None;
        let mut all = false;
        let mut keyboard = false;
        match m {
            WM_HOTKEY if shortcut.0 != 0 && w == shortcut.0 => {
                if b.hidden {
                    continue;
                }
                unsafe {
                    SetForegroundWindow(b.hwnd);
                }
                keyboard = true;
                b.selected = b
                    .targets
                    .iter()
                    .rposition(|(_, a)| *a == Action::Open(Panel::Apps))
                    .unwrap_or(0);
                action = Some(Action::Open(Panel::Apps));
            }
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
                b.drag = None;
                state.input = Input::None;
            }
            WM_CLIPBOARDUPDATE => {
                if !state.capture(true) {
                    continue;
                }
                all = true;
            }
            WM_TIMER if w == 1 => {
                if let Ok(list) = rx.try_recv() {
                    state.index.extend(list);
                    state.loading = false;
                    state.pins = state.make_pins();
                    state.recent();
                    if views.iter().any(|v| v.panel == Panel::Apps) {
                        state.search()
                    }
                }
                if views.iter().all(|v| v.hidden && os::fullscreen(v.screen)) {
                    continue;
                }
                state.refresh();
                if state
                    .updated
                    .is_some_and(|at| at.elapsed().as_secs() >= 1800)
                {
                    state.fetch();
                }
                if views.iter().any(|v| v.panel == Panel::Home) {
                    state.transport(os::Transport::Read)
                }
                state.volume = os::volume(None);
                if state.pending() {
                    unsafe {
                        SetTimer(clock, 4, 160, None);
                    }
                }
                for v in &mut views {
                    v.render(&state)?
                }
                continue;
            }
            WM_TIMER if w == 4 => {
                all = state.receive();
                if !state.pending() {
                    unsafe {
                        KillTimer(clock, 4);
                    }
                }
                if !all {
                    continue;
                }
            }
            WM_TIMER if w == 3 => {
                if state.focus.finish(Instant::now()) {
                    state.journal.sessions = state.journal.sessions.saturating_add(1);
                    state.store();
                    unsafe {
                        KillTimer(h, 3);
                        windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(0);
                    }
                }
                all = true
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
                if m == WM_MOUSEMOVE && b.panel == Panel::Closed {
                    b.locate(Some(l));
                }
                if b.hover == next {
                    continue;
                }
                b.hover = next;
                b.keyboard = false;
            }
            WM_LBUTTONDOWN => {
                if let Some(Action::Pin(i)) = b.hit(l) {
                    b.drag = Some(i);
                    unsafe {
                        SetCapture(h);
                    }
                    continue;
                }
            }
            WM_LBUTTONUP => {
                action = b.hit(l);
                if let Some(i) = b.drag.take() {
                    unsafe {
                        ReleaseCapture();
                    }
                    if let Some(Action::Pin(j)) = action
                        && j != i
                        && i < state.pins.len()
                        && j < state.pins.len()
                    {
                        let app = state.pins.remove(i);
                        state.pins.insert(j, app);
                        state.prefs.pin_order = state.pins.iter().map(|p| p.path.clone()).collect();
                        state.save();
                        action = None;
                        all = true;
                    }
                }
            }
            WM_MBUTTONUP => {
                if let Some(Action::Pin(i)) = b.hit(l) {
                    state.context = state.pins.get(i).map(|app| app.path.clone());
                    action = Some(Action::RunPin)
                }
            }
            WM_RBUTTONUP => {
                let hit = b.hit(l);
                if hit.is_some() {
                    b.locate(Some(l))
                } else {
                    b.anchor =
                        b.last_origin + b.surface.as_ref().map_or(0., |s| s.dip(l as i16 as i32));
                }
                state.context = match hit {
                    Some(Action::Pin(i)) => state.pins.get(i),
                    Some(Action::Launch(i)) => state.results.get(i),
                    Some(Action::Recent(i)) => state.recent.get(i),
                    _ => None,
                }
                .map(|app| app.path.clone());
                b.panel(if state.context.is_some() {
                    Panel::PinMenu
                } else {
                    Panel::Options
                });
            }
            WM_MOUSEWHEEL => {
                action = Some(Action::Page(if ((w >> 16) as i16) > 0 { -1 } else { 1 }));
            }
            WM_CHAR
                if matches!(b.panel, Panel::Apps | Panel::Clipboard | Panel::City)
                    || (b.panel == Panel::Home && state.input != Input::None) =>
            {
                if b.panel == Panel::City
                    && (w == 8 || char::from_u32(w as u32).is_some_and(|c| !c.is_control()))
                {
                    state.input = Input::Town;
                    state.town_rx = None;
                    state.town_status.clear();
                    state.towns.clear();
                }
                if b.panel == Panel::Clipboard {
                    state.input = Input::Filter;
                }
                let input = if b.panel == Panel::Apps {
                    &mut state.query
                } else {
                    &mut state.draft
                };
                if w == 8 {
                    input.pop();
                } else if let Some(ch) = char::from_u32(w as u32).filter(|c| !c.is_control())
                    && input.len() < 220
                {
                    input.push(ch)
                } else {
                    continue;
                }
                if b.panel == Panel::Apps {
                    state.offset = 0;
                    state.search();
                }
                state.notice.clear();
                state.scroll = 0;
                b.keyboard = true;
                b.selected = 0;
            }
            WM_KEYDOWN => {
                keyboard = true;
                b.keyboard = true;
                let count = if b.panel == Panel::Closed {
                    b.targets.len()
                } else {
                    b.panel_count
                };
                let n = count.max(1);
                match w as u16 {
                    VK_RETURN if b.panel == Panel::City && b.selected == 0 => {
                        action = Some(Action::FindTown)
                    }
                    VK_F1 => action = Some(Action::Open(Panel::Guide)),
                    VK_ESCAPE => {
                        if state.input != Input::None {
                            state.input = Input::None;
                            state.draft.clear();
                        } else {
                            b.panel(Panel::Closed)
                        }
                    }
                    VK_RETURN
                        if matches!(b.panel, Panel::Clipboard | Panel::Home)
                            && state.input == Input::Filter
                            && !state.draft.is_empty()
                            && b.selected == 0 =>
                    {
                        action = state.filtered().next().map(|(i, _)| Action::Copy(i));
                    }
                    VK_RETURN
                        if b.panel == Panel::Home
                            && !matches!(state.input, Input::None | Input::Filter) =>
                    {
                        action = Some(Action::Submit)
                    }
                    VK_RETURN
                        if b.panel == Panel::Apps
                            && !state.query.is_empty()
                            && state.results.is_empty()
                            && commands::resolve(&state.query).is_none() =>
                    {
                        continue;
                    }
                    VK_RETURN | VK_SPACE
                        if count > 0
                            && (w as u16 != VK_SPACE
                                || (b.panel != Panel::Apps && state.input == Input::None)) =>
                    {
                        action = b.targets.get(b.selected).map(|(_, a)| *a)
                    }
                    VK_UP | VK_LEFT | VK_DOWN | VK_TAB | VK_RIGHT => {
                        let step = if b.panel == Panel::Apps && matches!(w as u16, VK_UP | VK_DOWN)
                        {
                            6
                        } else {
                            1
                        };
                        b.selected = if matches!(w as u16, VK_UP | VK_LEFT) {
                            (b.selected + n - step % n) % n
                        } else {
                            (b.selected + step) % n
                        };
                    }
                    VK_NEXT | VK_PRIOR => {
                        action = Some(Action::Page(if w as u16 == VK_NEXT { 1 } else { -1 }))
                    }
                    VK_APPS => action = Some(Action::Open(Panel::Options)),
                    _ => continue,
                }
            }
            _ => continue,
        }
        if let Some(mut a) = action {
            state.notice.clear();
            if matches!(a, Action::Pin(_) | Action::Group(_))
                && let Some(i) = state.dock_window(b.screen, a)
            {
                a = Action::Switch(i);
            }
            if a != Action::Clear {
                state.confirm_clear = false
            }
            if a == Action::Submit {
                if let Some(next) = state.submit() {
                    a = next
                } else {
                    b.render(&state)?;
                    continue;
                }
            }
            match a {
                Action::Open(panel) => {
                    b.locate((!keyboard).then_some(l));
                    state.input = Input::None;
                    state.draft.clear();
                    state.scroll = 0;
                    if b.panel == panel {
                        b.panel(Panel::Closed)
                    } else {
                        match panel {
                            Panel::Apps => {
                                state.query.clear();
                                state.offset = 0;
                                state.search();
                            }
                            Panel::Quick => {
                                state.volume = os::volume(None);
                                state.light(b.screen.id as usize, None);
                            }
                            Panel::Clipboard => {
                                state.input = Input::Filter;
                                state.kind = 0;
                            }
                            Panel::Home => {
                                state.kind = 0;
                                state.day = state.today;
                                state.transport(os::Transport::Read);
                            }
                            Panel::City => {
                                state.input = Input::Town;
                                state.towns.clear();
                                state.town_status.clear();
                                state.town_rx = None;
                            }
                            Panel::Weather
                                if state.forecast.is_none()
                                    || state
                                        .updated
                                        .is_some_and(|at| at.elapsed().as_secs() > 1800) =>
                            {
                                state.fetch()
                            }
                            Panel::Windows => state.window_page = 0,
                            _ => {}
                        }
                        b.panel(panel);
                        b.keyboard = keyboard;
                    }
                }
                Action::Tab(i) => {
                    state.tab = i;
                    state.input = Input::None;
                    state.draft.clear();
                    state.scroll = 0;
                }
                Action::Week(dir) => state.day = state.day.offset(dir * 7),
                Action::Select(d) => state.day = d,
                Action::Edit(input) => {
                    state.input = input;
                    state.draft.clear();
                    state.scroll = 0;
                }
                Action::Delete(kind, i) => {
                    match kind {
                        0 if i < state.journal.clips.len() => {
                            state.journal.clips.remove(i);
                        }
                        1 if i < state.journal.tasks.len() => {
                            state.journal.tasks.remove(i);
                        }
                        2 if i < state.journal.events.len() => {
                            state.journal.events.remove(i);
                        }
                        _ => {}
                    }
                    state.store();
                    state.scroll = 0;
                    all = true;
                }
                Action::Stash => {
                    state.notice = if state.capture(false) {
                        "Saved to Stash"
                    } else {
                        "Clipboard empty, private or unsupported"
                    }
                    .into();
                    state.draft.clear();
                    state.kind = 0;
                    all = true;
                }
                Action::Watch => state.listen(clock),
                Action::Kind(kind) => {
                    state.kind = kind;
                    state.scroll = 0;
                }
                Action::Limit => {
                    state.prefs.history_limit = match state.prefs.history_limit {
                        12 => 24,
                        24 => 48,
                        _ => 12,
                    };
                    state.save();
                    state.notice = "Limit applies to future captures".into();
                }
                Action::PinClip(i) => {
                    let full = state.journal.clips.iter().filter(|c| c.pinned).count() >= 16;
                    if let Some(clip) = state.journal.clips.get_mut(i) {
                        if !clip.pinned && full {
                            state.notice = "Unpin an item first (16 pins)".into()
                        } else {
                            clip.pinned ^= true;
                            state.journal.trim(state.prefs.history_limit);
                            state.store();
                            state.scroll = 0;
                        }
                    }
                }
                Action::Clear => {
                    if state.confirm_clear {
                        state.journal.clips.retain(|c| c.pinned);
                        state.scroll = 0;
                        state.store();
                        state.confirm_clear = false;
                    } else {
                        state.confirm_clear = true;
                    }
                }
                Action::Copy(i) => {
                    state.notice = if state.copy_item(h, i) {
                        "Copied"
                    } else {
                        "Clipboard busy"
                    }
                    .into();
                }
                Action::Calculation => {
                    if let Some(value) = commands::calc(&state.query) {
                        state.notice = if unsafe { os::copy_text(h, &value) } {
                            format!("Copied {value}")
                        } else {
                            "Clipboard busy".into()
                        }
                    }
                }
                Action::SetVolume(level) => {
                    state.volume = os::volume(Some(level));
                    if state.volume.is_some() {
                        b.panel(Panel::Closed)
                    } else {
                        state.notice = "Volume unavailable".into()
                    }
                }
                Action::Timer(minutes) => {
                    if b.panel == Panel::Apps {
                        state.focus = Default::default();
                        b.panel(Panel::Closed);
                    }
                    state.focus.toggle(minutes);
                    all = true;
                    unsafe {
                        if state.focus.remaining(Instant::now()).is_some() {
                            SetTimer(clock, 3, 1000, None);
                        } else {
                            KillTimer(clock, 3);
                        }
                    }
                }
                Action::Media(mut cmd) => {
                    if let os::Transport::Seek(_) = cmd {
                        cmd = os::Transport::Seek(b.position(a, l).unwrap_or(0))
                    }
                    state.transport(cmd)
                }
                Action::Volume | Action::Brightness => {
                    let volume = a == Action::Volume;
                    let value = if keyboard {
                        Some(
                            (if volume {
                                state.volume
                            } else {
                                state.brightness
                            })
                            .unwrap_or(0)
                            .saturating_add(5)
                            .min(100),
                        )
                    } else {
                        b.position(a, l)
                    };
                    if volume {
                        state.volume = os::volume(value)
                    } else if state.light_rx.is_none() {
                        state.light(b.screen.id as usize, value)
                    }
                }
                Action::FindTown => {
                    if state.safe {
                        state.town_status = "Weather search is disabled in safe mode".into();
                    } else if state.draft.trim().chars().count() < 2 {
                        state.town_status = "Enter at least two letters".into()
                    } else if state.town_rx.is_none() {
                        let (tx, rx) = std::sync::mpsc::channel();
                        let name = state.draft.clone();
                        state.town_rx = Some(rx);
                        state.towns.clear();
                        state.town_status = "Searching…".into();
                        std::thread::spawn(move || {
                            let _ = tx.send(os::towns(&name));
                        });
                    }
                }
                Action::ChooseTown(i) => {
                    if let Some(town) = state.towns.get(i) {
                        state.prefs.weather = Some(town.coords);
                        state.prefs.city = Some(town.name.clone());
                        state.weather_rx = None;
                        state.forecast = None;
                        state.save();
                        state.fetch();
                        state.input = Input::None;
                        b.panel(Panel::Weather);
                        all = true;
                    }
                }
                Action::DisableWeather => {
                    state.prefs.weather = None;
                    state.prefs.city = None;
                    state.forecast = None;
                    state.weather_rx = None;
                    state.updated = None;
                    state.save();
                    state.input = Input::None;
                    b.panel(Panel::Weather);
                    all = true;
                }
                Action::WeatherRefresh => state.fetch(),
                Action::Page(dir) => {
                    match b.panel {
                        Panel::Apps => {
                            state.offset = state.offset.saturating_add_signed(dir as isize * 12);
                            state.search();
                        }
                        Panel::Windows => {
                            state.window_page = state
                                .window_page
                                .saturating_add_signed(dir as isize)
                                .min(state.running.len().saturating_sub(1) / 7)
                        }
                        Panel::Clipboard => {
                            let count = state.filtered().count();
                            state.scroll = state
                                .scroll
                                .saturating_add_signed(dir as isize * 5)
                                .min(count.saturating_sub(1) / 5 * 5);
                        }
                        Panel::Home => {
                            let count = if state.tab == 0 {
                                state.filtered().count()
                            } else {
                                state.journal.tasks.len()
                            };
                            state.scroll = state
                                .scroll
                                .saturating_add_signed(dir as isize * 3)
                                .min(count.saturating_sub(1) / 3 * 3);
                        }
                        _ => {}
                    }
                    b.selected = 0;
                }
                Action::ShowDesktop => {
                    b.panel(Panel::Closed);
                    if !os::toggle_desktop() {
                        os::alert("Windows could not toggle the desktop.")
                    }
                }
                Action::Toggle(i) => {
                    match i {
                        0 => state.prefs.theme = Theme::System,
                        1 => state.prefs.theme = Theme::Dark,
                        2 => state.prefs.theme = Theme::Light,
                        3 => state.prefs.top ^= true,
                        4 => state.prefs.primary_only ^= true,
                        5 => state.prefs.memory ^= true,
                        6 => state.prefs.motion ^= true,
                        7 => state.prefs.cpu ^= true,
                        8 => state.prefs.disk ^= true,
                        9 => state.prefs.desktop_only ^= true,
                        13 => state.prefs.network ^= true,
                        14 => state.prefs.active_time ^= true,
                        15 => state.prefs.desktop ^= true,
                        16 => state.prefs.profiles ^= true,
                        10 => {
                            state.prefs.theme = if state.prefs.theme == Theme::Dark
                                || state.prefs.theme == Theme::System && !state.system.0
                            {
                                Theme::Light
                            } else {
                                Theme::Dark
                            }
                        }
                        _ => {}
                    }
                    state.save();
                    all = true;
                    if matches!(i, 3 | 4) {
                        views = bars(&engine, &state)?;
                        continue;
                    }
                }
                Action::Shortcut(index) => {
                    if !state.can_save {
                        state.notice = "Shortcut changes unavailable in this session".into()
                    } else if shortcut.change(index) {
                        state.prefs.shortcut = index;
                        state.save();
                    } else {
                        state.notice = "Shortcut already in use. Choose another.".into()
                    }
                }
                Action::Profile(i) => {
                    if state.can_save {
                        state.profiles.select(i, &mut state.prefs);
                        state.prefs.shortcut = shortcut.0;
                        state.pins = state.make_pins();
                        state.save();
                        views = bars(&engine, &state)?;
                        continue;
                    }
                }
                Action::PinEdit => {
                    state.edit_pin();
                    b.panel(Panel::Closed);
                    all = true;
                }
                Action::Snap(i, side) => {
                    if let Some((win, _)) = state.running.get(i) {
                        win.snap(b.screen, side);
                    }
                    b.panel(Panel::Closed);
                }
                Action::Switch(i) => {
                    if let Some((win, _)) = state.running.get(i)
                        && win.activate()
                    {
                        state.active = win.handle as usize;
                        all = true;
                    } else {
                        os::log("foreground denied")
                    }
                    b.panel(Panel::Closed);
                }
                Action::Quit => unsafe {
                    PostQuitMessage(0);
                },
                _ => {
                    let target = match a {
                        Action::Files => commands::file_search(&state.query),
                        Action::Pin(i) => state.pins.get(i).map(|p| p.path.clone()),
                        Action::Launch(i) => state.results.get(i).map(|p| p.path.clone()),
                        Action::Recent(i) => state.recent.get(i).map(|p| p.path.clone()),
                        Action::Setting(i) => Some(PathBuf::from(QUICK[i].2)),
                        Action::RunPin => state.context.clone(),
                        _ => None,
                    };
                    if let Some(p) = target {
                        b.panel(Panel::Closed);
                        state.launch(p);
                    }
                }
            }
            if state.pending() {
                unsafe {
                    SetTimer(clock, 4, 160, None);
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
    if os::setup::handle("Veyra") {
        return;
    }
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
