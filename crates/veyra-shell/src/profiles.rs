use super::*;
pub const NAMES: [&str; 5] = ["Personal", "Coding", "Work", "Study", "Gaming"];
pub struct Profiles {
    pub current: usize,
    slots: [Settings; 5],
}
impl Profiles {
    pub fn load(safe: bool) -> Self {
        let dir = os::data();
        let current = if safe {
            0
        } else {
            std::fs::read_to_string(dir.join("active-profile"))
                .ok()
                .and_then(|s| s.parse().ok())
                .filter(|i: &usize| *i < NAMES.len())
                .unwrap_or(0)
        };
        let slots = std::array::from_fn(|i| {
            let default = Settings {
                top: i == 1,
                primary_only: i == 4,
                cpu: i != 4,
                disk: i == 1 || i == 0,
                memory: i != 4,
                focus_minutes: [25, 50, 30, 45, 60][i],
                ..Settings::default()
            };
            let file = dir.join(format!("profile-{i}.json"));
            if safe || !file.exists() {
                default
            } else {
                Settings::load(&file).unwrap_or(default)
            }
        });
        Self { current, slots }
    }
    pub fn select(&mut self, index: usize, prefs: &mut Settings) {
        if index >= NAMES.len() || self.current == index {
            return;
        }
        let dir = os::data();
        if prefs
            .save(&dir.join(format!("profile-{}.json", self.current)))
            .is_err()
            || std::fs::write(dir.join("active-profile"), index.to_string()).is_err()
        {
            os::alert("Could not save workspace");
            return;
        }
        self.slots[self.current] = prefs.clone();
        let weather = prefs.weather;
        let city = prefs.city.clone();
        *prefs = self.slots[index].clone();
        prefs.weather = weather;
        prefs.city = city;
        self.current = index;
    }
}
