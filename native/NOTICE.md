# VEYRA Native

This directory is a modified distribution of [Smooth by Smooth contributors](https://github.com/fursonek/smooth/tree/bbcdaf1a2dc7febc5678e9939f3511c590cc67dc). The VEYRA workspace version is 0.6.6. The upstream revision also contains changes planned for 0.7.0. Its [design notes](docs/DESIGN.md) and [changelog](CHANGELOG.md) describe the original software.

Smooth contributors retain copyright in their work. VEYRA Native as a whole is licensed under [GPL-3.0-only](LICENSE). The individual motion, shapes and compose manifests retain their upstream dual licenses. The repository root MIT license covers the separate original VEYRA implementation and Modules. It does not cover this derivative.

## Modifications by VEYRA contributors on 2026-12-31

- Updated the composited dock and hover settings, grouped standard Chrome profiles separately and routed new clipboard pictures to the Windows Screenshots known folder. Updated the desktop checks and screenshot renderer.

## Modifications by VEYRA contributors on 2026-12-29

- Imported the six crates and locked dependencies from the revision above. Isolated executable name, data directory, window classes, mutex, Windows installation, configuration export, CLI, test environment and update repository.
- Made replacement the default in 0.6.2. Added explicit preview via `--try`, per-user removal via Uninstall Veyra.exe, restoration of custom opacity and visibility, watcher launch error handling, and checks for installation and crash recovery.
- Made clipboard history, notification access, usage sources and automatic update checks opt-in. These remain available under Settings.
- Added the continuous desktop layout with left-aligned apps, Search and Task View, the Explorer tray action, battery and language indicators, stacked time and date, and an idle center that clears when contextual content ends. Added a compositor spring for the dock, preview linking, shared panel styling, a Customize tile, first-run text and native checks.
- See the git history for individual changes. The corresponding source and build scripts are provided in the tagged repository alongside the binary release.

## Build from source

Veyra 0.6.6 shows battery saver in the compact taskbar, exposes Windows power efficiency separately for each supported source and adds a summary of the active workspace.

Veyra 0.6.5 anchors app icons to their buttons during magnification and adjusts the spacing and spring response.

Veyra 0.6.4 adds native workspace profiles, taskbar switching and manual window placement. Product notifications use the Veyra name. Original copyright and license notices remain in the source.

Use stable x64 MSVC Rust, the Windows SDK and Visual Studio C++ Build Tools. From this directory run `cargo build --locked --release -p smooth-shell`. Run `target\release\veyra.exe --try`. Use `cargo test --locked --workspace --profile fast` on an interactive Windows desktop for the normal suite. Some hardware-specific tests are ignored by upstream. Do not run the full set of ignored tests on a working desktop.
