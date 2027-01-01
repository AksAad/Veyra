# Native 0.6.6 checks

## Device power and workspace settings

The native suite passed 507 tests. Four opt-in checks were excluded. Simulated cases cover normal, critical, charging and saver states, fallback when a plan lacks power modes, independent AC and battery selections and switching workspaces while saver is enabled.

On the test laptop, the native preview selected Power efficiency for the inactive plugged-in source. Windows reported the efficiency GUID and the unchanged active battery preference. The original plugged-in preference was restored and verified. Saver visuals use sample data. The test did not toggle the system saver or disconnect hardware.

On Windows laptops that support separate preferences, run `./verify.ps1 -Profile release -SeparatePower` to check the six options and the selected values without writing any power settings.

## 0.6.5 checks

## Dock motion

The dock tests cover a four-icon sweep and reversal at 60, 120, 144 and 240 simulated samples per second. They check all three motion speeds, reduced motion, top and bottom pivots, and spacing across both layouts at every supported integer icon size and 5% hover step.

At 125% display scaling with the default 150% hover size, the visible Explorer folder measured 30 px at rest, 44 px under the pointer, 38 px one slot away and 30 px two slots away. It returned to 44 px when the pointer reversed and 30 px on exit. Its horizontal centre stayed at pixel 26 in the sampled button. The same off-centre probe on 0.6.4 moved the folder by 5 px. The probe measures sampled positions on one desktop. Frame timing may vary.

On an English Windows desktop with animations enabled, the standard yellow Explorer icon followed by two app buttons and an unobstructed taskbar, run `./verify.ps1 -Profile release -MeasureDock`. The optional check sends pointer movement to the isolated preview and measures the folder inside its button before, during and after hover. It does not move the global cursor or save screenshots.

## 0.6.4 checks

## Workspaces

The Windows 11 native suite passed 503 tests with four opt-in checks excluded. The workspace cases cover reading older settings, switching and saving, private pins and appearance, shared permissions, rename validation, reordering, deletion, monitor scaling and window identity. A disposable Win32 window is moved and restored to its original bounds. Ambiguous matches and missing owners are skipped. Monitor fallback uses simulated coordinates. Physical monitor disconnection was not tested.

The release preview runs with a temporary configuration and its own process ID. It checks the position of the switcher, switches between Personal and Coding, opens Study through Start search and returns to Personal. Settings checks cover switching, duplicating, moving, creating, renaming and deleting test workspaces. Window restoration is tested separately to avoid moving personal apps.

## 0.6.3

## Dock, profile and image changes

The 0.6.3 native suite passed 498 tests on Windows 11, with four opt-in tests excluded. It covers the hover size range, standard Chrome profile identifiers, shared-process windows, web app exclusions, screenshot reuse and preserving edits. The low-screen calendar test exposed a layout regression. Extra space now applies only to previews and tooltips.

The desktop exposed five distinct Chrome icon files and one live profile. The multi-profile case uses controlled test data. Image tests use generated pixels and temporary files. They do not inspect personal clipboard contents. Earlier 0.6.2 checks below are retained for reference.

## Baseline

The six-crate baseline came from Smooth revision [bbcdaf1](https://github.com/fursonek/smooth/tree/bbcdaf1a2dc7febc5678e9939f3511c590cc67dc). All 135 files under crates were compared before modification. After separating application identity, storage and startup behavior, 491 automated tests passed. Eleven views rendered successfully. The live preview remained responsive and quit cleanly. See [port commit](https://github.com/AksAad/Veyra/commit/31a2ef7).

## Windows 11 x64 on version 0.6.2

The native suite passed 495 tests. Three more opt-in Windows tests passed during an installed session, covering Show Desktop and restore, the Run dialog, and game detection. The remaining upstream test needs T3 Code running in WSL. No WSL distribution was running.

- The shell ran alongside Windhawk and YASB. On this desktop Explorer initially had auto-hide enabled and alpha 255. During replacement its window remained available at alpha 0. Clean quit, forced shell exit and uninstall returned it to the original state. The tests also cover a separate layered window with custom alpha 161.
- The release executable exposed preview controls on hover, showed the pin menu on right-click and returned Notepad through typed search. Start, Search, Home, tray and Quick Settings opened above their controls without shifting them. UI Automation exercised To Do, Stash, timer start/pause/resume/stop, month navigation, mixer, sound, power, Bluetooth and network submenus, Customize and all 14 settings pages.
- A clean per-user install launched in replacement mode. Checked both Start shortcuts, the uninstall registry path, first-run navigation, cancellation and confirmation. Confirmed the install folder, registration and both links disappeared after removal.
- The update handover test ran a known working candidate and then an invalid file in a scratch directory. The second case restored the working executable and recorded the failed version. It does not download or install a remote update.

## Reproduce

Run from the native directory with stable MSVC Rust. Use a separate PowerShell 7 process for each desktop script. Close other copies of the shell before replacement and installation tests. Isolated preview checks select the test window by process ID. Desktop probes require an interactive English desktop, Explorer pinned, another window open and Notepad installed.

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
