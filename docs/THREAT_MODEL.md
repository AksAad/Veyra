# Threat model

> This document covers the original Classic workspace and optional Modules. VEYRA Native has a [separate implementation and data directory](https://github.com/AksAad/Veyra/blob/main/native/START-HERE.txt).

Run on a trusted Windows 11 user account. Local processes with the same identity can read process memory, invoke DPAPI, replace files in user-writable directories and imitate the status publisher. Administrator compromise is outside this boundary.

| Input or event | Control | Residual risk |
| --- | --- | --- |
| Launcher input | Search indexed shortcuts or fixed commands. Percent-encode Windows search queries. No shell command interpreter. | Installed shortcuts, shell handlers and icons may be untrusted. |
| Clipboard content | Manual saves or session-only opt-in listener. Keep images in memory. Respect common exclusion flags. Protect journal with current-user DPAPI. | Text can appear in Home or clipboard history. Exclusion flags are optional. |
| Profile files | Bound settings size, validate coordinates, restrict pin targets. | Local files can be changed by the same user. Weather coordinates and pinned paths are readable. |
| Optional weather | Fixed HTTPS APIs, no redirects or cookies, response size limit and background parsing. | Provider and configured proxy can observe requests. Data may be stale. |
| Companion | Owner-restricted session mapping, four-byte validated status, read-only consumer. Statically compiled widgets. | A same-user process can cause spoofing or denial of service. |
| Unexpected exit | Leave Explorer enabled. Observer records appbar flags. | Unsaved state and active countdowns may be lost. |
| Setup and update | User-local copy and shortcut. Compare files before removal. No automatic downloads or startup. | Unsigned packages, untrusted mirrors and tampering by same-user processes remain risks. |

Before unrestricted release, test accessibility, hardware failures, malicious local input, update verification and recovery on disposable systems. Do not enable taskbar replacement based on the preview lifecycle test.
