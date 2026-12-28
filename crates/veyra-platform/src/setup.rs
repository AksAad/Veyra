//! User-scoped setup for the two portable packages. No elevation, autostart,
//! taskbar changes or registry writes. Run removal from the original package.
use super::{alert, data, wide};
use std::{fs, io, path::Path};
use windows::{
    Win32::{
        System::Com::*,
        UI::Shell::{IShellLinkW, ShellLink},
    },
    core::{Interface, PCWSTR},
};

fn shortcut(target: &Path, dest: &Path) -> io::Result<()> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        link.SetPath(PCWSTR(wide(target).as_ptr()))?;
        let file: IPersistFile = link.cast()?;
        file.Save(PCWSTR(wide(dest).as_ptr()), true)?;
    }
    Ok(())
}
fn change(src: &Path, root: &Path, menu: &Path, name: &str, remove: bool) -> io::Result<()> {
    let dest = root.join(format!("{name}.exe"));
    let entry = menu.join(format!("{name}.lnk"));
    let record = root.join(format!("{name}.shortcut"));
    if remove {
        if !dest.try_exists()? {
            return Ok(());
        }
        if fs::canonicalize(src)? == fs::canonicalize(&dest)? || fs::read(src)? != fs::read(&dest)?
        {
            return Err(io::Error::other(
                "Run uninstall from the matching extracted ZIP.",
            ));
        }
        if entry.try_exists()? && fs::read(&entry)? != fs::read(&record)? {
            return Err(io::Error::other(
                "The shortcut changed. No files were removed.",
            ));
        }
        fs::remove_file(dest)?;
        if entry.try_exists()? {
            fs::remove_file(entry)?;
        }
        fs::remove_file(record)?;
        return Ok(());
    }
    if dest.try_exists()? || entry.try_exists()? || record.try_exists()? {
        return Err(io::Error::other(
            "Existing installation or shortcut. Remove the previous version first.",
        ));
    }
    fs::create_dir_all(root)?;
    fs::create_dir_all(menu)?;
    let mut input = fs::File::open(src)?;
    let mut out = fs::File::create_new(&dest)?;
    let stage = || -> io::Result<()> {
        io::copy(&mut input, &mut out)?;
        out.sync_all()?;
        drop(out);
        shortcut(&dest, &entry)?;
        fs::copy(&entry, &record)?;
        Ok(())
    };
    if let Err(e) = stage() {
        for p in [&record, &entry, &dest] {
            let _ = fs::remove_file(p);
        }
        return Err(e);
    }
    Ok(())
}
pub fn handle(name: &str) -> bool {
    let mut args = std::env::args_os().skip(1);
    let Some(arg) = args.next() else { return false };
    if args.next().is_some() || (arg != "--install" && arg != "--uninstall") {
        return false;
    }
    let remove = arg == "--uninstall";
    let apply = || -> io::Result<()> {
        let menu = std::path::PathBuf::from(
            std::env::var_os("APPDATA").ok_or_else(|| io::Error::other("Missing user profile"))?,
        )
        .join(r"Microsoft\Windows\Start Menu\Programs\Veyra");
        let root = data().with_file_name("Programs").join("Veyra");
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }
        let result = change(&std::env::current_exe()?, &root, &menu, name, remove);
        unsafe {
            CoUninitialize();
        }
        result
    };
    if let Err(e) = apply() {
        alert(&format!("{name} setup failed. Close the app first.\n{e}"));
        std::process::exit(1)
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn install_in_temporary_folder() {
        let dir = std::env::temp_dir().join(format!("veyra-setup-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let src = dir.join("preview.exe");
        let bin = dir.join("bin");
        let menu = dir.join("menu");
        fs::write(&src, b"setup test").unwrap();
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        }
        change(&src, &bin, &menu, "Veyra", false).unwrap();
        assert!(menu.join("Veyra.lnk").is_file());
        assert!(change(&src, &bin, &menu, "Veyra", false).is_err());
        fs::write(&src, b"different").unwrap();
        assert!(change(&src, &bin, &menu, "Veyra", true).is_err());
        fs::write(&src, b"setup test").unwrap();
        change(&src, &bin, &menu, "Veyra", true).unwrap();
        unsafe {
            CoUninitialize();
        }
        fs::remove_dir(menu).unwrap();
        fs::remove_dir(bin).unwrap();
        fs::remove_file(src).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
