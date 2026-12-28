# VEYRA

A small, native Windows 11 taskbar written in Rust. **Preview 2 starts in `--try` mode** and keeps Explorer available. No administrator privileges or web runtime required.

[Download VEYRA for Windows x64](https://github.com/AksAad/Veyra/releases/download/v0.1.0-preview.2/Veyra-0.1.0-preview.2-windows-x64.zip) · [Optional Modules](https://github.com/AksAad/Veyra/releases/download/v0.1.0-preview.2/Veyra-Modules-0.1.0-preview.2-windows-x64.zip) · [SHA-256](https://github.com/AksAad/Veyra/releases/download/v0.1.0-preview.2/SHA256SUMS.txt) · [All releases](https://github.com/AksAad/Veyra/releases)

![Floating bar at 125%](docs/screens/bar.png)

## Get started

Extract the ZIP and launch `veyra.exe`. The buttons use Windows icons and JetBrains Mono. Press Escape to dismiss a panel. Right-click the clock for options or run `veyra.exe --quit` to exit. For a per-user Start menu shortcut run `veyra.exe --install`. Keep the extracted version for `veyra.exe --uninstall`. Packages are unsigned.

| Click | What opens |
| --- | --- |
| Four dots | Apps, pinned shortcuts, recent launches and typed commands |
| Clock or center pill | Media, timers, saved text, tasks and weekly calendar |
| Network or speaker | Volume, brightness where available and Windows settings |
| CPU, memory or disk | Processor history, storage and live network rates |
| Workspace | Personal, Coding, Work, Study or Gaming |
| Cloud | Optional [Open-Meteo](https://open-meteo.com/) forecast |
| Gear | Theme, edge, islands, monitor choice, motion and exit |

Type `open notepad`, `timer 15`, `workspace study`, `files report`, `show cpu`, `volume 40` or `2+3*4` in the launcher. Press Enter to act. Calculations copy the result. `windows` opens a switcher with left and right snap actions. The clipboard icon in Home explicitly saves eligible text. Enter an event as `13:00 Lunch`. See [first steps](docs/START-HERE.txt), [settings and recovery](docs/WINDOWS_INTEGRATION.md) and [Modules](docs/MODULES.md).

| Home | Quick settings |
| --- | --- |
| ![Dark Home](docs/screens/dark.png) | ![Light Quick Settings](docs/screens/light.png) |

![Launcher](docs/screens/apps.png)

These are safe-mode captures of the Windows rendering surfaces. [More captures](docs/screens) include light Home, dark controls, profiles and system readings. Empty panels reflect the absence of saved items or a connected media session.

## Scope

The preview supports one active flyout per monitor. Translucency comes from layered windows. Full backdrop blur, tray replication, live Alt+Tab previews, notification history, automation, developer services, signed updates and full accessibility support remain open. Some controls open Windows pages. The observer records taskbar state and does not hide it. See the [feature matrix](docs/FEATURES.md), [security notes](docs/SECURITY.md) and [threat model](docs/THREAT_MODEL.md).

## Build

Use stable Rust x64 MSVC with Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo run
cargo run -p veyra-modules
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./scripts/package.ps1
```

Run each program separately. The packaging script checks formatting, lint and tests and creates two ZIPs and a checksum file in `dist`. To run the additional interactive tests, quit both programs first. This refreshes captures, starts temporary preview instances and forcibly ends one test instance.

```powershell
cargo test --release --workspace --locked -- --include-ignored --test-threads=1 --nocapture
```

[Testing](docs/TESTING.md) · [Architecture and reference audit](docs/ARCHITECTURE.md) · [Design system](docs/DESIGN_SYSTEM.md)

Original implementation under [MIT](LICENSE). [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) uses the [SIL Open Font License](assets/JetBrainsMono-OFL.txt). Windows bindings use [windows-rs](https://github.com/microsoft/windows-rs). Behavioral references include [Smooth](https://github.com/fursonek/smooth), [Smooth releases](https://github.com/fursonek/smooth/releases), [YASB](https://github.com/amnweb/yasb) and [YASB documentation](https://github.com/amnweb/yasb/wiki).
