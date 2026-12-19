# Technical Requirements Document (TRD) — Dexlet (V1)

* **Document Version:** 1.1.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Primary Target Platform (V1):** Windows 11 (`x86_64-pc-windows-msvc`)
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/SPECS.md`, `docs/dexlet_v1_implementation_plan.md`

---

## 1. Technical Overview

Dexlet is engineered as a **3-crate Cargo workspace** written in pure Rust (2021 edition, stable toolchain). The system enforces a strict **zero-GPU, zero-WebView, local-first** technical boundary and a **non-negotiable UI split**:

* `dexlet-core` (`lib`): Shared domain logic, SQLite WAL persistence, OS activity tracking (excluding `dexlet-overlay.exe` / `dexlet-ui.exe`), Pomodoro/reminder engines, and dual-pipe IPC protocol definitions.
* `dexlet-overlay` (`bin`): Persistent, lightweight resident process built with **`winit` + `softbuffer` + `tiny-skia`** hosting the transparent always-on-top mascot window, radial action wheel, onboarding card, system tray icon, single-instance `WakePet` guard, and local IPC server (`\\.\pipe\dexlet-ipc`).
* `dexlet-ui` (`bin`): On-demand, CPU-rendered productivity dashboard built with **`cpui` + `cpui-icons`** (native font shaping, clipboard/selection/IME, built-in widgets), spawned by `dexlet-overlay` and terminated completely upon window close to guarantee `0 MB` idle dashboard memory.

---

## 2. Technology Stack & Crate Constraints

### 2.1 Core Toolchain & Workspace
* **Language:** Rust (Edition `2021`, MSRV `1.89+` required by `cpui 0.4.0`, latest stable recommended).
* **Workspace Resolver:** `resolver = "2"` in `src/Cargo.toml`.
* **Non-Negotiable UI Split Rule:**
  * `dexlet-overlay` MUST use pure CPU `winit` + `softbuffer` + `tiny-skia`.
  * `dexlet-ui` MUST use `cpui` (+ `cpui-icons`).
* **Forbidden Dependencies:**
  * No WebView (`wry`, `tauri`, `webview2`).
  * No GPU graphics APIs or GPU UI toolkits (`eframe`, `egui`, `wgpu`, `ash`, `glow`, `glium`, `glutin`, `iced`, `vulkan`, DirectX, OpenGL).
  * No custom `tiny-skia` stroke-glyph widget fallback in `dexlet-ui`.
  * No HTTP/networking crates (`reqwest`, `hyper`, `ureq`, `tokio-tungstenite`).

### 2.2 Approved Crate Matrix

| Layer | Crate / Library | Version | Purpose & Configuration |
| :--- | :--- | :--- | :--- |
| **Windowing (Overlay)** | `winit` | `0.30` | Borderless, transparent, always-on-top overlay window & event loop. |
| **Pixel Presentation (Overlay)** | `softbuffer` | `0.4` | Zero-GPU CPU pixel buffer blitting to native OS window surfaces. |
| **2D Vector Rasterizer (Overlay)** | `tiny-skia` | `0.11` | Anti-aliased CPU vector paths, strokes, fills, mascot, radial wheel & onboarding card. |
| **Dashboard UI** | `cpui`, `cpui-icons` | `0.4.0` | 100% CPU-rendered immediate-mode UI framework with native text shaping, selection, clipboard, IME, and vector icons for `dexlet-ui`. |
| **Database** | `rusqlite` (`features = ["bundled"]`) | `0.32` | Embedded SQLite with zero external DLL dependencies. |
| **Windows OS APIs** | `windows-sys` | `0.59` | Minimal per-crate feature sets for Win32 foreground tracking, idle input polling, cursor tracking, fullscreen detection, named pipes, work area, and login autostart registry. |
| **Windows Resources** | `winresource` | `0.1` | Build-dependency embedding procedural multi-resolution `.ico` (`16×16`, `32×32`, `48×48`, `256×256`) and version metadata into both `.exe` binaries. |
| **System Tray** | `tray-icon` | `0.19` | Native Windows system tray icon and context menu (procedural `32×32` RGBA icon). |
| **Serialization & IPC** | `serde`, `serde_json` | `1.0` | Strongly typed IPC message framing (NDJSON) and settings serialization. |
| **Time & Scheduling** | `chrono` (`features = ["serde"]`) | `0.4` | Local wall-clock timestamps and reminder scheduling. |
| **Error Handling** | `thiserror` | `2` | Structured, typed domain and storage errors in `dexlet-core`. |

---

## 3. Rendering & Visual Token Constraints

### 3.1 Locked Aurora Color Tokens
All vector paths in `dexlet-overlay` and UI surfaces in `dexlet-ui` MUST reference the single shared palette module `dexlet-core::palette`:

| Token Name | Hex | RGBA (`u8`) | Primary Usage |
| :--- | :--- | :--- | :--- |
| `MIDNIGHT_ABYSS` | `#061826` | `(6, 24, 38, 255)` | Inner chamfered visor fill, antennae diamond centers, primary dashboard canvas, text on Aurora Mint buttons |
| `OCEANIC_SLATE` | `#173247` | `(23, 50, 71, 255)` | Elevated cards, radial menu segments, sidebar surface, secondary props (e.g., focus headphones) |
| `AURORA_MINT` | `#2AEAB9` | `(42, 234, 185, 255)` | Outer hexagon body, visor eyes, smile, antennae outline, active focus accent |
| `ICE_MINT_MIST` | `#CBEFEB` | `(203, 239, 235, 255)` | Eye square highlights, active icons, primary typography, subtle badges |

### 3.2 CPU Rendering & Frame Pacing Rules
* **Event-Driven Redraws:** `dexlet-overlay` MUST NOT run a continuous 60 FPS spin-loop. Frames are rasterized and presented via `softbuffer` **only** when a dirty flag is set (state change, blink tick, cursor glance delta, hover change, wheel/onboarding change, or drag movement).
* **HiDPI / Scale Factor:** All logical coordinates (`240 × 240` logical px overlay canvas) MUST be multiplied by `window.scale_factor()` when allocating the `tiny-skia::Pixmap` so vector edges remain razor-sharp on 100%, 125%, 150%, and 200% Windows scaling.
* **Strict 2D Flat Geometry:** Zero 3D bevels, drop-shadow blur passes, or bitmap sprite sheets. All mascot expressions and props are drawn procedurally via `tiny-skia::PathBuilder`.
* **Dashboard Rendering:** `dexlet-ui` uses `cpui` (zero GPU context created, native font shaping, dirty-region CPU compositing, idle buffer release).

---

## 4. Storage & Data Persistence Requirements

### 4.1 File System Location
* **Windows Path:** `%LOCALAPPDATA%\Dexlet\dexlet.db` (resolved via standard OS local data directory; created automatically if missing).
* **Unix Fallback:** `$XDG_DATA_HOME/dexlet/dexlet.db` or `$HOME/.local/share/dexlet/dexlet.db`.
* **Override (Dev/Test):** Explicit `DEXLET_DB_PATH` env var or `Storage::open_in_memory()` for unit tests.

### 4.2 SQLite Configuration Pragmas
Every SQLite connection opened by `dexlet-core` MUST execute immediately upon open (outside the DDL migration transaction so `synchronous` changes succeed):
```sql
PRAGMA busy_timeout = 3000;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
```
* **Concurrency:** `WAL` mode + `busy_timeout = 3000` guarantees concurrent reads/writes between `dexlet-overlay` (1 Hz usage writes) and `dexlet-ui` (interactive To-Do/Note writes) never fail with `SQLITE_BUSY`.
* **Migrations:** Schema initialization MUST be idempotent (`CREATE TABLE IF NOT EXISTS`) and versioned via `PRAGMA user_version` (`SCHEMA_VERSION = 1`).

---

## 5. OS Integration Requirements (Windows 11)

All OS-specific activity tracking calls MUST be isolated behind the `PlatformTracker` trait in `src/crates/dexlet-core/src/platform/`, with a Windows implementation (`win32.rs`) and a safe no-op/stub implementation (`stub.rs`) for non-Windows compilation.

### 5.1 Required Win32 APIs
1. **Foreground Application Tracking:**
   * `GetForegroundWindow` → `GetWindowThreadProcessId` → `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` → `QueryFullProcessImageNameW`.
   * Extract executable basename (e.g., `Code.exe`) and human-readable display name. Never read window titles and never log keystrokes.
   * **Self-Tracking Exclusion:** `UsageTracker` skips `dexlet-overlay.exe` and `dexlet-ui.exe` (case-insensitive) so Dexlet never pollutes Screen Time analytics.
2. **Hardware Idle Detection:**
   * `GetLastInputInfo` compared against `GetTickCount64` (using wrap-safe 32-bit subtraction on the low 32 bits) to compute exact elapsed time since last keyboard/mouse event.
3. **Cursor Tracking (Eye Glance & Hit-Test Re-Entry):**
   * `GetCursorPos` drives eye-tracking glance AND adaptive global cursor polling (`30 ms` inside window bounds / `100 ms` outside) to break the Win32 `WS_EX_TRANSPARENT` deadlock where `WindowEvent::CursorMoved` stops firing after `window.set_cursor_hittest(false)`.
4. **Click-Through Transparency:**
   * Borderless transparent always-on-top window with `with_skip_taskbar(true)`.
   * Forgiving alpha hit-test (`alpha >= 16` with `3.0` logical px padding) + wheel/onboarding/drag overrides.
5. **Fullscreen Auto-Hide Detection:**
   * Compare foreground window rect (`GetWindowRect`) against the monitor bounds (`MonitorFromWindow` + `GetMonitorInfoW`), excluding desktop shell windows (`Progman`, `WorkerW`).
6. **GUI Subsystem & Packaging Polish:**
   * `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` on both `dexlet-overlay` and `dexlet-ui` so release builds launch without a console window.
   * Procedural multi-resolution `.ico` (`16×16`, `32×32`, `48×48`, `256×256`) generated in `build.rs` and embedded via `winresource` alongside `ProductName`, `FileDescription`, and `ProductVersion`.
   * Optional Windows login autostart toggle (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `"Dexlet"` → sibling `dexlet-overlay.exe`).

---

## 6. Inter-Process Communication (IPC) — Dual Named Pipes

Because `dexlet-overlay` and `dexlet-ui` run as separate OS processes that both host an `IpcServer` simultaneously, they bind **separate local IPC endpoints** (while SQLite WAL remains the source of truth for persisted data):

* **Overlay Pipe (`DEFAULT_PIPE_NAME`):**
  * Windows: `\\.\pipe\dexlet-ipc`
  * Unix: `/tmp/dexlet-ipc.sock`
  * Receives: `TriggerReaction`, `PomodoroSync`, `WakePet`, `Ping`.
* **Dashboard Pipe (`UI_PIPE_NAME`):**
  * Windows: `\\.\pipe\dexlet-ui-ipc`
  * Unix: `/tmp/dexlet-ui-ipc.sock`
  * Receives: `FocusTab`.
* **Framing:** Newline-delimited JSON (`NDJSON`), UTF-8 encoded, max message size `16,384` bytes (`16 KB`), tagged `{"type":"...","payload":{...}}`.
* **Resilience:** Windows client retries once via `WaitNamedPipeW(..., 250)` on `ERROR_PIPE_BUSY`; server reuses a single pipe handle across clients to avoid busy gaps; callers fail gracefully if the peer is closed.
* **Single-Instance Guard (`dexlet-overlay`):** On startup before creating the window or binding `DEFAULT_PIPE_NAME`, probes with `send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::WakePet)`. If reachable, exits cleanly with `ExitCode::SUCCESS`.
* **Single-Instance Launch (`dexlet-ui`):** `dexlet-overlay::tray::open_or_focus_dashboard(tab)` sends `IpcMessage::FocusTab { tab }` to `UI_PIPE_NAME`; if unreachable, spawns sibling `dexlet-ui.exe --tab <slug>`.

---

## 7. Performance, Reliability & Build Requirements

### 7.1 Performance Budgets
| Metric | Hard V1 Target | Status |
| :--- | :--- | :--- |
| `dexlet-overlay` Working Set (RAM) | `< 15 MB` | Pending formal Windows 11 profiling |
| GPU Utilization | `0%` | Guaranteed by zero-GPU dependency tree (`cargo tree`) |
| Idle CPU Usage | `< 0.5%` | Pending formal 60-second profiling |
| `dexlet-ui` Cold Start | `< 100 ms` | Pending formal Windows 11 measurement |

### 7.2 Clock Safety & Graceful Shutdown
* **Monotonic Clocks:** All elapsed durations (Pomodoro countdowns, active session deltas, animation timers) MUST use `std::time::Instant`.
* **Wall Clocks:** `chrono::Local` is used exclusively for persisted ISO-8601 timestamps and scheduled reminder evaluation.
* **Shutdown Handling:** `dexlet-overlay` flushes any in-progress `app_usage_sessions` row to SQLite on window close, `Escape`, or Tray `Quit`. `dexlet-ui` flushes any dirty note synchronously on note switch, tab switch, and window close.

### 7.3 Error Handling & Code Quality
* **No Production Panics:** `.unwrap()` and `.expect()` are prohibited in runtime code paths (permitted only in `#[cfg(test)]` modules).
* **Static Analysis:** All commits must pass `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo tree -p dexlet-ui` (zero GPU crates), and `cargo build --release --workspace`.

### 7.4 Release Build Profile
`src/Cargo.toml` configures an optimized release profile for minimal binary footprint:
```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
```
