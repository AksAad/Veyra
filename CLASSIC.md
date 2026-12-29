# VEYRA Classic

A small, native Windows 11 taskbar written in Rust. **Preview 3 starts in `--try` mode** and keeps Explorer available. No administrator privileges or web runtime required.

[Download VEYRA for Windows x64](https://github.com/AksAad/Veyra/releases/download/v0.6.1-preview.1/Veyra-Classic-0.1.0-preview.3-windows-x64.zip) · [Optional Modules](https://github.com/AksAad/Veyra/releases/download/v0.6.1-preview.1/Veyra-Modules-0.1.0-preview.3-windows-x64.zip) · [SHA-256](https://github.com/AksAad/Veyra/releases/download/v0.6.1-preview.1/SHA256SUMS.txt) · [All releases](https://github.com/AksAad/Veyra/releases)

![Floating bar at 125%](docs/screens/hover.png)

## Get started

Extract the ZIP and launch `veyra.exe`. The bar uses installed app icons and prefers Futura. If unavailable, it tries Century Gothic, Tw Cen MT and Segoe UI. Hover over a dock icon to see its name. Choose **Customize → Help** or press F1 while VEYRA has focus for a clickable tour. Press Escape to dismiss a panel. Right-click the clock for options or run `veyra.exe --quit` to exit. For a per-user Start menu shortcut run `veyra.exe --install`. Keep the extracted version for `veyra.exe --uninstall`. Packages are unsigned. Before upgrading from Preview 2, close VEYRA and back up `%LOCALAPPDATA%\Veyra` if you plan to roll back. Preview 3 can read the older clipboard journal. Preview 2 cannot read new structured entries.

| Click | What opens |
| --- | --- |
| Four dots | Apps, pinned shortcuts, recent launches and typed commands |
| Clock or center pill | Media, timers, saved text, tasks and weekly calendar |
| Network or speaker | Volume, brightness where available and Windows settings |
| CPU, memory or disk | Processor history, storage and live network rates |
| Workspace | Personal, Coding, Work, Study or Gaming |
| Cloud | Optional [Open-Meteo](https://open-meteo.com/) forecast |
| Gear | Theme, edge, islands, monitor choice, motion and exit |

Type `open notepad`, `timer 15`, `workspace study`, `files report`, `show cpu`, `volume 40` or `2+3*4` in the launcher. Press Enter to act. Calculations copy the result. `windows` opens a switcher with left and right snap actions. Type `customize`, `clipboard`, `weather` or `help` to jump to a panel. Enter an event as `13:00 Lunch`. See [first steps](docs/START-HERE.txt), [settings and recovery](docs/WINDOWS_INTEGRATION.md) and [Modules](docs/MODULES.md).

| Home | Quick settings |
| --- | --- |
| ![Dark Home](docs/screens/dark.png) | ![Light Quick Settings](docs/screens/light.png) |

![Launcher](docs/screens/apps.png)

These safe-mode captures show the foreground layer. Windows adds the live glass backdrop on your desktop. [More captures](docs/screens) include light Home, dark controls, profiles and system readings. Empty panels reflect the absence of saved items or a connected media session.

## Customize

- **Dock** · Right-click a shortcut to pin or unpin. Drag pins to reorder. Click a running group to switch windows. Middle-click a pin for a fresh launch. A wider underline indicates multiple windows, and the accent marks the active group. Disable Motion to turn off icon lift.
- **Islands** · Open the gear to toggle workspace profiles, CPU, memory, storage, live network rates, active time and Show Desktop. Active time counts this session while enabled and pauses after a minute without input. Narrow screens hide optional islands first.
- **Keyboard** · Customize → Help offers Alt+Space and Ctrl+Alt+V for the launcher. The default is Off. These shortcuts can conflict with other apps.
- **Clipboard** · Save manually or choose Enable history until exit. Type to search, select a type filter, click an entry to copy, or pin it to keep it. Automatic history and images stay in memory unless you explicitly pin text, links or file paths. See [privacy](docs/SECURITY.md).
- **Weather** · Choose a city, type its name, press Enter and select the matching region. Search sends the query to Open-Meteo. Once enabled, forecasts send the selected coordinates at startup, every 30 minutes and on refresh. The pencil changes or disables it.

| Customize | Clipboard |
| --- | --- |
| ![Customize](docs/screens/options.png) | ![Clipboard](docs/screens/clipboard.png) |

## Scope

The preview supports one active flyout per monitor. Windows Composition provides the backdrop with a translucent fallback. Windows can limit transparency. Tray replication, live Alt+Tab previews, notification history, automation, developer services, signed updates and full accessibility support remain open. Some controls open Windows pages. The observer records taskbar state and does not hide it. See [what VEYRA adds to Smooth](docs/SCOPE.md), the [feature matrix](docs/FEATURES.md), [security notes](docs/SECURITY.md) and [threat model](docs/THREAT_MODEL.md).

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

Run each program separately. The packaging script checks formatting, lint and tests and creates the three ZIPs and a checksum file in `dist`. To run the additional interactive tests, quit both programs first. This requests public London weather data from Open-Meteo, refreshes captures, starts temporary preview instances and forcibly ends one test instance.

```powershell
cargo test --release --workspace --locked -- --include-ignored --test-threads=1 --nocapture
```

[Testing](docs/TESTING.md) · [Architecture and reference audit](docs/ARCHITECTURE.md) · [Design system](docs/DESIGN_SYSTEM.md)

Original implementation under [MIT](LICENSE). The app uses locally installed fonts and Windows Fluent Icons. Futura is not bundled. Windows bindings use [windows-rs](https://github.com/microsoft/windows-rs). Behavioral references include [Smooth](https://github.com/fursonek/smooth), [Smooth releases](https://github.com/fursonek/smooth/releases), [YASB](https://github.com/amnweb/yasb) and [YASB documentation](https://github.com/amnweb/yasb/wiki).
