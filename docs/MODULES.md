# VEYRA Classic Modules

> This document covers the original Classic workspace and optional Modules. VEYRA Native has a [separate implementation and data directory](https://github.com/AksAad/Veyra/blob/main/native/START-HERE.txt).

Extract the companion ZIP and start `veyra-modules.exe`. You can use the strip independently. Left-click to edit `%LOCALAPPDATA%\Veyra\modules.json` in Notepad. Save, then middle-click the strip to reload. Right-click to close or run `veyra-modules.exe --quit`. Keep a clock in the list so the strip still has content when no other widget has a reading.

For an optional Start menu entry, run `veyra-modules.exe --install` from the extracted ZIP. Close Modules and run `veyra-modules.exe --uninstall` from the same ZIP to remove that copy. Preferences survive removal.

```json
{
  "widgets": ["profile", "focus", "cpu", "memory", "network", "clock"],
  "light": false,
  "bottom": false,
  "monitor": 0,
  "accent": "#9785FF"
}
```

Use 1 to 16 entries in display order. Other choices include `"disk"`, `"date"`, `"battery"` and `{"text":"Studio"}`. Monitor numbers start at zero in Windows enumeration order. Set `bottom` to place the strip along the lower edge. Choose the other edge or a second display if it overlaps VEYRA. Unknown fields and files larger than 32 KiB are rejected. New Rust widgets can implement `veyra_modules::Widget` and be compiled into the executable. JSON cannot load code.

## Shared status

A normal shell publishes a single 32-bit word in the session-local mapping `Local\Veyra.ModuleStatus.v1`. The security descriptor grants access to the owner. Modules opens a read-only view and checks the version and profile range. The version mask is 0xFFFE0000 with value 0x56020000, bits 16–14 hold the profile index, and the low 14 bits hold remaining seconds. No timer means zero. The display order is Personal, Coding, Work, Study and Gaming. Missing or invalid data hides the dependent readings. This status is for display only. Other programs running as the same user can spoof it. No commands, paths, clipboard data or authentication tokens cross this channel.
