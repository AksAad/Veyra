# Preview 2 test record

Windows 11 x64 build 26300, stable Rust MSVC, release profile with static CRT. One development laptop. This sample included other development work.

| Measurement | Observation |
| --- | ---: |
| Shell executable with embedded JetBrains Mono | 952,320 bytes |
| Optional Modules executable | 679,936 bytes |
| Shell private memory after 25 seconds | 10.24 MiB |
| Observer private memory | 1.75 MiB |
| Modules private memory | 4.23 MiB |
| Shell and Modules idle CPU over 20 seconds | 0.312% of one logical core each |
| First presentation from inside the shell | 1,032 ms |
| Mean cached bar redraw at 125% | 5.08 ms |
| Mean dark Quick Settings redraw at 100% | 9.15 ms |
| Mean Home redraw at 100% | 13.06 ms |

First presentation exceeded the 500 ms goal in this run. The redraw values average eight repeated presentations after the initial draw. Private bytes exclude shared mappings. Working sets were approximately 47.1, 9.4 and 21.0 MiB for shell, observer and companion. These are observations, not peak or long-session measurements.

## Checks

- Formatting, strict Clippy and 17 standard tests. All 20 tests passed with the three interactive tests enabled in release mode. Run them on an interactive desktop with VEYRA and Modules closed using the command in the README.
- Rendered ten native surfaces, checked bar stability, pointer hit testing and keyboard anchor calculations, including duplicate panel actions and edge clamping. Render scales were 100%, 125% and 150%. Windows exposed live volume and brightness readings. No hardware settings were changed.
- Checked the Explorer taskbar flags after quit, safe mode, restore and forced preview termination. Explorer stayed enabled. No replacement or recovery from a hidden taskbar was tested.
- Exercised per-user setup in temporary folders, refusal of mismatched binaries, DPAPI round trip, launcher commands, calculator, clock, memory, network counters and local status sharing. Started Modules before the shell and verified it stayed alive after shell exit. Both test processes exited cleanly.
- Compared locked dependency names with [RustSec snapshot a2b2d22](https://github.com/RustSec/advisory-db/tree/a2b2d223778c83426a56eee2f20ae3eb3127c50e). Matching advisory patch thresholds are satisfied by serde_json 1.0.157 and windows 0.62.2. This limited check does not replace an independent audit.

## Outstanding validation

Physical mixed-DPI monitors, docking, games, high contrast, screen readers, IME, deeper end-to-end keyboard and pointer workflows, real playback, online forecasts, hardware writes, long-running stability and signed upgrade or rollback drills remain open.
