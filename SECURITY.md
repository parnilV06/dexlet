# Security Policy

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `1.0.x` | Yes |
| `< 1.0.0` | No |

## Threat Model & Scope

Dexlet is built to minimize its attack surface:

- **Zero network exposure:** Neither `dexlet-overlay.exe` nor `dexlet-ui.exe` opens TCP/UDP sockets, binds HTTP servers, or makes outbound requests.
- **Local-only storage:** All user data resides in `%LOCALAPPDATA%\Dexlet\dexlet.db` (SQLite WAL with parameterized queries).
- **Local named-pipe IPC:** Communication between the two binaries uses local Windows named pipes (`\\.\pipe\dexlet-ipc` and `\\.\pipe\dexlet-ui-ipc`) with newline-delimited JSON messages.

Security reports are especially welcome for:

- Local privilege escalation or named-pipe abuse/spoofing
- Unexpected file access outside `%LOCALAPPDATA%\Dexlet\` or autostart registry mishandling
- SQLite injection, malformed IPC message crashes, or panics in non-test code
- Supply-chain issues in dependencies or release packaging scripts

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Instead, report vulnerabilities privately using **GitHub Security Advisories**:

1. Go to https://github.com/parnilV06/dexlet/security/advisories/new
2. Describe the affected version (`1.0.x`), reproduction steps, and potential impact.
3. Attach any minimal proof-of-concept script if helpful.

We aim to acknowledge reports within **72 hours** and ship fixes promptly for confirmed issues affecting `1.0.x`.
