# Technical Requirements Document (TRD) — Dexlet (V1)

* **Document Version:** 1.0.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Primary Target Platform (V1):** Windows 11 (`x86_64-pc-windows-msvc`)
* **Related Docs:** `docs/PRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/V1-SPECS.md`, `docs/V1-IMPLEMENTATION.md`

---

## 1. Technical Overview

Dexlet is engineered as a **3-crate Cargo workspace** written in pure Rust (2021 edition, stable toolchain). The system enforces a strict **zero-GPU, zero-WebView, local-first** technical boundary:

* `dexlet-core` (`lib`): Shared domain logic, SQLite WAL persistence, OS activity tracking, Pomodoro/reminder engines, and IPC protocol definitions.
* `dexlet-overlay` (`bin`): Persistent, lightweight resident process hosting the transparent always-on-top mascot window, `tiny-skia` vector renderer, radial action wheel, and local IPC server.
* `dexlet-ui` (`bin`): On-demand, CPU-rendered productivity dashboard spawned by `dexlet-overlay` and terminated completely upon window close to guarantee `0 MB` idle dashboard memory.

---

## 2. Technology Stack & Crate Constraints

### 2.1 Core Toolchain & Workspace
* **Language:** Rust (Edition `2021`, MSRV `1.80+`, latest stable recommended).
* **Workspace Resolver:** `resolver = "2"` in root `Cargo.toml`.
* **Forbidden Dependencies:** No WebView (`wry`, `tauri`, `webview2`), no GPU graphics APIs (`wgpu`, `ash`, `glow`, `glium`), and **no HTTP/networking crates** (`reqwest`, `hyper`, `ureq`, `tokio-tungstenite`) are permitted anywhere in the workspace.

### 2.2 Approved Crate Matrix

| Layer | Crate / Library | Purpose & Configuration |
| :--- | :--- | :--- |
| **Windowing (Overlay)** | `winit` | Borderless, transparent, always-on-top overlay window & event loop. |
| **Pixel Presentation** | `softbuffer` | Zero-GPU CPU pixel buffer blitting to native OS window surfaces. |
| **2D Vector Rasterizer** | `tiny-skia` | Anti-aliased CPU vector paths, strokes, fills, and gradients for the mascot & radial wheel. |
| **Dashboard UI** | `cpui` (`DEEIX-AI/cpui`) | Lightweight CPU-rendered UI framework for `dexlet-ui`. |
| **Database** | `rusqlite` (`features = ["bundled"]`) | Embedded SQLite with zero external DLL dependencies. |
| **Windows OS APIs** | `windows-sys` (or `windows`) | Win32 foreground window inspection, idle input polling, cursor tracking, layered window hit-testing, and fullscreen detection. |
| **System Tray** | `tray-icon` | Native Windows system tray icon and fallback context menu. |
| **Serialization & IPC** | `serde`, `serde_json` | Strongly typed IPC message framing (NDJSON) and settings serialization. |
| **Time & Scheduling** | `chrono` (`features = ["clock"]`) | Local wall-clock timestamps and reminder scheduling. |
| **Error Handling** | `thiserror` | Structured, typed domain and storage errors in `dexlet-core`. |
| **Logging** | `tracing`, `tracing-subscriber` | Lightweight structured diagnostics with file/console output (debug/release configurable). |

---

## 3. Rendering & Visual Token Constraints

### 3.1 Locked Aurora Color Tokens
All vector paths in `dexlet-overlay` and UI surfaces in `dexlet-ui` MUST reference a single shared palette module in `dexlet-core` (or mirrored constants):

| Token Name | Hex | RGBA (`u8`) | Primary Usage |
| :--- | :--- | :--- | :--- |
| `MIDNIGHT_ABYSS` | `#061826` | `(6, 24, 38, 255)` | Inner chamfered visor fill, antennae diamond centers, deepest dashboard canvas |
| `OCEANIC_SLATE` | `#173247` | `(23, 50, 71, 255)` | Elevated cards, radial menu segments, secondary props (e.g., focus headphones) |
| `AURORA_MINT` | `#2AEAB9` | `(42, 234, 185, 255)` | Outer hexagon body, visor eyes, smile, antennae outline, active focus accent |
| `ICE_MINT_MIST` | `#CBEFEB` | `(203, 239, 235, 255)` | Eye square highlights, active icons, primary typography, subtle badges |

### 3.2 CPU Rendering & Frame Pacing Rules
* **Event-Driven Redraws:** `dexlet-overlay` MUST NOT run a continuous 60 FPS spin-loop. Frames are rasterized and presented via `softbuffer` **only** when a dirty flag is set (state change, blink tick, cursor glance delta, hover change, or drag movement).
* **HiDPI / Scale Factor:** All logical coordinates (`240 x 240` logical px overlay canvas) MUST be multiplied by `window.scale_factor()` when allocating the `tiny-skia::Pixmap` so vector edges remain razor-sharp on 100%, 125%, 150%, and 200% Windows scaling.
* **Strict 2D Flat Geometry:** Zero 3D bevels, drop-shadow blur passes, or bitmap sprite sheets. All expressions and props are drawn procedurally via `tiny-skia::PathBuilder`.

---

## 4. Storage & Data Persistence Requirements

### 4.1 File System Location
* **Windows Path:** `%LOCALAPPDATA%\Dexlet\dexlet.db` (resolved via standard OS local data directory; created automatically if missing).
* **Fallback (Dev/Test):** Support an explicit path override (e.g., `DEXLET_DB_PATH` env var or `:memory:` for unit tests).

### 4.2 SQLite Configuration Pragmas
Every SQLite connection opened by `dexlet-core` MUST execute the following pragmas immediately upon open:
```sql
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 3000;
```
* **Concurrency:** `WAL` mode + `busy_timeout = 3000` guarantees concurrent reads/writes between `dexlet-overlay` (1 Hz usage writes) and `dexlet-ui` (interactive To-Do/Note writes) never fail with `SQLITE_BUSY`.
* **Migrations:** Schema initialization MUST be idempotent (`CREATE TABLE IF NOT EXISTS`) and versioned via `PRAGMA user_version` for safe future V2 upgrades.

---

## 5. OS Integration Requirements (Windows 11)

All OS-specific calls MUST be isolated behind the `PlatformTracker` trait in `crates/dexlet-core/src/platform/`, with a Windows implementation (`win32.rs`) and a safe no-op/stub implementation (`stub.rs`) for non-Windows compilation.

### 5.1 Required Win32 APIs
1. **Foreground Application Tracking:**
   * `GetForegroundWindow` $\rightarrow$ `GetWindowThreadProcessId` $\rightarrow$ `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` $\rightarrow$ `QueryFullProcessImageNameW`.
   * Extract executable basename (e.g., `Code.exe`) and human-readable display name. Never read window titles if privacy mode is enabled, and never log keystrokes.
2. **Hardware Idle Detection:**
   * `GetLastInputInfo` compared against `GetTickCount64` (handling 32-bit wrap-around safely) to compute exact elapsed time since last keyboard/mouse event.
3. **Cursor Tracking (Eye Glance):**
   * `GetCursorPos` to sample global desktop pointer coordinates for smooth eye-tracking when active.
4. **Click-Through Transparency:**
   * Transparent layered window (`WS_EX_LAYERED`, `WS_EX_TOOLWINDOW` so the overlay does not clutter Alt-Tab or the taskbar).
   * Dynamic hit-testing: pass clicks through transparent pixels outside the mascot hexagon (and outside the radial wheel when open) to underlying windows.
5. **Fullscreen Auto-Hide Detection:**
   * Compare foreground window rect (`GetWindowRect`) against the monitor bounds (`MonitorFromWindow` + `GetMonitorInfoW`), excluding desktop shell windows (`Progman`, `WorkerW`).

---

## 6. Inter-Process Communication (IPC)

Because `dexlet-overlay` and `dexlet-ui` run as separate OS processes, they communicate over a lightweight local IPC channel for real-time UI sync (while SQLite WAL remains the source of truth for persisted data):

* **Transport:**
  * Windows: Named Pipe `\\.\pipe\dexlet-ipc`.
  * Unix (dev/fallback): Unix Domain Socket `/tmp/dexlet-ipc.sock`.
* **Framing:** Newline-delimited JSON (`NDJSON`), UTF-8 encoded, max message size `16 KB`.
* **Resilience:** IPC calls from `dexlet-ui` MUST use short timeouts (`<= 250 ms`) and fail gracefully without crashing if `dexlet-overlay` is temporarily unavailable.
* **Core Message Types:**
  * `FocusTab(DashboardTab)` — Sent by `dexlet-overlay` if `dexlet-ui` is already running.
  * `TriggerReaction(PetReaction)` — Sent by `dexlet-ui` (e.g., `TaskComplete` when a To-Do is checked off).
  * `PomodoroSync(PomodoroSnapshot)` — Keeps timer state synchronized between overlay and dashboard.
  * `SettingsUpdated` — Instructs `dexlet-overlay` to reload changed preferences (e.g., idle threshold, fullscreen auto-hide).

---

## 7. Performance, Reliability & Build Requirements

### 7.1 Performance Budgets
| Metric | Hard V1 Target | Measurement Method |
| :--- | :--- | :--- |
| `dexlet-overlay` Working Set (RAM) | `< 15 MB` | Windows Task Manager / Process Explorer (steady state) |
| GPU Utilization | `0%` | Windows Task Manager GPU Engine column (must be blank) |
| Idle CPU Usage | `< 0.5%` | 60-second average while mascot is stationary |
| `dexlet-ui` Cold Start | `< 100 ms` | Timestamp from radial wheel click to first `cpui` frame |

### 7.2 Clock Safety & Graceful Shutdown
* **Monotonic Clocks:** All elapsed durations (Pomodoro countdowns, active session deltas, animation timers) MUST use `std::time::Instant`.
* **Wall Clocks:** `chrono::Local` is used exclusively for persisted ISO-8601 timestamps and scheduled reminder evaluation.
* **Shutdown Handling:** `dexlet-overlay` MUST intercept `SIGINT`, `SIGTERM`, and `WM_CLOSE` / tray Quit to flush any in-progress `app_usage_sessions` row to SQLite before exiting with code `0`.

### 7.3 Error Handling & Code Quality
* **No Production Panics:** `.unwrap()` and `.expect()` are prohibited in runtime code paths (permitted only in `#[cfg(test)]` modules).
* **Static Analysis:** All commits must pass `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.

### 7.4 Release Build Profile
Root `Cargo.toml` MUST configure an optimized release profile for minimal binary footprint:
```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```