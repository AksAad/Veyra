# Security and privacy

Run as a normal user. No installer, startup entry, privileged helper, web runtime, telemetry, account, update polling, clipboard history or remote integration. The preview reads local window metadata, Start menu shortcuts, system theme and device readings. It displays app icons using Windows shell APIs. Windows shell extensions and shortcut targets can have their own behavior, including access to remote resources. Use trusted Start menu entries.

Settings contain unencrypted preferences and optional local shortcut paths. The observer records timestamps, process IDs, exit status, first-frame duration and taskbar flags locally. A bounded log rolls over at roughly 64 KiB. The app does not log window titles or search terms. No secret store is present. Keep sensitive data out of configuration. Future credentials require current-user DPAPI and explicit consent before use.

Download from [GitHub Releases](https://github.com/AksAad/Veyra/releases). These portable builds have no Authenticode signature. A digest next to the ZIP can detect corruption but cannot authenticate the publisher independently. No update is installed automatically. Keep the previous ZIP for manual rollback. Signed manifests, trusted signing keys, version checks, verified staging, rollback and a permission dashboard remain release gates for automatic updates.

For dependency checks, inspect Cargo.lock against the [RustSec database](https://github.com/RustSec/advisory-db) and run cargo audit when available. See [threat model](THREAT_MODEL.md) and [test record](TESTING.md).
