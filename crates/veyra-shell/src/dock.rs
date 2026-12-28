//! Stable tray of launch targets. A task can own multiple windows on a display.
use super::*;
use std::path::Path;
pub(super) fn identity(path: &Path) -> String {
    let filename = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    match filename.as_str() {
        "calc.exe" | "calculatorapp.exe" | "calculator.exe" => "windows:calculator".into(),
        "windowsterminal.exe" | "wt.exe" => "windows:terminal".into(),
        "notepad.exe" | "mspaint.exe" | "explorer.exe" => filename,
        _ => path.to_string_lossy().to_lowercase(),
    }
}
#[derive(Debug, PartialEq)]
pub(super) struct Slot {
    pub action: Action,
    pub windows: Vec<usize>,
    pub active: bool,
}
fn organize<'a>(
    pins: impl Iterator<Item = &'a str>,
    windows: impl Iterator<Item = (usize, &'a str, bool)>,
) -> Vec<Slot> {
    let mut slots = Vec::new();
    let mut map = std::collections::HashMap::new();
    for (i, key) in pins.enumerate() {
        map.entry(key).or_insert(slots.len());
        slots.push(Slot {
            action: Action::Pin(i),
            windows: Vec::new(),
            active: false,
        });
    }
    for (i, key, active) in windows {
        let index = *map.entry(key).or_insert_with(|| {
            let next = slots.len();
            slots.push(Slot {
                action: Action::Group(i),
                windows: Vec::new(),
                active: false,
            });
            next
        });
        slots[index].windows.push(i);
        slots[index].active |= active;
    }
    slots
}
impl State {
    pub(super) fn dock(&self, screen: os::Screen) -> Vec<Slot> {
        organize(
            self.pins.iter().map(|app| app.id.as_str()),
            self.running
                .iter()
                .enumerate()
                .filter(|(_, (win, _))| self.prefs.primary_only || win.monitor == screen.id)
                .map(|(i, (win, _))| {
                    (
                        i,
                        self.running_ids[i].as_str(),
                        win.handle as usize == self.active,
                    )
                }),
        )
    }
    pub(super) fn dock_window(&self, screen: os::Screen, action: Action) -> Option<usize> {
        let group = self.dock(screen).into_iter().find(|g| g.action == action)?;
        let index = group
            .windows
            .iter()
            .position(|&i| self.running[i].0.handle as usize == self.active)
            .map_or(0, |i| (i + 1) % group.windows.len());
        group.windows.get(index).copied()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_windows_with_pins() {
        let keys = ["paint", "notes"];
        let list = organize(
            keys.into_iter(),
            [
                (0, "notes", false),
                (1, "code", false),
                (2, "notes", true),
                (3, "code", false),
            ]
            .into_iter(),
        );
        assert_eq!(list.len(), 3);
        assert!(list[0].windows.is_empty());
        assert!(list[1].active);
        assert_eq!(list[1].windows, [0, 2]);
        assert_eq!(list[2].windows, [1, 3]);
        assert_eq!(list[2].action, Action::Group(1));
    }
    #[test]
    fn aliases() {
        assert_eq!(
            identity(Path::new("wt.exe")),
            identity(Path::new(r"C:\Apps\WindowsTerminal.EXE"))
        );
        assert_ne!(
            identity(Path::new(r"C:\A\client.exe")),
            identity(Path::new(r"C:\B\client.exe"))
        );
    }
}
