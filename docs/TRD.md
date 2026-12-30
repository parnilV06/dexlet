# Technical Requirements Document (TRD) — Dexlet (V1)

* **Document Version:** 1.2.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Primary Target Platform (V1):** Windows 11 (`x86_64-pc-windows-msvc`)
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/SPECS.md`, `docs/UI-REDESIGN.md`, `docs/dexlet_v1_implementation_plan.md`

---

## 1. Technical Overview

Dexlet is engineered as a **3-crate Cargo workspace** written in pure Rust (2021 edition, stable toolchain). The system enforces a strict **zero-GPU, zero-WebView, local-first** technical boundary and a **non-negotiable UI split**:

* `dexlet-core` (`lib`): Shared domain logic, SQLite WAL persistence, OS activity tracking (excluding `dexlet-overlay.exe` / `dexlet-ui.exe`), Pomodoro/reminder engines, and dual-pipe IPC protocol definitions.
* `dexlet-overlay` (`bin`): Persistent, lightweight resident process built with **`winit` + `softbuffer` + `tiny-skia`** hosting the transparent always-on-top mascot window, live Focus mini-pill, resident `PomodoroEngine`, multi-monitor anchoring, system tray icon, single-instance `WakePet` guard, and local IPC server (`\\.\pipe\dexlet-ipc`).
* `dexlet-ui` (`bin`): On-demand, CPU-rendered **pet-attached glass popover** built with **`cpui` + `cpui-icons`** (native font shaping, clipboard/selection/IME, built-in widgets). Borderless, transparent, always-on-top, skip-taskbar, non-resizable `392 × 552` window, spawned by `dexlet-overlay` and terminated completely upon dismissal to guarantee `0 MB` idle popover memory.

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
| **2D Vector Rasterizer (Overlay)** | `tiny-skia` | `0.11` | Anti-aliased CPU vector paths for the mascot, expressions/props, and the live Focus mini-pill. |
| **Popover UI** | `cpui`, `cpui-icons` | `0.4.0` | 100% CPU-rendered immediate-mode UI framework with native text shaping, selection, clipboard, IME, vector icons, per-pixel alpha layered windows, and spring widget motion. |
| **Database** | `rusqlite` (`features = ["bundled"]`) | `0.32` | Embedded SQLite with zero external DLL dependencies. |
| **Windows OS APIs** | `windows-sys` | `0.59` | Minimal per-crate feature sets for Win32 foreground tracking, idle input polling, cursor tracking, fullscreen detection, monitor enumeration/work areas, named pipes, and login autostart registry. |
| **Windows Resources** | `winresource` | `0.1` | Build-dependency embedding procedural multi-resolution `.ico` (`16×16`, `32×32`, `48×48`, `256×256`) and version metadata into both `.exe` binaries. |
| **System Tray** | `tray-icon` | `0.19` | Native Windows system tray icon and context menu (procedural `32×32` RGBA icon). |
| **Serialization & IPC** | `serde`, `serde_json` | `1.0` | Strongly typed IPC message framing (NDJSON) and settings serialization. |
| **Time & Scheduling** | `chrono` (`features = ["serde"]`) | `0.4` | Local wall-clock timestamps and reminder scheduling. |
| **Error Handling** | `thiserror` | `2` | Structured, typed domain and storage errors in `dexlet-core`. |

---

## 3. Rendering & Visual Token Constraints

### 3.1 Locked Aurora Color Tokens
Brand tokens live in `dexlet-core::palette`:

| Token Name | Hex | RGBA (`u8`) | Primary Usage |
| :--- | :--- | :--- | :--- |
| `MIDNIGHT_ABYSS` | `#061826` | `(6, 24, 38, 255)` | Inner chamfered visor fill, antennae diamond centers, glass base, text on Aurora Mint buttons |
| `OCEANIC_SLATE` | `#173247` | `(23, 50, 71, 255)` | Elevated surfaces, secondary props (e.g., focus headphones), soft inner layers |
| `AURORA_MINT` | `#2AEAB9` | `(42, 234, 185, 255)` | Outer hexagon body, visor eyes, smile, antennae outline, progress arcs/rings, single primary CTA, active checks |
| `ICE_MINT_MIST` | `#CBEFEB` | `(203, 239, 235, 255)` | Eye square highlights, primary typography, hairline rim tint |

Popover glass tints (`GLASS`, `GLASS_SOFT`, `ROW_TINT`, `RIM`, `TRACK`, `SLATE_TEXT`, `MUTED_SLATE`, `DANGER`) are derived in `dexlet-ui::theme` and specified in `docs/UI-REDESIGN.md`. Do not reintroduce heavy nested teal borders or competing solid-mint buttons.

### 3.2 CPU Rendering & Frame Pacing Rules
* **Event-Driven Redraws:** `dexlet-overlay` MUST NOT run a continuous 60 FPS spin-loop. Frames are rasterized and presented via `softbuffer` **only** when a dirty flag is set (state change, blink tick, cursor glance delta, hover change, mini-pill change, or drag movement).
* **HiDPI / Scale Factor:** All logical coordinates (`240 × 240` logical px overlay canvas, `392 × 552` logical px popover window) MUST be scaled by the monitor scale factor so vector edges remain sharp at 100%, 125%, 150%, and 200% Windows scaling.
* **Flat Mascot / Quiet Glass:** Zero 3D bevels or bitmap sprite sheets. The mascot is strictly flat 2D vector geometry via `tiny-skia::PathBuilder`. The popover is one translucent rounded glass island with a single hairline rim and soft outer shadow.
* **Popover Rendering:** `dexlet-ui` uses `cpui` (zero GPU context, native font shaping, per-pixel alpha layered composition, dirty-region CPU updates, motion that settles to no wakeups).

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
* **Concurrency:** `WAL` mode + `busy_timeout = 3000` guarantees concurrent reads/writes between `dexlet-overlay` (1 Hz usage writes, Pomodoro session writes) and `dexlet-ui` (interactive To-Do/Note/Reminder writes) never fail with `SQLITE_BUSY`.
* **Migrations:** Schema initialization MUST be idempotent (`CREATE TABLE IF NOT EXISTS`) and versioned via `PRAGMA user_version` (`SCHEMA_VERSION = 1`).

---

## 5. OS Integration Requirements (Windows 11)

All OS-specific activity tracking calls MUST be isolated behind the `PlatformTracker` trait in `src/crates/dexlet-core/src/platform/`, with a Windows implementation (`win32.rs`) and a safe no-op/stub implementation (`stub.rs`) for non-Windows compilation.

### 5.1 Required Win32 APIs
1. **Foreground Application Tracking:**
   * `GetForegroundWindow` → `GetWindowThreadProcessId` → `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` → `QueryFullProcessImageNameW`.
   * Extract executable basename and a human-readable display name (strip `.exe`/`.Root`, unions PascalCase, title-cases separators, known Windows/UWP names). Never read window titles and never log keystrokes.
   * **Self-Tracking Exclusion:** `UsageTracker` and `daily_usage_summary` skip `dexlet-overlay.exe`, `dexlet-ui.exe`, `dexlet overlay`, and `dexlet ui` (case-insensitive).
2. **Hardware Idle Detection:**
   * `GetLastInputInfo` compared against `GetTickCount64` (wrap-safe 32-bit subtraction) to compute elapsed time since last keyboard/mouse event.
3. **Cursor Tracking (Eye Glance & Hit-Test Re-Entry):**
   * `GetCursorPos` drives eye-tracking glance AND adaptive global cursor polling (`30 ms` inside window bounds / `100 ms` outside) to break the Win32 `WS_EX_TRANSPARENT` deadlock where `WindowEvent::CursorMoved` stops firing after `window.set_cursor_hittest(false)`.
4. **Click-Through Transparency & Hit Regions:**
   * Borderless transparent always-on-top overlay window with `with_skip_taskbar(true)` and per-pixel alpha hit-test (`alpha >= 16` with `3.0` logical px padding) plus mini-pill / drag overrides. Clicking transparent overlay areas passes through to desktop/apps; clicking the mascot or mini-pill works on the first click at every DPI.
5. **Multi-Monitor Work Areas:**
   * `EnumDisplayMonitors` + `GetMonitorInfoW` enumerate all active monitor `rcWork` rectangles; the work area containing the pet's centre is used for snapping, clamping, and popover placement, falling back to the primary monitor only when needed.
6. **Fullscreen Auto-Hide Detection:**
   * Compare foreground window rect (`GetWindowRect`) against the monitor bounds (`MonitorFromWindow` + `GetMonitorInfoW`), excluding desktop shell windows (`Progman`, `WorkerW`).
7. **GUI Subsystem & Packaging Polish:**
   * `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` on both binaries so release builds launch without a console window.
   * Procedural multi-resolution `.ico` (`16×16`, `32×32`, `48×48`, `256×256`) generated in `build.rs` and embedded via `winresource` alongside `ProductName`, `FileDescription`, and `ProductVersion`.
   * Optional Windows login autostart toggle (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `"Dexlet"` → sibling `dexlet-overlay.exe`).

---

## 6. Inter-Process Communication (IPC) — Dual Named Pipes

`dexlet-overlay` and `dexlet-ui` run as separate OS processes that both host an `IpcServer`; they bind **separate local endpoints** (SQLite WAL remains the source of truth for persisted data):

* **Overlay Pipe (`DEFAULT_PIPE_NAME`):** `\\.\pipe\dexlet-ipc` (Unix: `/tmp/dexlet-ipc.sock`)
  * Receives: `TriggerReaction`, `PomodoroCommand`, `SettingsUpdated`, `ClosePopover`, `WakePet`, `Ping` (and legacy `FocusTab`).
  * Sends to the popover: `PomodoroSync` (phase, remaining_secs, is_running, completed_blocks) at most twice a second while open and immediately after commands.
* **Popover Pipe (`UI_PIPE_NAME`):** `\\.\pipe\dexlet-ui-ipc` (Unix: `/tmp/dexlet-ui-ipc.sock`)
  * Receives: `OpenPopover { tab, dx, dy, work_w, work_h }`, `OpenOnboarding { dx, dy, work_w, work_h }`, `ClosePopover`, `FocusTab`, `PomodoroSync`, `TogglePomodoro`.
* **Framing:** Newline-delimited JSON (`NDJSON`), UTF-8 encoded, max message size `16,384` bytes (`16 KB`), tagged `{"type":"...","payload":{...}}`.
* **Resilience:** Windows client retries once via `WaitNamedPipeW(..., 250)` on `ERROR_PIPE_BUSY`; server reuses a single pipe handle across clients to avoid busy gaps; callers fail gracefully if the peer is closed.
* **Single-Instance Guard (`dexlet-overlay`):** On startup before creating the window or binding `DEFAULT_PIPE_NAME`, probes with `send_ipc_message(DEFAULT_PIPE_NAME, &IpcMessage::WakePet)`. If reachable, exits cleanly with `ExitCode::SUCCESS`.
* **Popover Launch/Focus (`dexlet-overlay`):** Computes the anchored logical offset and sends `OpenPopover` to `UI_PIPE_NAME`; if unreachable, spawns sibling `dexlet-ui.exe --tab <slug> --dx .. --dy .. --work-w .. --work-h ..`.

---

## 7. Performance, Reliability & Build Requirements

### 7.1 Performance Budgets
| Metric | Hard V1 Target | Status |
| :--- | :--- | :--- |
| `dexlet-overlay` Working Set (RAM) | `< 15 MB` | Pending formal Windows 11 profiling |
| GPU Utilization | `0%` | Guaranteed by zero-GPU dependency tree (`cargo tree`) |
| Idle CPU Usage | `< 0.5%` | Pending formal 60-second profiling |
| `dexlet-ui` Cold Start to first popover frame | `< 100 ms` | Pending formal Windows 11 measurement |

### 7.2 Clock Safety & Graceful Shutdown
* **Monotonic Clocks:** All elapsed durations (Pomodoro countdowns, active session deltas, spring animation steps) MUST use `std::time::Instant`.
* **Wall Clocks:** `chrono::Local` is used exclusively for persisted ISO-8601 timestamps and scheduled reminder evaluation.
* **Shutdown Handling:** `dexlet-overlay` flushes any in-progress `app_usage_sessions` row to SQLite on window close, tray `Quit`, and shuts down the popover. `dexlet-ui` flushes any dirty note synchronously on note switch, tab switch, collapse, and process exit, and sends `ClosePopover` to the overlay so its open-tab state stays accurate.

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
