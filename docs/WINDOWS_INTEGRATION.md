# Windows integration and recovery

| Command | Behavior |
|---|---|
| `veyra.exe` or `veyra.exe --try` | Start one preview per Windows session |
| `veyra.exe --quit` | Ask the preview to close |
| `veyra.exe --restore` | Close the preview and leave the original taskbar in charge |
| `veyra.exe --safe-mode` | After quitting, run on the primary display with defaults, without saving, indexing, tracking other windows or starting the observer |

There is no replacement mode. The preview never hides Explorer, reserves work area or writes appbar flags. Restore has no Explorer mutations to undo and cannot fix another shell's changes. If VEYRA is unresponsive, end the VEYRA process in Task Manager. Explorer's auto-hide preference is independent. If Windows itself is unresponsive, use Windows' own recovery tools.

The secondary process runs the same binary in internal watch mode. It validates the executable path, holds a process handle, records the [appbar state](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shappbarmessage) at start and exit, and terminates. It requires no polling. Losing both processes leaves Explorer untouched. Future replacement requires a durable pre-change journal, protected independent guard, readiness handshake, Explorer restart handling, startup rollback and separate tests for crashes, process-tree termination, boot, update and uninstall. None of that is enabled.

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

## API boundaries

- Visible, unowned, non-tool windows are filtered for DWM cloaking. This is a heuristic. Activation may be blocked by Windows foreground restrictions. A running window and its shortcut may appear separately.
- [IVirtualDesktopManager](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-ivirtualdesktopmanager) supports window membership and desktop IDs. It does not expose general desktop enumeration, switching or change events. No undocumented COM interface is used.
- Per-monitor DPI awareness, work rectangles and display change messages drive placement. A borderless foreground window covering a monitor suppresses the preview on the next sample. Exclusive fullscreen and extremely small work areas still need coverage.
- Connectivity is Windows' local connection indication. It does not prove internet reachability. An absent battery yields a settings icon. Settings links delegate hardware changes to Windows. No tray scraping, brightness hacks or system key hooks.
- Custom rendering has keyboard navigation within the focused window. It still lacks a complete UI Automation tree, global keyboard entry, IME composition and translation. Windows high contrast overrides custom colours.
