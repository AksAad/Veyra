# VEYRA

A lightweight Rust taskbar preview for Windows 11 x64. It runs alongside Explorer. **Double-clicking `veyra.exe` and running `cargo run` both start `--try`.** Windows keeps its taskbar, Start menu and keyboard shortcuts.

![Floating bar at 125 percent](docs/screens/bar.png)

[Download the portable preview](https://github.com/AksAad/Veyra/releases/tag/v0.1.0-preview.1) · [Feature matrix](docs/FEATURES.md) · [Recovery](docs/WINDOWS_INTEGRATION.md) · [Security](docs/SECURITY.md)

## Start here

1. Download the Windows x64 ZIP and its SHA256SUMS.txt from the release. Compare the output of `Get-FileHash .\Veyra-0.1.0-preview.1-windows-x64.zip` with the listed SHA-256. This preview is unsigned. A matching hash checks download integrity only.
2. Extract the ZIP to a normal user folder. Run `veyra.exe` without elevation. No installer, startup registration, account or service is required.
3. Click the four shapes to search Start menu shortcuts. Type a few letters, use arrows and Enter, or click an item. Page Up and Page Down change pages. Right-click a result to pin it. Three built-ins are fixed. Add up to five shortcuts.
4. A small mark under an app indicates a running window. Click to switch. Right-click the bar for all windows, pins, theme, position, monitor and animation preferences.
5. Click the date to start or stop a focus countdown. Click the clock for Windows settings links. The optional RAM reading opens system information. Escape closes a panel.
6. Quit from the date panel, the right-click menu or `veyra.exe --quit`. To uninstall, quit and delete the extracted folder. Local preferences and diagnostics in `%LOCALAPPDATA%\Veyra` can be removed separately.

| Home at 100% | Settings links at 150% |
| --- | --- |
| ![Dark home](docs/screens/dark.png) | ![Light settings](docs/screens/light.png) |

Captured from actual Windows rendering surfaces with safe-mode data and explicit render scales. These images exclude the rest of the desktop.

## Scope

This is the first working milestone. It includes native windows, spring hover, saved settings, system/light/dark themes, per-monitor work areas, an app launcher, a focus timer and a read-only observer. Running windows and system readings refresh every three seconds. Shortcut discovery runs once at startup. It indexes local Start menu .lnk files, up to 4,096. Restart to rescan.

No taskbar replacement, shortcut interception, tray mirroring, clipboard collection, media session, signed update client, Modules or full Smooth parity yet. Monitor hotplug, mixed physical DPI, games, screen readers and ARM64 still need testing. See [Windows limitations](docs/WINDOWS_INTEGRATION.md).

## Build and test

Install stable Rust via rustup with the MSVC x64 toolchain, Visual Studio C++ build tools and a Windows SDK. Run at the repository root.

```powershell
cargo run
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked
```

Quit VEYRA first. On an interactive test desktop with Explorer running, the following command opens temporary windows, refreshes the screenshots and tests termination of its own child process.

```powershell
cargo test --release -p veyra-shell --locked -- --ignored --test-threads=1 --nocapture
```

Run `./scripts/package.ps1` to create the portable ZIP and checksums under `dist`. See the [architecture and phased plan](docs/ARCHITECTURE.md), [design system](docs/DESIGN_SYSTEM.md), [measurements](docs/TESTING.md) and [threat model](docs/THREAT_MODEL.md).

## Credits

Original implementation under [MIT](LICENSE). The bundled [Geist](https://github.com/vercel/geist-font) font is distributed under [SIL OFL 1.1](assets/OFL.txt). Behavioral references include [Smooth](https://github.com/fursonek/smooth), [its release history](https://github.com/fursonek/smooth/releases), [YASB](https://github.com/amnweb/yasb) and [its documentation](https://github.com/amnweb/yasb/wiki). The [audit](docs/ARCHITECTURE.md) links the reviewed code and licensing.
