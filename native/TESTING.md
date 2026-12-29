# Native 0.6.2 checks

## Baseline

The six-crate baseline came from Smooth revision [bbcdaf1](https://github.com/fursonek/smooth/tree/bbcdaf1a2dc7febc5678e9939f3511c590cc67dc). All 135 files under crates were compared before modification. After separating application identity, storage and startup behavior, 491 automated tests passed. Eleven views rendered successfully. The live preview remained responsive and quit cleanly. See [port commit](https://github.com/AksAad/Veyra/commit/31a2ef7).

## Windows 11 x64

The native suite passed 495 tests. Three more opt-in Windows tests passed during an installed session, covering Show Desktop and restore, the Run dialog, and game detection. The remaining upstream test needs T3 Code running in WSL. No WSL distribution was running.

- The shell ran alongside Windhawk and YASB. On this desktop Explorer initially had auto-hide enabled and alpha 255. During replacement its window remained available at alpha 0. Clean quit, forced shell exit and uninstall returned it to the original state. The tests also cover a separate layered window with custom alpha 161.
- The release executable exposed preview controls on hover, showed the pin menu on right-click and returned Notepad through typed search. Start, Search, Home, tray and Quick Settings opened above their controls without shifting them. UI Automation exercised To Do, Stash, timer start/pause/resume/stop, month navigation, mixer, sound, power, Bluetooth and network submenus, Customize and all 14 settings pages.
- A clean per-user install launched in replacement mode. Checked both Start shortcuts, the uninstall registry path, first-run navigation, cancellation and confirmation. Confirmed the install folder, registration and both links disappeared after removal.
- The update handover test ran a known working candidate and then an invalid file in a scratch directory. The second case restored the working executable and recorded the failed version. It does not download or install a remote update.

## Reproduce

Run from the native directory with stable MSVC Rust. Use a separate PowerShell 7 process for each desktop script. Close other copies of the shell. Desktop probes require an interactive English desktop, Explorer pinned, another window open and Notepad installed.

```powershell
cargo test --locked --workspace --profile fast -- --test-threads=1
cargo build --release --locked -p smooth-shell
./verify.ps1 -Profile release
./verify.ps1 -Profile release -Replace
./verify.ps1 -Profile release -Replace -Crash
./verify-update.ps1
```

The first desktop probe requests --try. The next two actually replace the taskbar. The last of those ends the test shell to exercise recovery. The probes use a scratch data directory. On a clean account only, `./verify-install.ps1 -ExerciseWindows` installs and removes the real package and briefly shows the desktop and the Run dialog.

## Coverage limits

The checks sample interactions on one computer. They do not certify every Smooth feature. No power action, account login, device pairing, network disconnect, write to hardware controls, personal clipboard capture or termination of user apps was required. Other monitors and locales, live media/provider combinations, sign-in startup, end-to-end update downloads, assistive technologies, long-running behavior and exact animation timing need additional validation. The PNGs in the repository use repeatable sample data.
