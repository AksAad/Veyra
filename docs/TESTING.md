# Preview 1 test record

Windows 11 x64 build 26300, stable Rust 1.101.0 MSVC. Release profile with static CRT. The final import list contained Windows libraries only. These are development-machine observations on one desktop, not cross-device guarantees.

| Measurement | Initial budget | Observation |
| --- | ---: | ---: |
| Release executable including Geist | < 1 MiB | 577,024 bytes |
| First preview presentation from inside run() | < 500 ms warm | 246, 261, 261 ms |
| Shell private bytes after 26 s | < 20 MiB | 7.00 MiB |
| Observer private bytes | < 3 MiB | 1.58 MiB |
| Shell idle CPU over 20 s, one logical core | < 1% | 0.468% |
| Mean bar redraw at 125% | < 8 ms | 2.65 ms |
| Mean home redraw at 100% | < 16 ms | 4.87 ms |
| Mean settings redraw at 150% | < 16 ms | 9.76 ms |

PowerShell Get-Process samples began 6 seconds after launch. CPU is the change in shell process CPU seconds divided by wall seconds. End working sets were 31.58 MiB and 8.36 MiB including shared pages. The initial pre-optimization build took 632 ms for the first frame. Current timings exclude process creation, first window enumeration and asynchronous shortcut discovery. Drawing timings include presentation calls across 25 redraws with safe-mode data, without a display refresh fence. They are not FPS claims.

## Checks

- Formatting, strict Clippy and eight workspace tests passed. Core covers argument policy, width limits, motion, focus expiry, settings and search. Windows tests exercise live display, clock and memory data.
- Two additional interactive tests passed explicitly in release mode. The renderer test creates real layered windows, renders at three scales and exports only its application surfaces. A shutdown failure from freeing a borrowed font was fixed and the test repeated.
- The lifecycle test runs default start with --quit, safe mode with --restore and --try with forced process termination. Explorer's ABM_GETSTATE flags stayed unchanged. The normal and forced runs saw observer startup and exit. These tests do not simulate or validate recovery from replacement.
- Compared crate names in Cargo.lock to [RustSec database a2b2d22](https://github.com/RustSec/advisory-db/tree/a2b2d223778c83426a56eee2f20ae3eb3127c50e). The matching advisories RUSTSEC-2026-0649, 0650 and 0659 all list the locked serde_json 1.0.157 as patched. This was a database review, not a full independent audit.

## Remaining manual coverage

Open the launcher, check typing and paging, start a trusted shortcut, pin and unpin it, restart, and compare preferences. Check focus expiry and activation permissions. Test Explorer restart, multiple physical monitors, dock/undock, live DPI changes, contrast themes, Narrator, IME, fullscreen games, long sessions and resource pressure. The shell tool window was not exposed to the desktop inspection tool, so end-to-end pointer and keyboard interaction remains unverified.
