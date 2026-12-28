# Threat model for the preview

Protect access to the Windows desktop, application integrity, private window titles, launch intent, configuration and future secrets. Trust the current Windows account, OS binaries and build toolchain. Assume arbitrary window metadata, untrusted files, broken displays and sudden termination. Same-user malware and administrator compromise are outside the isolation guarantees.

| Boundary or failure | Current mitigation | Remaining risk or gate |
|---|---|---|
| Explorer and VEYRA | Read-only appbar observer, no hooks or shell replacement | Observer can be killed. A future write path needs independently tested restoration |
| Other apps and UI | Bounded titles, escaped menu text, PID checks before activation, no elevated broker | Title and icon spoofing, HWND reuse, hung shell extensions, and restricted foreground activation |
| Shortcut files | Standard Start folders, bounded depth and count, explicit selection, no command interpreter | Trusted folders can contain malicious links or links to network locations. Shell icon extraction may resolve resources |
| Local settings | Size limit, schema checks, numeric bounds, pinned paths matched to index, temp file then rename | Same account can alter files or links. No protection against local malware |
| Process control | Session mutex, limited observer access, no command server, close-only control | Local processes can occupy the mutex or send window messages. Do not treat a window message as authorization for privileged operations |
| Native drawing | RAII for native objects, bounded bitmap sizes, thread-local UI ownership, shutdown regression test | Unsafe FFI, GPU/driver changes and allocation failures require continued testing |
| Distribution | Locked crates, public sources, checksummed portable ZIP, no self-update | Publisher or build compromise. Require signatures and independent verification before update support |
| Future integrations | Absent by default | Require opt-in network allowlists, revocation, DPAPI, bounded user/session ACL pipes, authenticated peers, versioned schema and replay limits |
| Future automation and widgets | No code loader or rule execution | Isolate extensions, validate capabilities, stop cycles, confirm sensitive actions and retain a local audit trail |

Review each new capability against these boundaries. A guest plugin must never inherit access to the clipboard, developer repositories or process control simply by connecting.
