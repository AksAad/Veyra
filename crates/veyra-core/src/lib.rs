use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{fs, io};

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Try,
    Safe,
    Quit,
    Restore,
    Watch(u32),
}
pub fn parse(args: &[String]) -> Option<Mode> {
    match args {
        [] => Some(Mode::Try),
        [v] => match v.as_str() {
            "--try" => Some(Mode::Try),
            "--safe-mode" => Some(Mode::Safe),
            "--restore" => Some(Mode::Restore),
            "--quit" => Some(Mode::Quit),
            _ => None,
        },
        [flag, pid] if flag == "--watch" => pid.parse().ok().filter(|n| *n > 0).map(Mode::Watch),
        _ => None,
    }
}
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub theme: Theme,
    pub top: bool,
    pub primary_only: bool,
    pub memory: bool,
    pub motion: bool,
    pub focus_minutes: u32,
    pub history_limit: usize,
    pub shortcut: usize,
    pub accent: Option<String>,
    pub unpinned: Vec<PathBuf>,
    pub pins: Vec<PathBuf>,
    pub pin_order: Vec<PathBuf>,
    pub city: Option<String>,
    pub desktop_only: bool,
    pub profiles: bool,
    pub cpu: bool,
    pub disk: bool,
    pub network: bool,
    pub active_time: bool,
    pub desktop: bool,
    pub weather: Option<[i32; 2]>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            top: false,
            primary_only: false,
            memory: true,
            motion: true,
            focus_minutes: 25,
            history_limit: 24,
            shortcut: 0,
            accent: None,
            unpinned: vec![],
            pins: vec![],
            pin_order: vec![],
            city: None,
            weather: None,
            desktop_only: true,
            cpu: true,
            disk: true,
            profiles: true,
            network: false,
            active_time: false,
            desktop: false,
        }
    }
}
impl Settings {
    pub fn color(&self) -> Option<u32> {
        let hex = self.accent.as_ref()?.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(hex, 16).ok().map(|v| v | 0xff000000)
    }
    pub fn load(p: &Path) -> io::Result<Self> {
        let file = match fs::File::open(p) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        if file.metadata()?.len() > 65536 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let v: Self = serde_json::from_reader(file)?;
        if v.shortcut > 2
            || ![12, 24, 48].contains(&v.history_limit)
            || v.unpinned.len() > 5
            || v.pins.len() > 12
            || v.pin_order.len() > 20
            || v.weather.is_some_and(|[a, b]| {
                !(-90000..=90000).contains(&a) || !(-180000..=180000).contains(&b)
            })
            || !(1..=180).contains(&v.focus_minutes)
            || (v.accent.is_some() && v.color().is_none())
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(v)
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let temp = path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temp, path)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub slots: usize,
    pub wide: bool,
    pub memory: bool,
    pub cpu: bool,
    pub disk: bool,
    pub network: bool,
    pub active_time: bool,
    pub desktop: bool,
    pub tasks: bool,
    pub settings: bool,
    pub width: i32,
}
impl Layout {
    pub fn new(room: i32, p: &Settings, apps: usize) -> Self {
        // Every optional island owns its trailing gap. Reserve app access first.
        let wide = room >= 630;
        let mut width = if wide {
            292 + 8 + 146 + 8 + 52
        } else {
            100 + 8 + 90 + 8 + 52
        };
        let slots = apps.min(8).min(((room - width) / 42).max(0) as usize);
        width += slots as i32 * 42;
        let mut add = |enabled: bool, amount: i32| {
            if enabled && width + amount <= room {
                width += amount;
                true
            } else {
                false
            }
        };
        let settings = add(true, 48);
        let cpu = add(p.cpu, 142);
        let memory = add(p.memory, 140);
        let disk = add(p.disk, 136);
        let desktop = add(p.desktop, 48);
        let network = add(p.network, 176);
        let active_time = add(p.active_time, 120);
        let tasks = add(p.profiles, 132);
        Self {
            slots,
            network,
            active_time,
            desktop,
            wide,
            memory,
            cpu,
            disk,
            tasks,
            settings,
            width,
        }
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Popup {
    pub left: f32,
    pub top: f32,
    pub scale: f32,
    pub height: f32,
    pub width: f32,
}
impl Popup {
    pub fn place(work: [f32; 2], button: f32, size: [f32; 2], top: bool) -> Self {
        let [w, h] = size;
        let scale = ((work[0] - 32.) / w)
            .min((work[1] - 98.) / h)
            .clamp(0.1, 1.);
        let width = w * scale;
        let height = h * scale;
        Self {
            left: (button - width / 2.).clamp(16., (work[0] - width - 16.).max(16.)),
            top: if top { 74. } else { work[1] - 74. - height },
            width,
            height,
            scale,
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}
impl Day {
    pub fn days(self) -> i32 {
        let y = self.year;
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
            2 => 28,
            _ => 31,
        }
    }
    pub fn offset(mut self, n: i32) -> Self {
        self.day += n;
        while self.day < 1 {
            self.month -= 1;
            if self.month < 1 {
                self.month = 12;
                self.year -= 1
            }
            self.day += self.days();
        }
        while self.day > self.days() {
            self.day -= self.days();
            self.month += 1;
            if self.month > 12 {
                self.month = 1;
                self.year += 1
            }
        }
        self
    }
    pub fn weekday(self) -> i32 {
        let y = self.year - i32::from(self.month < 3);
        let shift = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][(self.month - 1) as usize];
        (y + y / 4 - y / 100 + y / 400 + shift + self.day + 6).rem_euclid(7)
    }
    pub fn month_name(self) -> &'static str {
        [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][(self.month - 1) as usize]
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pub tasks: Vec<String>,
    pub events: Vec<(Day, String)>,
    #[serde(deserialize_with = "read_clips", serialize_with = "save_clips")]
    pub clips: Vec<Clip>,
    pub recent: Vec<PathBuf>,
    pub sessions: u32,
}
impl Journal {
    pub fn record(&mut self, path: PathBuf) {
        self.recent.retain(|p| *p != path);
        self.recent.insert(0, path);
        self.recent.truncate(6);
    }
    pub fn add_event(&mut self, day: Day, text: &str) -> bool {
        let Some((clock, title)) = text.split_once(' ') else {
            return false;
        };
        let Some((h, m)) = clock.split_once(':') else {
            return false;
        };
        let (Ok(h), Ok(m)) = (h.parse::<u8>(), m.parse::<u8>()) else {
            return false;
        };
        if h > 23
            || m > 59
            || title.trim().is_empty()
            || text.len() > 240
            || self.events.len() >= 256
        {
            return false;
        }
        self.events
            .push((day, format!("{h:02}:{m:02} {}", title.trim())));
        self.events.sort();
        true
    }
}
#[derive(Default)]
pub struct Focus(Option<Instant>);
impl Focus {
    pub fn toggle(&mut self, minutes: u32) {
        self.0 = if self.0.is_some() {
            None
        } else {
            Some(Instant::now() + Duration::from_secs(minutes as u64 * 60))
        };
    }
    pub fn remaining(&self, now: Instant) -> Option<u64> {
        self.0
            .map(|end| end.saturating_duration_since(now).as_secs_f32().ceil() as u64)
    }
    pub fn finish(&mut self, now: Instant) -> bool {
        if self.remaining(now) == Some(0) {
            self.0 = None;
            true
        } else {
            false
        }
    }
}
pub fn score(name: &str, query: &str) -> Option<usize> {
    let s = name.to_lowercase();
    let mut chars = s.char_indices();
    let mut cost = 0;
    for ch in query
        .to_lowercase()
        .chars()
        .filter(|ch| !ch.is_whitespace())
    {
        cost += chars.find(|(_, c)| *c == ch)?.0;
    }
    Some(cost)
}
#[derive(Default, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    velocity: f32,
}
impl Spring {
    pub fn update(&mut self, goal: f32, dt: f32, motion: bool) -> bool {
        let offset = self.value - goal;
        let speed = self.velocity + 36. * offset;
        let decay = (-36. * dt).exp();
        self.value = goal + (offset + speed * dt) * decay;
        self.velocity = (self.velocity - 36. * speed * dt) * decay;
        if !motion || ((self.value - goal).abs() < 0.005 && self.velocity.abs() < 0.2) {
            self.value = goal;
            self.velocity = 0.;
            false
        } else {
            true
        }
    }
}
/// Strings written by Preview 2 are upgraded on read. Only explicit pins
/// and manual captures survive a restart. Image payloads stay in memory.
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedClip {
    Legacy(String),
    Current(Clip),
}
fn read_clips<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Clip>, D::Error> {
    Ok(Vec::<SavedClip>::deserialize(d)?
        .into_iter()
        .map(|saved| match saved {
            SavedClip::Legacy(text) => Clip::new(text, true),
            SavedClip::Current(c) => c,
        })
        .collect())
}
fn save_clips<S: serde::Serializer>(items: &[Clip], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(
        items
            .iter()
            .filter(|c| c.image.is_empty() && (c.saved || c.pinned)),
    )
}
#[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
pub struct Clip {
    pub text: String,
    pub pinned: bool,
    pub saved: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    #[serde(skip)]
    pub image: Vec<u8>,
    #[serde(skip)]
    pub png: bool,
}
impl Clip {
    pub fn new(text: String, saved: bool) -> Self {
        Self {
            text,
            saved,
            ..Default::default()
        }
    }
    pub fn kind(&self) -> usize {
        if !self.image.is_empty() {
            4
        } else if !self.files.is_empty() {
            3
        } else if self.text.starts_with("https://") || self.text.starts_with("http://") {
            2
        } else {
            1
        }
    }
    pub fn matches(&self, kind: usize, query: &str) -> bool {
        (kind == 0 || kind == self.kind())
            && (query.is_empty()
                || self.text.to_lowercase().contains(query)
                || self.files.iter().any(|f| f.to_lowercase().contains(query)))
    }
    fn bytes(&self) -> usize {
        self.text.len() + self.files.iter().map(String::len).sum::<usize>()
    }
}
impl Journal {
    pub fn capture(&mut self, mut clip: Clip, limit: usize) -> bool {
        if clip.text.trim().is_empty() || clip.bytes() > 8192 || clip.image.len() > 8 * 1024 * 1024
        {
            return false;
        }
        if let Some(i) = self
            .clips
            .iter()
            .position(|c| c.text == clip.text && c.files == clip.files && c.image == clip.image)
        {
            let old = self.clips.remove(i);
            clip.pinned = old.pinned;
            clip.saved |= old.saved;
        }
        self.clips.insert(0, clip);
        self.trim(limit);
        true
    }
    pub fn trim(&mut self, limit: usize) {
        self.clips.sort_by_key(|c| !c.pinned);
        let mut image_bytes = 0;
        let mut free = limit;
        self.clips.retain(|c| {
            if c.pinned {
                return true;
            }
            if free == 0 || image_bytes + c.image.len() > 24 * 1024 * 1024 {
                return false;
            }
            image_bytes += c.image.len();
            free -= 1;
            true
        });
    }
}
#[cfg(test)]
mod clip_tests {
    use super::*;
    #[test]
    fn old_data_and_ephemeral_items() {
        let mut j: Journal = serde_json::from_str(r#"{"clips":["keep"]}"#).unwrap();
        j.clips[0].pinned = true;
        for text in ["test", "https://example.org", "test"] {
            assert!(j.capture(Clip::new(text.into(), false), 2))
        }
        assert_eq!(j.clips.len(), 3);
        assert_eq!(j.clips[0].text, "keep");
        assert!(j.clips[2].matches(2, "example"));
        let stored = serde_json::to_vec(&j).unwrap();
        let restored: Journal = serde_json::from_slice(&stored).unwrap();
        assert_eq!(restored.clips.len(), 1);
        assert!(restored.clips[0].pinned);
        j.trim(0);
        assert_eq!(j.clips.len(), 1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_only() {
        assert_eq!(parse(&[]), Some(Mode::Try));
        assert_eq!(parse(&["--try".into()]), Some(Mode::Try));
        assert_eq!(parse(&["--replace".into()]), None);
        assert_eq!(parse(&["--watch".into(), "0".into()]), None);
        assert_eq!(parse(&["--quit".into(), "--try".into()]), None);
    }
    #[test]
    fn fit() {
        for n in 300..2200 {
            let l = Layout::new(n, &Settings::default(), 100);
            assert!(l.width <= n);
            assert!(l.slots <= 9);
        }
    }
    #[test]
    fn anchors_are_stable() {
        for w in [480., 920., 1920.] {
            for x in [10., w / 2., w - 10.] {
                for size in [[640., 604.], [384., 460.], [456., 796.], [400., 376.]] {
                    let p = Popup::place([w, 730.], x, size, false);
                    assert!(p.left >= 15.99 && p.left + p.width <= w - 15.99 && p.top >= 23.99);
                    assert!((p.top + p.height - 656.).abs() < 0.1);
                    if x == w / 2. {
                        assert!((p.left + p.width / 2. - x).abs() < 0.1)
                    }
                    assert_eq!(Popup::place([w, 730.], x, size, true).top, 74.);
                }
            }
        }
    }
    #[test]
    fn calendar() {
        let day = Day {
            year: 2024,
            month: 3,
            day: 1,
        };
        assert_eq!(day.offset(-1).day, 29);
        assert_eq!(day.weekday(), 4);
        assert_eq!(day.offset(-100).offset(100), day);
        let mut j = Journal::default();
        assert!(j.add_event(day, "9:30 Meet"));
        assert!(!j.add_event(day, "25:00 no"));
        j.capture(Clip::new("a".into(), true), 24);
        j.capture(Clip::new("a".into(), true), 24);
        assert_eq!(j.clips.len(), 1);
    }
    #[test]
    fn fuzzy() {
        assert!(score("Visual Studio Code", "vsc").is_some());
        assert!(score("Word", "rw").is_none());
        assert!(score("Paint", "pa") < score("Notepad", "pa"))
    }
    #[test]
    fn focus_once() {
        let mut f = Focus::default();
        f.toggle(1);
        let end = Instant::now() + Duration::from_secs(61);
        assert!(f.finish(end));
        assert!(!f.finish(end));
    }
    #[test]
    fn motion() {
        let mut s = Spring::default();
        for _ in 0..60 {
            s.update(1., 0.016, true);
        }
        assert_eq!(s.value, 1.);
        assert!(!s.update(0., 0., false));
        assert_eq!(s.value, 0.);
    }
    #[test]
    fn preferences() {
        let p = std::env::temp_dir().join(format!("veyra-{}.json", std::process::id()));
        let mut c = Settings {
            accent: Some("#8812AB".into()),
            ..Settings::default()
        };
        c.save(&p).unwrap();
        assert_eq!(Settings::load(&p).unwrap(), c);
        assert_eq!(c.color(), Some(0xff8812ab));
        c.focus_minutes = 0;
        c.save(&p).unwrap();
        assert!(Settings::load(&p).is_err());
        fs::remove_file(p).unwrap();
    }
}
