# Native preview checks

## Baseline

The six-crate baseline came from Smooth revision [bbcdaf1](https://github.com/fursonek/smooth/tree/bbcdaf1a2dc7febc5678e9939f3511c590cc67dc). All 135 files under crates were compared before modification. After separating application identity, storage and startup behavior, 491 automated tests passed. Eleven views rendered successfully. The live preview remained responsive and quit cleanly. See [port commit](https://github.com/AksAad/Veyra/commit/31a2ef7).

## Desktop layout

Tested on a single Windows 11 x64 machine using stable MSVC Rust. Use `cargo test --locked --workspace --profile fast -- --test-threads=1` from the native workspace. 494 tests passed. The suite covers core logic, graphics, settings, layout, native platform helpers, window selection, clipboard filtering, Start, Home, Quick Settings, UI Automation and keyboard handling. Added cases cover top and bottom edges at eight logical widths, occupied and pinned targets, overflow capacity and dock lift geometry.

The live check in `verify.ps1` uses a fresh data directory with first-run prompts suppressed. It starts the shell without arguments, selects only its own window, inspects the native buttons, sends a hover and leave to Explorer's app icon, opens Start, Search, Home and Quick Settings through UI Automation, checks the panel coordinates and button stability, exercises Escape, and opens Customize. It checks the actual Explorer host by process ID, including when YASB also has a hidden tray window. It requests a clean exit and verifies that Explorer's visibility is unchanged. Run `./verify.ps1 -Profile release` in a new PowerShell 7 process from the native directory on an English desktop with Explorer pinned and other shell copies closed.

The PNGs in the repository are native renderer fixtures. They allow repeatable comparisons without publishing desktop content. They do not test live providers.

## Limits

Four tests marked ignored upstream require T3 Code under WSL, playback history or interactive Windows desktop actions. The live check avoids taking system shortcuts, modifying Wi-Fi or Bluetooth, writing hardware settings, reading personal clipboard content, changing power state, installing or replacing Explorer, and connecting accounts. No claim of exhaustive parity follows from the suite. Replacement and crash recovery, live tray hosting, hardware, provider logins, updates and rollback, multiple physical displays, assistive technologies, motion timing and long-session behavior still need validation.
