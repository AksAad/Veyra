# VEYRA Native

A Windows 11 taskbar and desktop shell written in Rust. The compact layout has a left-aligned launcher and apps, live window previews, a contextual center and a right-aligned notification area. It uses Win32, DirectWrite, Direct2D, Windows Composition and DWM. No browser engine or administrator access is required.

**[Download VEYRA Native for Windows x64](https://github.com/AksAad/Veyra/releases/download/v0.6.6/Veyra-0.6.6-windows-x64.zip)** · [Release notes](https://github.com/AksAad/Veyra/releases/tag/v0.6.6) · [SHA-256](https://github.com/AksAad/Veyra/releases/download/v0.6.6/SHA256SUMS.txt)

![Compact taskbar rendered at 125%](native/screens/bar.png)

## Install or run

**Opening `veyra.exe` now replaces the Windows taskbar until you quit.** Explorer keeps running. Use `veyra.exe --try` for a side-by-side preview. This Windows x64 release is unsigned.

1. Extract the ZIP. Run `.\veyra.exe --install` in that folder, or open VEYRA and choose Settings → General → Install. It installs for your Windows account and starts immediately. Start with Windows is optional.
2. To stop and return to Windows, run `veyra.exe --restore`. For an installed copy, use `& "$env:LOCALAPPDATA\Programs\Veyra Native\veyra.exe" --restore` in PowerShell.
3. To remove it, search Start for **Uninstall Veyra**, or run `%LOCALAPPDATA%\Programs\Veyra Native\Uninstall Veyra.exe`. Choose Yes to restore Windows and remove the installed programs and shortcuts. Your settings and notes stay on disk.

See [first steps, privacy and recovery](native/START-HERE.txt).

| Control | How to use it |
| --- | --- |
| Start and Search | Browse apps, type a query or right-click a result for more actions. |
| Task View | Open Windows Task View. Right-click for the VEYRA app list. |
| Workspaces | Click the icon beside Task View to switch. Right-click to manage workspaces. |
| App icon | Hover to magnify it and see its windows. Click to switch, right-click for actions and drag to reorder. |
| Clock | Open Home for media, timers, tasks, calendar and Stash. Enable clipboard history in Privacy. |
| Network, volume or battery | Open Quick Settings. Select Customize for appearance controls. |
| Tray arrow | In preview, request Explorer’s hidden icons or focus the notification area. In replacement mode, open the native tray controls. |
| Home gear | Manage the bar layout, monitors, shortcuts, optional usage sources, weather and privacy. |

An idle center stays clear. Timer, music and notification controls appear when relevant. The dock uses compositor springs and observes the Windows animation setting. Futura is used if available, with a Segoe UI Variable fallback. No font is bundled.

## Power

Open **Quick Settings → Power**. Choose **Power efficiency**, **Balanced** or **Performance**. On supported laptops, set **On battery** and **Plugged in** separately. Veyra reads back the selection from Windows. Some power plans restrict these controls.

The battery symbol indicates when Windows battery saver is active. Use the gear beside the battery percentage for Windows saver settings. Power modes and battery saver apply across all workspaces.

![Power settings with battery saver enabled and separate AC and battery preferences](native/screens/power-saver.png)

## Workspaces

Open **Settings → Workspaces** or type `workspace coding` in Start. Personal keeps your current setup. Coding, Work, Study and Gaming start with your layout and their own accent and focus duration. Change settings while a workspace is active to keep them there. Use **Duplicate** to copy a setup, including any saved window layout, or **New** to start with defaults. Rename with Enter. Use the arrows to reorder the switcher. Switch away before deleting a workspace.

- **Per workspace** — taskbar and Start pins, hidden apps, monitor rules, hover size, appearance, status controls, Quick Settings tiles, Home layout, focus duration and alert preferences.
- **Shared** — Windows power preferences, battery saver, clipboard history, notes, accounts, permissions, keyboard shortcuts and Windows integration.
- **Window layout** — select **Save** to remember the current visible app positions. Select **Restore** to apply them to matching open windows. Switching alone never requests a restore, launches apps or closes them. Missing, minimized and ambiguous windows are skipped. A disconnected display falls back to the primary screen.

Scroll down in Workspaces for a summary of the current profile and links to edit its app pins, taskbar, appearance, focus duration, quick tiles and notifications.

| Switch workspaces | Current workspace settings |
| --- | --- |
| ![Workspace controls in Veyra Settings](native/screens/settings-workspaces.png) | ![What the active profile stores](native/screens/workspace-summary.png) |

## Make the taskbar yours

Open **Settings → Apps and windows**. Turn on **Magnify icons** and set **Hover size** between 110% and 200%. The default is 150%. The separate **App icon size** slider controls the resting size. Icons grow in place as you move across the row. The taskbar reserves a little extra space for the largest combinations of icon size and hover size. When Windows animations are disabled, icons stay still.

Chrome windows with different standard profiles get separate taskbar icons and previews. Pin an open profile from its right-click menu to launch it again. VEYRA uses the icon Chrome creates for that profile when available.

| Apps and windows | Start |
| --- | --- |
| ![Hover size and app controls](native/screens/settings-apps.png) | ![Start menu](native/screens/start.png) |

| Quick Settings | Weather |
| --- | --- |
| ![Quick Settings](native/screens/quick.png) | ![Weather forecast](native/screens/weather.png) |

| Home | Clipboard |
| --- | --- |
| ![Home panel](native/screens/home.png) | ![Clipboard search and preview](native/screens/clips.png) |

These are deterministic examples rendered by the native program with sample data. The running shell reads actual apps, devices and sessions. See the [test record](native/TESTING.md) for checks against the running desktop and remaining hardware tests.

## Integration and data

The [Smooth source baseline](https://github.com/fursonek/smooth/tree/bbcdaf1a2dc7febc5678e9939f3511c590cc67dc) supplies the shell, platform integrations, motion, composition, shapes and core crates. [Commit 31a2ef7](https://github.com/AksAad/Veyra/commit/31a2ef7) records that port before the visual changes. See [upstream architecture](native/docs/DESIGN.md), [changes and licensing](native/NOTICE.md) and [upstream releases](https://github.com/fursonek/smooth/releases).

- Native stores data under `%LOCALAPPDATA%\Veyra Native`. Clipboard history, notification access, AI usage sources and automatic update checks start off. When you enable clipboard history, new screenshots and copied images use the Windows **Screenshots** folder, including any folder redirection or cloud sync. Clearing history leaves these images in place. Copied text and file references remain local to VEYRA. Existing private images are not moved. Local files can contain sensitive information. See [storage details](native/START-HERE.txt).
- Native tray hosting and shortcut routing follow your settings in replacement mode. Avoid running another taskbar replacement at the same time.
- **[Classic](CLASSIC.md)** is the original separate Rust shell with workspace presets, launcher commands and the encrypted journal. [Modules](docs/MODULES.md) works independently. Its optional profile and timer link currently uses Classic. Keep the two shells separate. They use different data formats.

## Build and test

Use current stable x64 MSVC Rust, the Windows SDK and Visual Studio C++ Build Tools. From the repository root in PowerShell run these commands for Native.

```powershell
Set-Location native
cargo run --locked --profile fast -p smooth-shell
cargo test --workspace --locked --profile fast -- --test-threads=1
cargo build --release --locked -p smooth-shell
./verify.ps1 -Profile release
```

Quit the running shell before the live test. Run `./scripts/package.ps1` from the repository root to test and package Native, Classic and Modules separately. Root-level `cargo run` builds Classic.

The Native distribution is [GPL-3.0-only](native/LICENSE). The [root MIT license](LICENSE) applies to Classic and Modules. [Source archive for this release](https://github.com/AksAad/Veyra/archive/refs/tags/v0.6.6.zip).
