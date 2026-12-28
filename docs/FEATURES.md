# Feature and verification matrix

Benchmark [Smooth 0.6.0](https://github.com/fursonek/smooth/releases/tag/v0.6.0) plus the requested extensions. Each unchecked item is **Not started** unless annotated. **In progress** means partial coverage. **Implemented** means a working code path. **Tested** requires an automated test or recorded exercise. **Verified** requires acceptance on the intended systems. A check means Verified only.

## Additional upstream behavior

- [ ] Reserve work area, intelligent occlusion hide, cursor-origin reveal and fullscreen exemptions
- [ ] Import Explorer pin order, app grouping, new-window shortcuts, elevated-window fallback
- [ ] Tray keyboard menus, double-click, overflow and recovery after Explorer restart
- [ ] Hover player transport, player activation, quiet audio levels and output changes
- [ ] Screenshot preview, timed stash, drag and annotate in Snipping Tool
- [ ] Colour history, paste at previous focus, clear unpinned, bulk file drag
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

- [ ] Floating island-based taskbar.
- [ ] Pinned applications.
- [ ] Running application indicators.
- [ ] Drag-and-drop application ordering.
- [ ] Drag-and-drop island ordering.
- [ ] Smooth icon hover animations.
- [ ] Application launch animations.
- [ ] Window attention indicators.
- [ ] Live window previews.
- [ ] Window previews draggable across monitors.
- [ ] Auto-hide.
- [ ] Always-hidden and always-visible modes.
- [ ] Top and bottom positioning.
- [ ] Multi-monitor support.
- [ ] Main-monitor-only mode.
- [ ] Per-monitor running application visibility.
- [ ] Configurable icon sizes and spacing.
- [ ] Show desktop functionality.
- [ ] Notification-area and system tray integration.
- [ ] Pinned notification-area icons.
- [ ] Overflow handling.
- [ ] Middle-click application actions.
- [ ] Right-click application context menus.
- [ ] Floating panels that do not rearrange taskbar icons.

### B. Start menu and application launcher

- [ ] Replace the conventional Windows Start experience with a native launcher.
- [ ] Application discovery and indexing.
- [ ] Search installed applications.
- [ ] Search files.
- [ ] Search Windows settings.
- [ ] Web search as an optional integration.
- [ ] Calculator queries.
- [ ] Application context menus.
- [ ] Run as administrator when explicitly requested.
- [ ] Uninstall shortcuts.
- [ ] Recently used applications.
- [ ] Keyboard navigation.
- [ ] Search indexing updates when applications are installed or removed.

### C. Home panel and contextual pill

- [ ] Media player.
- [ ] Playback controls and seeking.
- [ ] Live audio visualisation.
- [ ] Timers.
- [ ] Focus mode.
- [ ] Calendar and upcoming events.
- [ ] To-do list.
- [ ] Clipboard stash.
- [ ] Dropped file storage.
- [ ] Notifications.
- [ ] Login-code detection.
- [ ] Microphone and camera activity indicators.
- [ ] Application and agent notifications.
- [ ] Weather as an optional integration.
- [ ] AI usage and subscription limits.
- [ ] GitHub activity.

### D. Clipboard manager

- [ ] Clipboard history.
- [ ] Text, image, link and file support.
- [ ] Search clipboard history.
- [ ] Pin clipboard entries.
- [ ] Filter by content type.
- [ ] Copy without immediately pasting.
- [ ] Drag clipboard items into other applications.
- [ ] Configurable retention.
- [ ] Persistent local storage.
- [ ] Sensitive clipboard exclusion.
- [ ] Password-manager privacy detection where supported.

### E. Quick settings

- [ ] Wi-Fi.
- [ ] Bluetooth.
- [ ] Audio output selection.
- [ ] Master volume.
- [ ] Per-application volume.
- [ ] Monitor brightness.
- [ ] HDR brightness where supported.
- [ ] Power mode.
- [ ] Night light settings.
- [ ] Colour picker.
- [ ] Notification-area controls.
- [ ] Background application icons.
- [ ] Battery information.
- [ ] Network information.

### F. Window switcher

- [ ] Live application previews.
- [ ] Window titles and application icons.
- [ ] Keyboard navigation.
- [ ] Mouse navigation.
- [ ] Multi-monitor awareness.
- [ ] Window selection.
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
- [ ] Media session integration.
- [ ] Play, pause, skip and seeking.
- [ ] Microphone and camera activity indicators.
- [ ] Login-code detection and copying.
- [ ] Optional AI agent notifications.

### H. System monitoring islands

- [ ] CPU usage.
- [ ] Memory usage.
- [ ] Disk usage and activity.
- [ ] Network throughput.
- [ ] Battery.
- [ ] Screen time.
- [ ] Weather.
- [ ] GitHub activity.
- [ ] AI usage limits.
- [ ] Wallpaper and accent colour information.

## 4. NEW VEYRA FEATURES


### A. Workspace profiles

- [ ] Coding.
- [ ] Gaming.
- [ ] Studying.
- [ ] Work.
- [ ] Personal.
- [ ] Custom.
- [ ] Taskbar layout.
- [ ] Pinned applications.
- [ ] Widget configuration.
- [ ] Application shortcuts.
- [ ] Theme and accent colour.
- [ ] Window arrangement.
- [ ] Preferred monitor configuration.
- [ ] Notification preferences.
- [ ] Focus settings.
- [ ] Automation rules.
- [ ] Profiles must be manually toggleable.
- [ ] Switching profiles should be instant wherever possible.
- [ ] Users must be able to edit, duplicate, delete and reorder profiles.
- [ ] Profiles should persist across restarts.
- [ ] Support optional automatic profile activation.
- [ ] Profile activation must never unexpectedly terminate applications.
- [ ] Provide a profile switcher directly from the taskbar.

### B. Virtual desktop awareness

- [ ] Detect the currently active virtual desktop.
- [ ] Identify which windows belong to each desktop.
- [ ] Display only relevant applications when configured.
- [ ] Support desktop-specific pinned applications and layouts.
- [ ] Maintain independent workspace configurations.
- [ ] Detect desktop switching.
- [ ] Update taskbar indicators immediately.
- [ ] Provide clear visual distinction between current and inactive desktops.

### C. Advanced window snapping

- [ ] Custom snapping layouts.
- [ ] Split-screen layouts.
- [ ] Three-column and four-column layouts.
- [ ] Custom grid layouts.
- [ ] Drag-to-snap zones.
- [ ] Snap previews.
- [ ] Keyboard-based window positioning.
- [ ] Multi-monitor snapping.
- [ ] Save and restore layouts.
- [ ] Workspace-specific layouts.
- [ ] Application-specific preferred positions.
- [ ] Window arrangement presets.

### D. Global command palette

- [ ] Installed applications.
- [ ] Files and folders.
- [ ] Windows settings.
- [ ] System actions.
- [ ] Workspace profiles.
- [ ] Window management actions.
- [ ] Quick settings.
- [ ] Clipboard history.
- [ ] Automation commands.
- [ ] Plugins.
- [ ] Developer integrations.
- [ ] Fuzzy search.
- [ ] Recent commands.
- [ ] Command history.
- [ ] Keyboard-first navigation.
- [ ] User-defined commands.
- [ ] Command categories.
- [ ] Configurable shortcuts.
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

- [ ] Current download and upload speeds.
- [ ] Network adapter information.
- [ ] Active network connections.
- [ ] Per-process network usage where supported.
- [ ] Bandwidth consumption.
- [ ] Connection history.
- [ ] Network activity indicators.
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

- [ ] CPU model and utilisation.
- [ ] Per-core CPU utilisation where supported.
- [ ] RAM usage.
- [ ] GPU utilisation.
- [ ] GPU temperature where supported.
- [ ] CPU temperature where supported.
- [ ] Storage capacity.
- [ ] Disk activity.
- [ ] Battery health where exposed.
- [ ] Battery charging state.
- [ ] Network throughput.
- [ ] Display information.
- [ ] Refresh rate.
- [ ] Resolution.
- [ ] Connected peripherals.
- [ ] Running processes.

### K. Focus automation

- [ ] Configurable focus sessions.
- [ ] Pomodoro timer.
- [ ] Application-specific focus rules.
- [ ] Notification suppression.
- [ ] Automatic workspace switching.
- [ ] Focus schedules.
- [ ] Break reminders.
- [ ] Focus session statistics.
- [ ] Optional integration with Windows Do Not Disturb settings.
- [ ] Launching VS Code activates Coding mode.
- [ ] Launching a game activates Gaming mode.
- [ ] Starting a meeting activates Meeting mode.
- [ ] Starting a focus session activates the Study workspace.

## 5. OPTIONAL YASB-STYLE COMPANION SUBTOOL

- [ ] Secondary monitor status bars.
- [ ] CPU/RAM/GPU widgets.
- [ ] Network monitoring.
- [ ] Weather.
- [ ] Media controls.
- [ ] Calendar.
- [ ] Clock.
- [ ] GitHub activity.
- [ ] Developer status.
- [ ] Battery information.
- [ ] Custom text and indicators.
- [ ] Custom user-defined widgets.
- [ ] Independently installable and removable.
- [ ] Entirely Rust-native.
- [ ] No Python runtime dependency.
- [ ] No Electron or browser-based UI.
- [ ] Communicates with VEYRA through a documented, secure IPC interface.
- [ ] Has its own configuration system.
- [ ] Supports user-created themes and layouts.
- [ ] Allows widgets to be enabled, disabled and reordered.
- [ ] Can operate independently in a limited mode if the primary application is closed.
- [ ] Does not duplicate core taskbar functionality unnecessarily.

## 6. SECURITY AND PRIVACY ARCHITECTURE

- [ ] Local-first architecture.
- [ ] No telemetry by default.
- [ ] No mandatory accounts.
- [ ] No unnecessary network access.
- [ ] Encrypted sensitive local storage.
- [ ] Windows DPAPI integration.
- [ ] Secure IPC.
- [ ] Strict process permissions.
- [ ] Least-privilege execution.
- [ ] Signed application updates.
- [ ] Update integrity verification.
- [ ] Rollback on failed updates.
- [ ] Dependency vulnerability auditing.
- [ ] Explicit integration permissions.
- [ ] Secure clipboard handling.
- [ ] No DLL injection.
- [ ] No modification of Windows system files.
- [ ] No unnecessary administrator privileges.
- [ ] Application permissions.
- [ ] Enabled integrations.
- [ ] Network activity.
- [ ] Background processes.
- [ ] Update verification status.
- [ ] Security events.
- [ ] Clipboard privacy settings.

## 7. WINDOWS TASKBAR RECOVERY AND SYSTEM SAFETY

- [ ] Capture the original Windows taskbar state before attempting replacement.
- [ ] Provide a separate lightweight watchdog process.
- [ ] Restore the original Windows taskbar if VEYRA crashes or exits unexpectedly.
- [ ] Restore it if VEYRA is terminated through Task Manager.
- [ ] Provide a manual recovery command.
- [ ] Provide a safe mode.
- [ ] Provide a preview mode that runs alongside the original Windows taskbar.
- [ ] Provide an uninstall mechanism that restores Windows to its previous state.
- [ ] Ensure update failures do not leave the system without a usable taskbar.
- [ ] Test recovery under abnormal termination conditions.
