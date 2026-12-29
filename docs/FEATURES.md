# Feature and verification matrix

> This document covers the original Classic workspace and optional Modules. VEYRA Native has a [separate implementation and data directory](https://github.com/AksAad/Veyra/blob/main/native/START-HERE.txt).

Benchmark [Smooth 0.6.0](https://github.com/fursonek/smooth/releases/tag/v0.6.0) plus the requested extensions. Each unchecked item is **Not started** unless annotated. **In progress** means partial coverage. **Implemented** means a working code path. **Tested** requires an automated test or recorded exercise. **Verified** requires acceptance on the intended systems. A check means Verified only.

See the [comparison with Smooth](SCOPE.md) for the VEYRA additions.

## Preview notes

Tested recovery here covers unchanged Explorer flags after orderly and forced preview termination. The restore command closes VEYRA. No test has hidden Explorer. The watchdog observes only. Volume and supported brightness have native controls. Other settings open Windows pages. Focus tracks completed countdowns. Stash offers manual saves and optional session history. Images are memory-only. The launcher includes commands while focused. File searches open Windows Search. Launcher shortcuts default to off. App discovery covers Start shortcuts and fixed defaults. Display support has been exercised on one desktop at multiple render scales.

| Foundation | State |
| --- | --- |
| Windows x64 Cargo workspace, native rendering and message loop | Tested |
| Dark and light surfaces, 100%, 125% and 150% render factors | Tested |
| Settings schema, recovery from invalid input and persisted changes | Tested |
| System theme, accent, high contrast and reduced motion | Implemented |
| Desktop DPI changes, mixed displays and games | In progress |
| UI Automation tree and screen reader validation | Not started |
| Portable ZIP, integrity checks and manual removal | Tested |
| Per-user setup in a temporary directory and standalone companion | Tested |
| Signed automatic updates | Not started |

## Additional upstream behavior

- [ ] Reserve work area, intelligent occlusion hide, cursor-origin reveal and fullscreen exemptions
- [ ] Import Explorer pin order, new-window shortcuts, elevated-window fallback
- [ ] Tray keyboard menus, double-click, overflow and recovery after Explorer restart
- [ ] Hover player transport, player activation, quiet audio levels and output changes
- [ ] Screenshot preview, timed stash, drag and annotate in Snipping Tool
- [ ] Colour history, paste at previous focus, bulk file drag
- [ ] Natural language timers and events, ICS feeds, recurrence, time zones and countdowns
- [ ] Steam, Store apps, shortcut arguments, file location, address detection, search aliases and accented search
- [ ] Switcher filtering, number selection, Delete, minimized previews and graphics reset
- [ ] T3 Code, Codex, Claude app and CLI limits, custom local/HTTPS sources, multi-account pacing, reset time and agent deep links
- [ ] Wallpaper palette, selectable motion styles and speeds, independent settings window
- [ ] Display language and overrides for 16 locales, IME composition and screen reader values
- [ ] Shortcut routing for Win, Ctrl+Esc, Win+1–9, Shift variants, Win+A/N/B/V, Win+Ctrl+V and Alt+Tab
- [ ] Wi-Fi rescan, saved networks, WPA3, external displays, cast shortcut and power changes
- [ ] In-pill update notes, retained timers, rollback, provenance and clean removal

## 3. COMPLETE SMOOTH FEATURE PARITY

### A. Floating taskbar

- [ ] Floating island-based taskbar. **Tested**
- [ ] Pinned applications. **Implemented**
- [ ] Running application indicators. **Implemented**
- [ ] Drag-and-drop application ordering. **Implemented**
- [ ] Drag-and-drop island ordering.
- [ ] Smooth icon hover animations. **Tested**
- [ ] Application launch animations.
- [ ] Window attention indicators.
- [ ] Live window previews.
- [ ] Window previews draggable across monitors.
- [ ] Auto-hide.
- [ ] Always-hidden and always-visible modes.
- [ ] Top and bottom positioning. **Implemented**
- [ ] Multi-monitor support. **In progress**
- [ ] Main-monitor-only mode. **Implemented**
- [ ] Per-monitor running application visibility. **Implemented**
- [ ] Configurable icon sizes and spacing.
- [ ] Show desktop functionality. **Implemented**
- [ ] Notification-area and system tray integration.
- [ ] Pinned notification-area icons.
- [ ] Overflow handling. **Implemented**
- [ ] Middle-click application actions. **Implemented**
- [ ] Right-click application context menus. **In progress**
- [ ] Floating panels that do not rearrange taskbar icons. **Tested**

### B. Start menu and application launcher

- [ ] Replace the conventional Windows Start experience with a native launcher. **In progress**
- [ ] Application discovery and indexing. **In progress**
- [ ] Search installed applications. **In progress**
- [ ] Search files. **In progress**
- [ ] Search Windows settings. **Implemented**
- [ ] Web search as an optional integration.
- [ ] Calculator queries. **Tested**
- [ ] Application context menus. **In progress**
- [ ] Run as administrator when explicitly requested.
- [ ] Uninstall shortcuts.
- [ ] Recently used applications. **Implemented**
- [ ] Keyboard navigation. **Implemented**
- [ ] Search indexing updates when applications are installed or removed.

### C. Home panel and contextual pill

- [ ] Media player. **Implemented**
- [ ] Playback controls and seeking. **Implemented**
- [ ] Live audio visualisation.
- [ ] Timers. **In progress**
- [ ] Focus mode. **In progress**
- [ ] Calendar and upcoming events. **Implemented**
- [ ] To-do list. **Implemented**
- [ ] Clipboard stash. **Implemented**
- [ ] Dropped file storage.
- [ ] Notifications.
- [ ] Login-code detection.
- [ ] Microphone and camera activity indicators.
- [ ] Application and agent notifications.
- [ ] Weather as an optional integration. **Tested**
- [ ] AI usage and subscription limits.
- [ ] GitHub activity.

### D. Clipboard manager

- [ ] Clipboard history. **Implemented**
- [ ] Text, image, link and file support. **Implemented**
- [ ] Search clipboard history. **Tested**
- [ ] Pin clipboard entries. **Implemented**
- [ ] Filter by content type. **Tested**
- [ ] Copy without immediately pasting. **Implemented**
- [ ] Drag clipboard items into other applications.
- [ ] Configurable retention. **Implemented**
- [ ] Persistent local storage. **Implemented**
- [ ] Sensitive clipboard exclusion. **In progress**
- [ ] Password-manager privacy detection where supported. **In progress**

### E. Quick settings

- [ ] Wi-Fi. **In progress**
- [ ] Bluetooth. **In progress**
- [ ] Audio output selection. **In progress**
- [ ] Master volume. **Implemented**
- [ ] Per-application volume. **In progress**
- [ ] Monitor brightness. **In progress**
- [ ] HDR brightness where supported.
- [ ] Power mode. **In progress**
- [ ] Night light settings. **In progress**
- [ ] Colour picker.
- [ ] Notification-area controls.
- [ ] Background application icons.
- [ ] Battery information. **In progress**
- [ ] Network information. **In progress**

### F. Window switcher

- [ ] Live application previews.
- [ ] Window titles and application icons. **Implemented**
- [ ] Keyboard navigation. **Implemented**
- [ ] Mouse navigation. **Implemented**
- [ ] Multi-monitor awareness. **Implemented**
- [ ] Window selection. **Implemented**
- [ ] Dragging windows from previews.
- [ ] Configurable keyboard shortcuts.
- [ ] Ability to restore the original Windows Alt+Tab behaviour.

### G. Notifications and media integration

- [ ] Native Windows notification integration.
- [ ] Notification grouping.
- [ ] Notification history where supported.
- [ ] Notification prioritisation.
- [ ] Notification filtering.
- [ ] Notification dismissal.
- [ ] Application-specific notification preferences.
- [ ] Media session integration. **Implemented**
- [ ] Play, pause, skip and seeking. **Implemented**
- [ ] Microphone and camera activity indicators.
- [ ] Login-code detection and copying.
- [ ] Optional AI agent notifications.

### H. System monitoring islands

- [ ] CPU usage. **Tested**
- [ ] Memory usage. **Tested**
- [ ] Disk usage and activity. **In progress**
- [ ] Network throughput. **Tested**
- [ ] Battery. **In progress**
- [ ] Screen time. **In progress** Active session time only.
- [ ] Weather. **Tested**
- [ ] GitHub activity.
- [ ] AI usage limits.
- [ ] Wallpaper and accent colour information.

## 4. NEW VEYRA FEATURES

### A. Workspace profiles

- [ ] Coding. **Implemented**
- [ ] Gaming. **Implemented**
- [ ] Studying. **Implemented**
- [ ] Work. **Implemented**
- [ ] Personal. **Implemented**
- [ ] Custom.
- [ ] Taskbar layout. **Implemented**
- [ ] Pinned applications. **Implemented**
- [ ] Widget configuration. **In progress**
- [ ] Application shortcuts.
- [ ] Theme and accent colour. **Implemented**
- [ ] Window arrangement.
- [ ] Preferred monitor configuration. **In progress**
- [ ] Notification preferences.
- [ ] Focus settings. **Implemented**
- [ ] Automation rules.
- [ ] Profiles must be manually toggleable. **Implemented**
- [ ] Switching profiles should be instant wherever possible. **In progress**
- [ ] Users must be able to edit, duplicate, delete and reorder profiles.
- [ ] Profiles should persist across restarts. **Implemented**
- [ ] Support optional automatic profile activation.
- [ ] Profile activation must never unexpectedly terminate applications. **Implemented**
- [ ] Provide a profile switcher directly from the taskbar. **Implemented**

### B. Virtual desktop awareness

- [ ] Detect the currently active virtual desktop. **In progress**
- [ ] Identify which windows belong to each desktop. **In progress**
- [ ] Display only relevant applications when configured. **Implemented**
- [ ] Support desktop-specific pinned applications and layouts.
- [ ] Maintain independent workspace configurations.
- [ ] Detect desktop switching. **In progress**
- [ ] Update taskbar indicators immediately.
- [ ] Provide clear visual distinction between current and inactive desktops.

### C. Advanced window snapping

- [ ] Custom snapping layouts.
- [ ] Split-screen layouts. **Implemented**
- [ ] Three-column and four-column layouts.
- [ ] Custom grid layouts.
- [ ] Drag-to-snap zones.
- [ ] Snap previews.
- [ ] Keyboard-based window positioning.
- [ ] Multi-monitor snapping. **In progress**
- [ ] Save and restore layouts.
- [ ] Workspace-specific layouts.
- [ ] Application-specific preferred positions.
- [ ] Window arrangement presets.

### D. Global command palette

- [ ] Installed applications. **In progress**
- [ ] Files and folders. **In progress**
- [ ] Windows settings. **Implemented**
- [ ] System actions. **In progress**
- [ ] Workspace profiles. **Implemented**
- [ ] Window management actions. **In progress**
- [ ] Quick settings. **Implemented**
- [ ] Clipboard history. **In progress**
- [ ] Automation commands.
- [ ] Plugins.
- [ ] Developer integrations.
- [ ] Fuzzy search. **Implemented**
- [ ] Recent commands.
- [ ] Command history.
- [ ] Keyboard-first navigation. **Implemented**
- [ ] User-defined commands.
- [ ] Command categories.
- [ ] Configurable shortcuts. **Implemented**
- [ ] Extensible command registration.

### E. Automation engine

- [ ] Application launched.
- [ ] Application closed.
- [ ] Workspace changed.
- [ ] Virtual desktop changed.
- [ ] Time-based event.
- [ ] Battery level threshold.
- [ ] Network connection changed.
- [ ] Monitor connected or disconnected.
- [ ] CPU usage threshold.
- [ ] User manually activates an automation.
- [ ] Change workspace.
- [ ] Activate focus mode.
- [ ] Change volume.
- [ ] Rearrange windows.
- [ ] Show or hide taskbar islands.
- [ ] Display notifications.
- [ ] Launch applications.
- [ ] Change taskbar layout.
- [ ] Activate a specific profile.
- [ ] Visual automation editor.
- [ ] Enable/disable individual automations.
- [ ] Execution history.
- [ ] Error handling.
- [ ] Permissions and execution controls.
- [ ] Protection against infinite automation loops.
- [ ] User confirmation for destructive or sensitive actions.

### F. Network monitor

- [ ] Current download and upload speeds. **Tested**
- [ ] Network adapter information. **Implemented**
- [ ] Active network connections.
- [ ] Per-process network usage where supported.
- [ ] Bandwidth consumption.
- [ ] Connection history.
- [ ] Network activity indicators. **Implemented**
- [ ] Configurable network usage alerts.

### G. Custom gestures

- [ ] Mouse.
- [ ] Touchpad where Windows exposes suitable events.
- [ ] Taskbar interactions.
- [ ] Application switching.
- [ ] Workspace switching.
- [ ] Window snapping.
- [ ] Quick settings.
- [ ] Command palette activation.

### H. Highest resource-consuming application notice

- [ ] CPU consumption.
- [ ] RAM consumption.
- [ ] GPU usage where available.
- [ ] Disk activity.
- [ ] Network usage.
- [ ] Identify the top consumer by individual resource category.
- [ ] Allow users to select which resource determines the primary alert.
- [ ] Show application name, icon and consumption.
- [ ] Configurable thresholds.
- [ ] Avoid repeatedly notifying users about the same process.
- [ ] Allow dismissing or disabling alerts.
- [ ] Display historical trends locally.

### I. Developer island

- [ ] GitHub notifications.
- [ ] Pull request status.
- [ ] Issue activity.
- [ ] Repository shortcuts.
- [ ] Git branch information.
- [ ] Git working tree status.
- [ ] Build notifications.
- [ ] Test results.
- [ ] Terminal session indicators.
- [ ] Docker status.
- [ ] Podman container status.
- [ ] Local development server status.
- [ ] Coding agent status.

### J. Device dashboard

- [ ] CPU model and utilisation. **In progress**
- [ ] Per-core CPU utilisation where supported.
- [ ] RAM usage. **Tested**
- [ ] GPU utilisation.
- [ ] GPU temperature where supported.
- [ ] CPU temperature where supported.
- [ ] Storage capacity. **Tested**
- [ ] Disk activity.
- [ ] Battery health where exposed.
- [ ] Battery charging state. **In progress** AC power status and charge level.
- [ ] Network throughput. **Tested**
- [ ] Display information.
- [ ] Refresh rate.
- [ ] Resolution.
- [ ] Connected peripherals.
- [ ] Running processes.

### K. Focus automation

- [ ] Configurable focus sessions. **Implemented**
- [ ] Pomodoro timer. **In progress**
- [ ] Application-specific focus rules.
- [ ] Notification suppression.
- [ ] Automatic workspace switching.
- [ ] Focus schedules.
- [ ] Break reminders.
- [ ] Focus session statistics. **Implemented**
- [ ] Optional integration with Windows Do Not Disturb settings.
- [ ] Launching VS Code activates Coding mode.
- [ ] Launching a game activates Gaming mode.
- [ ] Starting a meeting activates Meeting mode.
- [ ] Starting a focus session activates the Study workspace.

## 5. OPTIONAL YASB-STYLE COMPANION SUBTOOL

- [ ] Secondary monitor status bars. **Implemented**
- [ ] CPU/RAM/GPU widgets. **In progress**
- [ ] Network monitoring. **Implemented**
- [ ] Weather.
- [ ] Media controls.
- [ ] Calendar. **In progress**
- [ ] Clock. **Implemented**
- [ ] GitHub activity.
- [ ] Developer status.
- [ ] Battery information. **Implemented**
- [ ] Custom text and indicators. **Implemented**
- [ ] Custom user-defined widgets. **In progress**
- [ ] Independently installable and removable. **Implemented**
- [ ] Entirely Rust-native. **Tested**
- [ ] No Python runtime dependency. **Tested**
- [ ] No Electron or browser-based UI. **Tested**
- [ ] Communicates with VEYRA through a documented, secure IPC interface. **Tested**
- [ ] Has its own configuration system. **Implemented**
- [ ] Supports user-created themes and layouts. **Implemented**
- [ ] Allows widgets to be enabled, disabled and reordered. **Implemented**
- [ ] Can operate independently in a limited mode if the primary application is closed. **Tested**
- [ ] Does not duplicate core taskbar functionality unnecessarily. **Implemented**

## 6. SECURITY AND PRIVACY ARCHITECTURE

- [ ] Local-first architecture. **Implemented**
- [ ] No telemetry by default. **Implemented**
- [ ] No mandatory accounts. **Implemented**
- [ ] No unnecessary network access. **Implemented**
- [ ] Encrypted sensitive local storage. **Tested**
- [ ] Windows DPAPI integration. **Tested**
- [ ] Secure IPC. **In progress**
- [ ] Strict process permissions. **In progress**
- [ ] Least-privilege execution. **In progress**
- [ ] Signed application updates.
- [ ] Update integrity verification.
- [ ] Rollback on failed updates.
- [ ] Dependency vulnerability auditing. **In progress**
- [ ] Explicit integration permissions. **In progress**
- [ ] Secure clipboard handling. **In progress**
- [ ] No DLL injection. **Implemented**
- [ ] No modification of Windows system files. **Implemented**
- [ ] No unnecessary administrator privileges. **Implemented**
- [ ] Application permissions.
- [ ] Enabled integrations.
- [ ] Network activity.
- [ ] Background processes.
- [ ] Update verification status.
- [ ] Security events.
- [ ] Clipboard privacy settings. **In progress**

## 7. WINDOWS TASKBAR RECOVERY AND SYSTEM SAFETY

- [ ] Capture the original Windows taskbar state before attempting replacement.
- [ ] Provide a separate lightweight watchdog process. **In progress**
- [ ] Restore the original Windows taskbar if VEYRA crashes or exits unexpectedly.
- [ ] Restore it if VEYRA is terminated through Task Manager.
- [ ] Provide a manual recovery command. **Tested**
- [ ] Provide a safe mode. **Tested**
- [ ] Provide a preview mode that runs alongside the original Windows taskbar. **Tested**
- [ ] Provide an uninstall mechanism that restores Windows to its previous state. **In progress**
- [ ] Ensure update failures do not leave the system without a usable taskbar.
- [ ] Test recovery under abnormal termination conditions. **Tested**
