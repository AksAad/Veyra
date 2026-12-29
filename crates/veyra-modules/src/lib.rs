//! Small, statically linked widget API. Dynamic code is never loaded from JSON.
use serde::{Deserialize, Serialize};
use veyra_platform::{Metrics, Stats};
pub struct Sample<'a> {
    pub stats: &'a Stats,
    pub device: &'a Metrics,
    pub shell: Option<(usize, u32)>,
}
pub trait Widget {
    fn read(&self, s: &Sample) -> Option<Reading>;
}
#[derive(Debug, PartialEq)]
pub struct Reading {
    pub icon: &'static str,
    pub text: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Module {
    Cpu,
    Memory,
    Disk,
    Network,
    Date,
    Clock,
    Battery,
    Profile,
    Focus,
    Text(String),
}
impl Widget for Module {
    fn read(&self, s: &Sample) -> Option<Reading> {
        let (icon, text) = match self {
            Self::Cpu => (
                "\u{EEA1}",
                s.device
                    .cpu
                    .last()
                    .map_or_else(|| "—".into(), |v| format!("{v}%")),
            ),
            Self::Memory => ("\u{E950}", format!("{}%", s.stats.memory?)),
            Self::Disk => ("\u{EDA2}", format!("{:.0} GB", s.device.disk?.0)),
            Self::Network => (
                "\u{E701}",
                s.device.rates.map_or_else(
                    || "—".into(),
                    |(d, u)| format!("↓{:.0} ↑{:.0} KB/s", d / 1000., u / 1000.),
                ),
            ),
            Self::Date => ("\u{E787}", s.stats.date.clone()),
            Self::Clock => ("\u{E823}", s.stats.time.clone()),
            Self::Battery => (s.stats.battery_icon(), format!("{}%", s.stats.battery?)),
            Self::Profile => (
                "\u{E8B7}",
                ["Personal", "Coding", "Work", "Study", "Gaming"]
                    .get(s.shell?.0)?
                    .to_string(),
            ),
            Self::Focus => {
                let t = s.shell?.1;
                if t == 0 {
                    return None;
                }
                ("\u{E916}", format!("{:02}:{:02}", t / 60, t % 60))
            }
            Self::Text(v) => ("\u{E8EC}", v.chars().take(32).collect()),
        };
        Some(Reading { icon, text })
    }
}
#[derive(Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub widgets: Vec<Module>,
    pub light: bool,
    pub bottom: bool,
    pub monitor: usize,
    pub accent: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            widgets: vec![
                Module::Profile,
                Module::Focus,
                Module::Cpu,
                Module::Memory,
                Module::Network,
                Module::Clock,
            ],
            light: false,
            bottom: false,
            monitor: 0,
            accent: "#9785FF".into(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standalone() {
        let stats = Stats::default();
        let device = Metrics::default();
        let mut sample = Sample {
            stats: &stats,
            device: &device,
            shell: None,
        };
        assert!(Module::Profile.read(&sample).is_none());
        assert!(Module::Clock.read(&sample).is_some());
        sample.shell = Some((2, 89));
        assert_eq!(Module::Focus.read(&sample).unwrap().text, "01:29");
        assert_eq!(Module::Profile.read(&sample).unwrap().text, "Work");
    }
}
