//! The active workspace lives in the ordinary config sections. Only inactive
//! workspaces need snapshots. Selecting one never runs programs or moves windows.
use crate::config::{Bar, Config, Home, Look, QuickCfg, Status};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspaces {
    pub active: usize,
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub windows: Vec<Placement>,
    saved: Option<Preferences>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub app: String,
    pub monitor: String,
    // Reference coordinates in the original monitor's work area. No titles.
    pub bounds: [i32; 4],
    pub area: [i32; 2],
    pub maximized: bool,
    pub pid: u32,
    pub handle: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Preferences {
    look: Look,
    bar: Bar,
    quick: QuickCfg,
    status: Status,
    home: Home,
    quiet: bool,
    muted: Vec<String>,
    seconds: u32,
    shots: bool,
}

impl Preferences {
    fn capture(c: &Config) -> Self {
        let mut home = c.home.clone();
        home.notifications = false; // Permission stays with the account.
        Self {
            look: c.look.clone(),
            bar: c.bar.clone(),
            quick: c.quick.clone(),
            status: c.status.clone(),
            home,
            quiet: c.alerts.do_not_disturb,
            muted: c.alerts.muted.clone(),
            seconds: c.alerts.seconds,
            shots: c.alerts.shots,
        }
    }
    fn apply(self, c: &mut Config) {
        let notifications = c.home.notifications;
        (c.look, c.bar, c.quick, c.status, c.home) = (self.look, self.bar, self.quick, self.status, self.home);
        c.home.notifications = notifications;
        c.alerts.do_not_disturb = self.quiet;
        c.alerts.muted = self.muted;
        c.alerts.seconds = self.seconds;
        c.alerts.shots = self.shots;
    }
}

impl Default for Workspaces {
    fn default() -> Self {
        let profiles = ["Personal", "Coding", "Work", "Study", "Gaming"].into_iter().map(|s| Profile { name: s.into(), ..Default::default() }).collect();
        Self { active: 0, profiles }
    }
}
fn clean(name: &str) -> String {
    name.trim().chars().filter(|c| !c.is_control()).take(32).collect::<String>().trim().to_string()
}
impl Workspaces {
    pub fn current(&self) -> &Profile {
        &self.profiles[self.active]
    }
    pub fn repair(&mut self) {
        if self.profiles.is_empty() {
            *self = Self::default();
        }
        if self.active >= self.profiles.len() {
            self.active = 0;
        }
        self.profiles[self.active].saved = None;
        for (i, p) in self.profiles.iter_mut().enumerate() {
            p.name = clean(&p.name);
            if p.name.is_empty() {
                p.name = format!("Workspace {}", i + 1);
            }
        }
    }
    pub fn rename(&mut self, name: &str) -> bool {
        let name = clean(name);
        if name.is_empty() || self.profiles.iter().enumerate().any(|(i, p)| i != self.active && p.name.to_lowercase() == name.to_lowercase()) {
            return false;
        }
        self.profiles[self.active].name = name;
        true
    }
    pub fn step(&mut self, i: usize, up: bool) {
        let j = if up { i.saturating_sub(1) } else { i.saturating_add(1) };
        if i >= self.profiles.len() || j >= self.profiles.len() {
            return;
        }
        self.profiles.swap(i, j);
        if self.active == i {
            self.active = j;
        } else if self.active == j {
            self.active = i;
        }
    }
    pub fn remove(&mut self, i: usize) {
        if i == self.active || i >= self.profiles.len() {
            return;
        }
        self.profiles.remove(i);
        if self.active > i {
            self.active -= 1;
        }
    }
}
impl Config {
    pub fn switch_workspace(&mut self, to: usize) {
        if to >= self.workspaces.profiles.len() || to == self.workspaces.active {
            return;
        }
        let before = Preferences::capture(self);
        let ws = &mut self.workspaces;
        // Seed each initial preset once, using the user's existing layout and pins.
        for profile in &mut ws.profiles {
            if profile.saved.is_none() {
                let mut prefs = before.clone();
                if let Some((accent, minutes)) = match profile.name.as_str() {
                    "Coding" => Some(("#82c8ff", 50)),
                    "Work" => Some(("#74d9c2", 45)),
                    "Study" => Some(("#d1aeff", 25)),
                    "Gaming" => Some(("#ffad85", 60)),
                    _ => None,
                } {
                    prefs.look.accent = accent.into();
                    prefs.home.focus_minutes = minutes;
                }
                profile.saved = Some(prefs);
            }
        }
        ws.profiles[ws.active].saved = Some(before);
        let selected = ws.profiles[to].saved.take().unwrap();
        ws.active = to;
        selected.apply(self);
        self.repair();
    }
    pub fn add_workspace(&mut self, duplicate: bool) {
        let ws = &mut self.workspaces;
        let base = if duplicate { format!("{} copy", ws.current().name.chars().take(20).collect::<String>()) } else { "Workspace".into() };
        let name = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base} {n}") }).find(|name| !ws.profiles.iter().any(|p| p.name.to_lowercase() == name.to_lowercase())).unwrap();
        let windows = if duplicate { ws.current().windows.clone() } else { vec![] };
        let i = ws.profiles.len();
        let saved = if duplicate { Preferences::capture(self) } else { Preferences::capture(&Config::desktop()) };
        self.workspaces.profiles.push(Profile { name, windows, saved: Some(saved) });
        self.switch_workspace(i);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_keeps_pins_look_focus_and_privacy_separate() {
        let mut c = Config::desktop();
        c.bar.pins = Some(vec!["editor".into()]);
        c.look.accent = "#ffab44".into();
        c.switch_workspace(1);
        assert_eq!(c.home.focus_minutes, 50);
        c.bar.pins = Some(vec!["chrome-profile:2".into()]);
        c.bar.start_pins = Some(vec!["terminal".into()]);
        c.bar.hover_percent = 180;
        c.feeds.clipboard = true;
        c.home.notifications = true;
        c.alerts.do_not_disturb = true;
        c.general.replace_taskbar = false;
        let mut c = Config::parse(&c.text().unwrap());
        assert_eq!(c.workspaces.current().name, "Coding");
        c.switch_workspace(0);
        assert_eq!(c.bar.pins.as_ref().unwrap().as_slice(), ["editor"]);
        assert_eq!(c.look.accent, "#ffab44");
        assert!(!c.alerts.do_not_disturb);
        assert!(c.feeds.clipboard && c.home.notifications && !c.general.replace_taskbar);
        c.switch_workspace(1);
        assert_eq!(c.bar.hover_percent, 180);
        assert_eq!(c.bar.start_pins.unwrap(), ["terminal"]);
        assert_eq!(c.bar.pins.unwrap(), ["chrome-profile:2"]);
    }
    #[test]
    fn custom_profiles_are_independent_and_can_be_managed() {
        let mut c = Config::desktop();
        c.add_workspace(true);
        assert!(!c.workspaces.rename(" Personal "));
        assert!(!c.workspaces.rename("  "));
        assert!(c.workspaces.rename(" Design "));
        c.workspaces.step(5, true);
        c.workspaces.remove(4);
        assert_eq!(c.workspaces.current().name, "Design");
        c.workspaces.remove(0);
        assert_eq!(c.workspaces.current().name, "Design");
        c.add_workspace(false);
        assert_eq!(c.workspaces.current().name, "Workspace");
        c.switch_workspace(3);
        assert_eq!(c.workspaces.current().name, "Design");
    }
    #[test]
    fn older_files_and_invalid_indices_start_safely() {
        let c = Config::parse("[workspaces]\nactive=25\nprofiles=[]");
        assert_eq!(c.workspaces.current().name, "Personal");
        assert_eq!(Config::parse("[bar]\nicon_size=30").bar.icon_size, 30.0);
    }
}
