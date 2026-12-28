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
    pub accent: Option<String>,
    pub pins: Vec<PathBuf>,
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
            accent: None,
            pins: vec![],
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
        if v.pins.len() > 5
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub slots: i32,
    pub memory: bool,
    pub time: bool,
    pub width: i32,
}
impl Layout {
    pub fn new(available: i32, want_memory: bool, apps: usize) -> Self {
        let mut width = 44 + 16 + 8 + 132 + 8 + 80;
        let time = available >= width + 88;
        if time {
            width += 88
        }
        let memory = want_memory && available >= width + 112 + 3 * 44;
        if memory {
            width += 112
        }
        let slots = ((available - width) / 44).clamp(0, apps.min(9) as i32);
        Self {
            slots,
            memory,
            time,
            width: width + slots * 44,
        }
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
            let l = Layout::new(n, true, 100);
            assert!(l.width <= n);
            assert!(l.slots <= 9);
        }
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
