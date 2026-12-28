# Architecture and audit

The original [repository](https://github.com/AksAad/Veyra/tree/f382241) contained only the MIT license. No application, CI, dependencies or legacy migration. Preserve the license and implement independently.

Reviewed [Smooth](https://github.com/fursonek/smooth/tree/f8599a83c7216d11eca02cb884f4af203839281f), [visual examples](https://github.com/fursonek/smooth#what-it-does), [design](https://github.com/fursonek/smooth/blob/main/docs/DESIGN.md), [releases](https://github.com/fursonek/smooth/releases), [changelog](https://github.com/fursonek/smooth/blob/main/CHANGELOG.md), [bar](https://github.com/fursonek/smooth/blob/main/crates/shell/src/views/bar.rs), [guard](https://github.com/fursonek/smooth/blob/main/crates/shell/src/guard.rs) and [taskbar integration](https://github.com/fursonek/smooth/blob/main/crates/platform/src/taskbar.rs). Smooth saves state before hiding Explorer, waits via a detached process, retries after Explorer outages and has startup recovery. Its [GPL-3.0 license](https://github.com/fursonek/smooth/blob/main/LICENSE) and separate component terms are upstream's. No upstream code or artwork is used here.

For Modules compare [YASB](https://github.com/amnweb/yasb), [stable releases](https://github.com/amnweb/yasb/releases/tag/v2.1.0), [wiki](https://github.com/amnweb/yasb/wiki), [addons](https://github.com/amnweb/yasb-addons) and [v3 migration](https://github.com/amnweb/yasb/discussions/1273). Version the layout contract from day one. Keep widget configuration independent of the host and allow offline operation.

## Dependency direction

```text
veyra (CLI, loop, taskbar, panels)
  -> veyra-core (policy, preferences, layout, search, motion)
  -> veyra-platform (monitors, telemetry, Explorer observation, windows)
  -> veyra-renderer (surface, fonts, vectors, icons)
platform and renderer -> windows-sys
future Modules -> widget SDK + authenticated IPC client -> shell broker
```

Use Rust 2024, x64 MSVC and the [windows-rs](https://github.com/microsoft/windows-rs) raw bindings. Keep OS handles local to the owning thread. A Win32 message pump and bounded timers avoid an async runtime for this workload. Use small per-monitor layered windows with premultiplied BGRA, system GDI+ antialiasing and DWM composition. This supports fractional scaling, transparent gaps and a [private Geist font](https://github.com/vercel/geist-font/tree/d07fbc10040381664adb11ca590ba9402ee1914c) without global installation. It trades GPU animation and automatic accessibility semantics for small, inspectable surfaces. Revisit DirectComposition and DirectWrite before continuous media or large previews. Custom controls need explicit UI Automation providers.

Prefer Serde for bounded settings. Add SQLite and current-user DPAPI when sensitive history is introduced, named pipes with user and session ACLs for companion IPC, tracing when diagnostics span services. Avoid an idle database, network stack or plugin loader in preview.

## Delivery gates

1. Native preview, state, theme, monitors, read-only guard and abnormal termination tests.
2. Close [Smooth gaps](FEATURES.md) including accessibility, privacy and Explorer recovery in isolated VMs. No replacement until recovery is verified.
3. Profiles, supported desktop awareness, snapping, palette, local rules, resource and developer tools.
4. Separate Modules package, protocol, SDK and standalone tests.
5. Audit permissions and dependencies, test mixed DPI, accessibility, fullscreen, failure injection and idle budgets.
6. Signed distribution, opt-in verified upgrade, rollback and uninstall drills. Publish portable milestone builds earlier as prereleases.

See [design system](DESIGN_SYSTEM.md) and [implementation matrix](FEATURES.md).
