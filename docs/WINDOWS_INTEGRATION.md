# Windows integration and recovery

> This document covers the original Classic workspace and optional Modules. VEYRA Native has a [separate implementation and data directory](https://github.com/AksAad/Veyra/blob/main/native/START-HERE.txt).

| Command | Behavior |
|---|---|
| `veyra.exe` or `veyra.exe --try` | Start one preview per Windows session |
| `veyra.exe --quit` | Ask the preview to close |
| `veyra.exe --restore` | Close the preview and leave the original taskbar in charge |
| `veyra.exe --safe-mode` | After quitting, run on the primary display with defaults, without saving, indexing, tracking other windows or starting the observer |

There is no replacement mode. The preview leaves Explorer, work area and appbar flags unchanged. Restore has no Explorer mutations to undo and cannot fix another shell's changes. If VEYRA is unresponsive, end the VEYRA process in Task Manager. Explorer's auto-hide preference is independent. If Windows itself is unresponsive, use Windows' own recovery tools.

The secondary process runs the same binary in internal watch mode. It validates the executable path, holds a process handle, records the [appbar state](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shappbarmessage) at start and exit, and terminates. It requires no polling. Losing both processes leaves Explorer untouched. Future replacement requires a durable pre-change journal, protected independent guard, readiness handshake, Explorer restart handling, startup rollback and separate tests for crashes, process-tree termination, boot, update and uninstall. None of that is enabled.

## Installation

Both packages run directly from the extracted directory. Optional `--install` copies one executable into `%LOCALAPPDATA%\Programs\Veyra` and creates its per-user Start menu link. To remove it, close the program and run `--uninstall` from the matching extracted ZIP. Existing files or a changed shortcut can block setup. No login task or service is installed. Local settings and history survive removal. Keep the original archive and a backup of the settings directory before upgrading. Use the same process separately for Modules.

## Preferences

Use the right-click menu to create settings.json. Quit before editing it in %LOCALAPPDATA%\Veyra. An example follows.

```json
{
  "theme": "system",
  "top": false,
  "primary_only": false,
  "memory": true,
  "motion": true,
  "focus_minutes": 25,
  "accent": "#79C7AD",
  "pins": []
}
```

Use system, dark or light. Omit accent to use theme defaults. Focus accepts 1–180 minutes. The timer ends with the system beep and does not suppress Windows notifications. Pinned paths must match indexed Start shortcuts. Invalid settings fall back to defaults without overwriting the original. Rename the invalid file and restart to reset. If pinned shortcuts disappear, check the index after restarting. A second launch does nothing while another instance is running.

## Optional forecast

Choose **Customize → Weather → Choose a city**. Type a name, press Enter and select a match. Open-Meteo receives the search query and the selected city's coordinates. The pencil beside the forecast opens the city picker and the option to turn off weather. When enabled, forecasts update at startup, every 30 minutes and on manual refresh. The shell retries temporary request failures once.

For manual setup, with VEYRA closed, add `"weather": [51507, -128], "city": "London"` inside the existing JSON object, separated from other entries by a comma. Replace the example with latitude and longitude multiplied by 1000. Reopen VEYRA. This sends the coordinates to [Open-Meteo](https://open-meteo.com/) for current conditions and an hourly and five-day forecast. Click the forecast header to refresh. Set weather to null to disable. City is a local label. Check the provider's [terms](https://open-meteo.com/en/terms) for your usage.

## Keyboard and dock

Press F1 with the bar focused or choose Customize → Help. The optional launcher shortcut applies across workspaces and starts disabled. Alt+Space can take over the system menu shortcut and Ctrl+Alt+V can conflict with other apps. Choose Off to release it. VEYRA uses RegisterHotKey and leaves other shortcuts untouched.

Hovering an icon lifts it and gently magnifies adjacent icons. Pressing a grouped app button cycles through its visible windows. Middle-clicking a pin asks Windows for another launch. Some single-instance apps reuse their existing window.

## API boundaries

- Visible, unowned, non-tool windows are filtered for DWM cloaking. This is a heuristic. Activation may be blocked by Windows foreground restrictions. Grouping uses local executable paths, shell link metadata and known Windows aliases. Unresolved links, host processes and packaged apps may group imperfectly.
- [IVirtualDesktopManager](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager) supports window membership and desktop IDs. It does not expose general desktop enumeration, switching or change events. No undocumented COM interface is used.
- Per-monitor DPI awareness, work rectangles and display change messages drive placement. A borderless foreground window covering a monitor suppresses the preview on the next sample. Exclusive fullscreen and extremely small work areas still need coverage.
- Connectivity is Windows' local connection indication. It does not prove internet reachability. The battery glyph tracks charge level and AC power. A device without a battery shows a power icon. Core Audio controls endpoint volume. Brightness uses the [Windows WMI provider](https://learn.microsoft.com/en-us/windows/win32/wmicoreprov/wmisetbrightness-method-in-class-wmimonitorbrightnessmethods) for a single active panel, or DXVA2 for a supported physical monitor. Unavailable controls open Windows settings. Bluetooth, Wi-Fi, night light, power and mixer tiles open system pages. No system key hooks.
- Custom rendering has keyboard navigation within the focused window. It still lacks a complete UI Automation tree, IME composition and translation. Windows high contrast overrides custom colours.
