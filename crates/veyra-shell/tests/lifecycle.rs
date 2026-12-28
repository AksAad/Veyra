//! Run explicitly on a logged-in Windows desktop with Explorer running.
use std::{process::Command, ptr::null, thread::sleep, time::Duration};
use veyra_platform::{data, taskbar};
use windows_sys::{Win32::UI::WindowsAndMessaging::FindWindowW, core::w};
const EXE: &str = env!("CARGO_BIN_EXE_veyra");
fn until(mut check: impl FnMut() -> bool) {
    for _ in 0..100 {
        if check() {
            return;
        }
        sleep(Duration::from_millis(100));
    }
    panic!("Timed out waiting for preview");
}
fn log() -> String {
    std::fs::read_to_string(data().join("preview.log")).unwrap_or_default()
}
fn window() -> bool {
    unsafe { !FindWindowW(w!("Veyra.Preview.1"), null()).is_null() }
}
#[test]
#[ignore = "Starts and ends three real preview instances"]
fn explorer_unchanged() {
    assert!(!window(), "Quit any existing preview first");
    let flags = taskbar().expect("Explorer must be running");
    for (args, exit) in [
        (vec![], "--quit"),
        (vec!["--safe-mode"], "--restore"),
        (vec!["--try"], "kill"),
    ] {
        let before = log().len();
        let mut child = Command::new(EXE).args(&args).spawn().unwrap();
        let id = child.id();
        until(window);
        if args != ["--safe-mode"] {
            until(|| {
                log()
                    .get(before..)
                    .unwrap_or("")
                    .contains(&format!("observer ready pid={id} "))
            });
        }
        assert!(child.try_wait().unwrap().is_none());
        if exit == "kill" {
            child.kill().unwrap();
        } else {
            assert!(Command::new(EXE).arg(exit).status().unwrap().success());
        }
        until(|| child.try_wait().unwrap().is_some());
        assert_eq!(child.wait().unwrap().success(), exit != "kill");
        if args != ["--safe-mode"] {
            until(|| {
                log()
                    .get(before..)
                    .unwrap_or("")
                    .contains(&format!("observer exit pid={id} "))
            });
        }
        assert!(!window());
        assert_eq!(taskbar(), Some(flags));
    }
}
