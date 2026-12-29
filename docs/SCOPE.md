# What VEYRA Classic adds to Smooth

> This document covers the original Classic workspace and optional Modules. VEYRA Native has a [separate implementation and data directory](https://github.com/AksAad/Veyra/blob/main/native/START-HERE.txt).

Comparison with [Smooth 0.6.0](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f) at revision f8599a8. This is the product scope from sections 4–6 of the original VEYRA brief. The [detailed matrix](FEATURES.md) tracks shared shell behavior separately.

## Shared behavior

Smooth already has [task grouping and stable order](https://github.com/fursonek/smooth/blob/f8599a83c7216d11eca02cb884f4af203839281f/crates/core/src/tasks.rs), [icon retrieval](https://github.com/fursonek/smooth/blob/main/crates/shell/src/icons.rs), [animated app buttons and status islands](https://github.com/fursonek/smooth/blob/main/crates/shell/src/views/bar.rs), [clipboard formats](https://github.com/fursonek/smooth/blob/main/crates/platform/src/clipboard.rs), [Stash](https://github.com/fursonek/smooth/blob/main/crates/core/src/stash.rs), [town search and forecasts](https://github.com/fursonek/smooth/blob/main/crates/shell/src/jobs.rs), [settings](https://github.com/fursonek/smooth/blob/main/crates/shell/src/views/settings.rs) and [launcher and Home features](https://github.com/fursonek/smooth#what-it-does). Review the [change history](https://github.com/fursonek/smooth/releases) before counting a feature as an addition.

VEYRA's implementation is independent. It uses the local Windows shell, system fonts and installed application icons. No code or asset from the [GPL-3.0 Smooth project](https://github.com/fursonek/smooth/blob/main/LICENSE) is included. The user-facing differences in this preview include a compact Futura-first layout, squarer corners, the Customize tile, a quick guide and an optional launcher shortcut.

The [Smooth bar configuration](https://github.com/fursonek/smooth/blob/f8599a83c7216d11eca02cb884f4af203839281f/crates/core/src/config.rs) informed the island order. VEYRA groups disk, memory, CPU, status, Home and apps with a plain Customize gear. Optional controls include network rates, session activity and Show Desktop. Smooth’s GitHub, AI usage, wallpaper and tray widgets remain outside this preview.

## VEYRA additions

| Area | Available in Preview 3 | Remaining work |
| --- | --- | --- |
| Workspace profiles | Five saved presets, pins, layout, timers and theme | Custom profile editing, duplication, reordering, automatic activation and window layouts |
| Virtual desktops | Current-desktop filtering where Windows allows it | Desktop-specific layouts and pins, immediate change detection |
| Advanced snapping | Left and right half of the selected monitor | Custom grids, drag zones, previews and saved arrangements |
| Command palette | Optional global launcher shortcut, arithmetic, file search, workspace, volume, timers and panel commands | Remappable commands, command history, developer and automation actions |
| Local automation | No rule runner shipped | Conditions, schedules, confirmation and rule management |
| Network monitor | Aggregate upload and download rates, interface names | History, alerts and per-app accounting where supported |
| Custom gestures | Fixed pin drag and middle-click launch | User-configurable mouse and touchpad bindings |
| Resource alerts | System-wide readings only | Attribution, top consumers, thresholds and dismissible notices |
| Developer island | No connected services | Repository, build, terminal, container, server and agent status |
| Device dashboard | CPU, RAM, storage, network and battery readings | Sensors, GPU, peripherals and detailed display data |
| Focus automation | Manual countdowns, session count and per-profile duration | Rules, schedules, breaks and notification preferences |
| [Modules](MODULES.md) | Independent Rust strip, optional installation, local status channel and JSON layouts | Richer widgets and a graphical editor |
| Security Center | Privacy controls in Clipboard, optional weather setup, encrypted journal and read-only status sharing | Unified permissions, activity review and verified updates |

## Release gates

Keep `--try` as the default. Full taskbar replacement requires independent recovery and tests on disposable systems. Signing, verified upgrades, rollback, keyboard accessibility, hardware validation and long-session measurements remain separate release work.
