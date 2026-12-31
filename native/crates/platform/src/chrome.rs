//! Chrome sets a relaunch command on each HWND. Read only the standard
//! profile name, never pass a window's command line on to the shell.
use crate::{image, util};
use std::path::{Path, PathBuf};

pub fn id(exe: &str, command: &str, aumid: &str) -> Option<String> {
    if !Path::new(exe).file_name()?.to_str()?.eq_ignore_ascii_case("chrome.exe") || command.contains("--app-id=") || command.contains("--app=") || aumid.contains("_crx_") {
        return None;
    }
    let name = command.split_once("--profile-directory=").map(|(_, arg)| {
        let arg = arg.trim_start_matches('"');
        arg.split(['"', '\r', '\n']).next().unwrap_or_default().split(" --").next().unwrap_or_default().trim()
    });
    if name == Some("Default") {
        return Some("Chrome".into());
    }
    let num = match name {
        Some(p) => p.strip_prefix("Profile ")?,
        None if aumid.starts_with("Chrome.") => aumid.rsplit('.').next()?.strip_prefix("Profile")?,
        None => return None,
    };
    let n = num.parse::<u32>().ok()?;
    (num == n.to_string()).then(|| format!("chrome-profile:{n}"))
}
pub fn directory(key: &str) -> Option<String> {
    if key == "Chrome" {
        return Some("Default".into());
    }
    let n = key.strip_prefix("chrome-profile:")?.parse::<u32>().ok()?;
    Some(format!("Profile {n}"))
}
pub fn icon(key: &str, px: i32) -> Option<image::Pixels> {
    let folder = directory(key)?;
    let path = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(r"Google\Chrome\User Data").join(folder).join("Google Profile.ico");
    image::load(path.to_str()?, px as u32).ok().map(image::trim)
}
pub fn launch(key: &str, admin: bool) -> bool {
    let Some(folder) = directory(key) else { return false };
    let path =
        ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"].into_iter().filter_map(std::env::var_os).map(|p| PathBuf::from(p).join(r"Google\Chrome\Application\chrome.exe")).find(|p| p.is_file());
    path.is_some_and(|p| util::run(&p.to_string_lossy(), &format!("--profile-directory=\"{folder}\""), admin))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_process_different_profiles() {
        let exe = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        assert_eq!(id(exe, "--profile-directory=Default", "Chrome").as_deref(), Some("Chrome"));
        let a = id(exe, r#""chrome.exe" --profile-directory="Profile 1" --new-window"#, "Chrome").unwrap();
        let b = id(exe, r#""--profile-directory=Profile 2""#, "Chrome").unwrap();
        assert_ne!(a, b);
        assert_eq!(directory(&b).as_deref(), Some("Profile 2"));
        assert_eq!(id(exe, "", "Chrome.UserData.Profile1"), Some(a));
        assert!(id(exe, "--profile-directory=Profile 2 --app-id=test", "Chrome").is_none());
        assert!(id(exe, r#"--profile-directory="..\Private""#, "Chrome").is_none());
        assert!(directory("chrome-profile:1 --other").is_none());
        assert!(id("other.exe", "--profile-directory=Default", "Chrome").is_none());
    }
}
