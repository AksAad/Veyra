use super::*;
/// Only predeclared actions are eligible. No arbitrary shell or URL execution.
pub(super) fn resolve(query: &str) -> Option<(String, Action)> {
    let text = query.trim().to_lowercase();
    let s = text.as_str();
    if s.is_empty() {
        return None;
    }
    if let Some(v) = s.strip_prefix("volume ") {
        let n = v
            .trim_end_matches('%')
            .parse::<u32>()
            .ok()
            .filter(|&v| v <= 100)?;
        return Some((format!("Set volume to {n}%"), Action::SetVolume(n)));
    }
    if let Some(v) = s
        .strip_prefix("timer ")
        .or_else(|| s.strip_prefix("focus mode "))
        .or_else(|| s.strip_prefix("focus "))
    {
        let n = v
            .trim_end_matches('m')
            .parse::<u32>()
            .ok()
            .filter(|v| (1..=180).contains(v))?;
        return Some((format!("Start {n} minute timer"), Action::Timer(n)));
    }
    if let Some(name) = s
        .strip_prefix("switch workspace ")
        .or_else(|| s.strip_prefix("workspace "))
    {
        let i = profiles::NAMES
            .iter()
            .position(|name2| name2.eq_ignore_ascii_case(name))?;
        return Some((
            format!("Switch to {}", profiles::NAMES[i]),
            Action::Profile(i),
        ));
    }
    if let Some(value) = calc(s) {
        return Some((format!("= {value}    ·    Copy"), Action::Calculation));
    }
    if let Some(q) = s.strip_prefix("files ").filter(|v| !v.is_empty()) {
        return Some((format!("Search Windows for {q}"), Action::Files));
    }
    for (name, panel) in [
        ("show cpu", Panel::System),
        ("windows", Panel::Windows),
        ("help", Panel::Guide),
        ("quick settings", Panel::Quick),
        ("weather", Panel::Weather),
        ("clipboard", Panel::Clipboard),
        ("stash", Panel::Clipboard),
        ("customize", Panel::Options),
        ("workspaces", Panel::Profiles),
        ("home", Panel::Home),
    ] {
        if name == s {
            return Some((name.into(), Action::Open(panel)));
        }
    }
    let q = s.strip_prefix("settings ").unwrap_or(s);
    if s == "screenshot region" {
        return Some(("Screenshot".into(), Action::Setting(7)));
    }
    QUICK
        .iter()
        .enumerate()
        .find(|(_, (_, name, _))| name.eq_ignore_ascii_case(q))
        .map(|(i, (_, name, _))| (format!("Windows · {name}"), Action::Setting(i)))
}
pub(super) fn file_search(query: &str) -> Option<PathBuf> {
    let value = query.trim().get(6..)?.trim();
    if value.is_empty() {
        return None;
    }
    let encoded: String = value.bytes().map(|ch| format!("%{ch:02X}")).collect();
    Some(PathBuf::from(format!("search-ms:query={encoded}")))
}
pub(super) fn calc(query: &str) -> Option<String> {
    let mut v = query.trim().trim_start_matches('=').trim();
    if v.is_empty() || v.len() > 120 || !v.contains(['+', '-', '*', '/']) {
        return None;
    }
    let mut acc = 0.;
    let mut term = 0.;
    let mut op = '+';
    loop {
        let start = usize::from(v.starts_with(['+', '-']));
        let end = start
            + v.get(start..)?
                .bytes()
                .take_while(|b| b.is_ascii_digit() || *b == b'.')
                .count();
        let n = v.get(..end)?.parse::<f64>().ok()?;
        match op {
            '+' | '-' => {
                acc += term;
                term = if op == '+' { n } else { -n }
            }
            '*' => term *= n,
            '/' if n != 0. => term /= n,
            _ => return None,
        }
        v = v.get(end..)?.trim_start();
        if v.is_empty() {
            break;
        }
        op = v.chars().next()?;
        v = v.get(1..)?.trim_start();
    }
    let total = acc + term;
    total.is_finite().then(|| {
        format!("{total:.10}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allowed_commands() {
        assert_eq!(resolve("volume 40").unwrap().1, Action::SetVolume(40));
        assert!(resolve("volume 150").is_none());
        assert!(resolve("kill explorer").is_none());
        assert_eq!(
            resolve("switch workspace Work").unwrap().1,
            Action::Profile(2)
        );
        assert_eq!(resolve("focus mode 45m").unwrap().1, Action::Timer(45));
        assert_eq!(
            file_search("files &").unwrap(),
            PathBuf::from("search-ms:query=%26")
        );
    }
    #[test]
    fn arithmetic() {
        assert_eq!(calc("2+3 * 4").as_deref(), Some("14"));
        assert_eq!(calc("100 / 2 - 4.5").as_deref(), Some("45.5"));
        assert!(calc("5 / 0").is_none());
        assert!(calc("5+").is_none());
    }
}
