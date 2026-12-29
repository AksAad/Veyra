# Classic Preview 3 test record

Tested on one Windows 11 x64 laptop using stable Rust MSVC, the release profile and the static CRT. Measurements include normal background activity.

| Measurement | Observation |
| --- | ---: |
| Shell executable | 766,976 bytes |
| Optional Modules executable | 410,624 bytes |
| Shell private memory after 25 seconds | 11.20 MiB |
| Observer private memory | 1.79 MiB |
| Modules private memory | 3.82 MiB |
| Shell idle CPU over 20 seconds | 2.418% of one logical core |
| Modules idle CPU over 20 seconds | 0.390% of one logical core |
| First presentation from inside the shell | 926 ms |
| Mean cached bar redraw at 125% | 5.77 ms |
| Mean cached bar redraw with icon lift at 125% | 7.33 ms |
| Mean dark Quick Settings redraw at 100% | 13.76 ms |
| Mean dark Home redraw at 100% | 18.01 ms |

First frame exceeded the 500 ms goal. A separate 60-second sample recorded 7.002% of one logical core for Classic and 0.364% for Modules. More profiling is needed. Redraw observations average eight repeated presentations per view after initial rendering. Private bytes exclude shared mappings. These short measurements do not establish long-session or peak usage.

## Checks

- Ran formatting, strict Clippy and 26 release tests. The interactive suite passed 25 tests with the public provider checked separately. Live geocoding and forecasts for London passed on retry after intermittent network failures. The service requires internet access.
- Rendered [15 native surfaces](screens) at 100%, 125% or 150% scaling. Windows Composition created the glass host on all 15. The captures contain the foreground layer only. The desktop, driver, power mode and Windows transparency preference affect the final result. Futura was unavailable on this laptop. The captures use Century Gothic.
- Checked stable bar coordinates, pointer hit rectangles and keyboard placement, including duplicate actions and edge clamping. Verified charge-level glyph changes, app aliases, grouped windows, clipboard migration and exclusion of ephemeral items from persisted data.
- Verified unchanged Explorer flags on normal exit, safe mode, restore and forced preview termination. Explorer remained enabled throughout.
- Exercised per-user setup in temporary folders, rejection of mismatched binaries, DPAPI round trips, launcher commands, calculator, memory, network counters and local status sharing. Started Modules before VEYRA, then verified that it stayed alive after shell exit. Both test programs exited cleanly.

## Outstanding validation

Physical mixed-DPI monitors, high contrast, Futura typography, screen readers, IME, real clipboard and playback workflows, hardware writes, gaming, long-running stability and signed upgrade or rollback drills remain open.
