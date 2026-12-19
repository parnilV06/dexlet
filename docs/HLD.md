# High-Level Design (HLD) — Dexlet (V1)

* **Document Version:** 1.1.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Primary Target Platform (V1):** Windows 11 (`x86_64-pc-windows-msvc`)
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/LLD.md`, `docs/SPECS.md`, `docs/dexlet_v1_implementation_plan.md`

---

## 1. Repository & Workspace Topology

```text
Project Dexlet/
├── .github/workflows/ci.yml    # Windows CI (fmt, clippy, test, release build)
├── README.md                   # Overview, build commands, controls & status
├── design/                     # Master PNGs, SVG vectors, Figma exports (read-only)
├── docs/                       # Source-of-truth blueprints
└── src/                        # Rust Cargo workspace root (all executable & library code)
    ├── Cargo.toml              # Workspace manifest (resolver = "2")
    └── crates/
        ├── dexlet-core/        # Shared domain library (DB, tracking, timers, IPC)
        ├── dexlet-overlay/     # Resident desktop pet (winit + softbuffer + tiny-skia)
        └── dexlet-ui/          # On-demand dashboard (cpui + cpui-icons)
```

* **Non-Negotiable UI Split Rule:**
  * `dexlet-overlay` MUST use pure CPU `winit` + `softbuffer` + `tiny-skia`.
  * `dexlet-ui` MUST use **`cpui`** (`0.4.x`) + **`cpui-icons`** (`0.4.x`).
  * GPU UI toolkits (`eframe`, `egui`, `wgpu`, `glow`, `iced`, WebView) and custom `tiny-skia` stroke-glyph widgets in `dexlet-ui` are forbidden.
* **Dependency Rule:** Neither `dexlet-overlay` nor `dexlet-ui` may depend on each other; both depend exclusively on `dexlet-core`.

---

## 2. System Architecture Overview

Dexlet uses a **split-process, shared-storage, dual-pipe IPC architecture** to keep resident memory minimal and GPU usage at `0%` while offering a crisp native productivity dashboard on demand.

```text
+---------------------------------------------------------------------------------+
|                          dexlet-overlay (Resident Bin)                          |
|                                                                                 |
|  [winit Transparent Window] ---> [tiny-skia Renderer] ---> [softbuffer]         |
|  [Global Cursor Polling / WS_EX_TRANSPARENT Fix]   [Drag & Edge Snap Engine]    |
|  [PetStateMachine + 13 Moods]  [6-Segment Radial Wheel]  [Onboarding Card]      |
|  [32x32 Procedural Tray Icon]  [IPC Server: \\.\pipe\dexlet-ipc]               |
+----------------------------------------+----------------------------------------+
                                         |  ^
                 Direct Rust Link        |  |  WakePet / PomodoroSync /
                                         |  |  TriggerReaction (NDJSON)
                                         v  |
+---------------------------------------------------------------------------------+
|                            dexlet-core (Shared Lib)                             |
|                                                                                 |
|  [Storage (SQLite WAL)]         [PlatformTracker (Win32 / Stub)]                |
|  [UsageTracker (self-excluded)] [PomodoroEngine (Monotonic Instant)]            |
|  [ReminderScheduler]            [Dual-Pipe IPC & Locked Aurora Palette]         |
+----------------------------------------+----------------------------------------+
                                         ^  |
                 Direct Rust Link        |  |  FocusTab (NDJSON)
                                         |  v  \\.\pipe\dexlet-ui-ipc
+---------------------------------------------------------------------------------+
|                          dexlet-ui (On-Demand Bin)                              |
|                                                                                 |
|  [cpui 0.4 + cpui-icons 0.4 CPU-Rendered Window]                                |
|  [Views: Stats | Focus | Tasks | Notes | Reminders | Settings]                  |
|  [IPC Server: \\.\pipe\dexlet-ui-ipc + Waker Bridge]  [Windows Autostart Reg]   |
+---------------------------------------------------------------------------------+
                                         |
                                         v
                   +-------------------------------------------+
                   |  %LOCALAPPDATA%\Dexlet\dexlet.db (WAL)    |
                   +-------------------------------------------+
```

---

## 3. Component Responsibilities

### 3.1 `dexlet-core` (Shared Domain & Persistence Library)
* **Single Source of Truth:** Owns SQLite schema migrations, WAL pragmas, and typed CRUD operations across all 7 tables.
* **OS Abstraction:** Isolates Win32 API calls (`GetForegroundWindow`, `QueryFullProcessImageNameW`, `GetLastInputInfo`, `GetTickCount64`, `GetCursorPos`, fullscreen detection) behind `PlatformTracker`, with a non-Windows `StubPlatformTracker`.
* **Domain Engines:** Pure-Rust state machines for `UsageTracker` (excluding `dexlet-overlay.exe` / `dexlet-ui.exe`), `PomodoroEngine`, and `ReminderScheduler`.
* **Shared Contracts:** Defines `IpcMessage`, `DEFAULT_PIPE_NAME` (`\\.\pipe\dexlet-ipc`), `UI_PIPE_NAME` (`\\.\pipe\dexlet-ui-ipc`), `DashboardTab`, `PetReaction`, and the locked Aurora palette constants (`#061826`, `#173247`, `#2AEAB9`, `#CBEFEB`).

### 3.2 `dexlet-overlay` (Persistent Resident Binary)
* **Window & Presentation:** Borderless, transparent, always-on-top `winit` window (`240 × 240` logical px scaled by HiDPI factor) with `with_skip_taskbar(true)` and `windows_subsystem = "windows"`, blitted via `softbuffer`.
* **Click-Through Resilience:** Forgiving `AlphaHitMask` paired with adaptive global cursor polling (`30 ms` inside window bounds, `100 ms` outside) so `WS_EX_TRANSPARENT` never deadlocks `CursorMoved`.
* **Procedural Vector Rendering:** Rasterizes the Dexlet hexagon mascot, all 13 moods/expressions/props, the 6-segment radial wheel, the `"NAME YOUR DEXLET:"` onboarding card, and the `32×32` tray icon via `tiny-skia`.
* **Single-Instance & Launcher:** Sends `WakePet` to `DEFAULT_PIPE_NAME` on startup and exits cleanly if another overlay is running. Sends `FocusTab` to `UI_PIPE_NAME` (or spawns sibling `dexlet-ui.exe --tab <slug>`) when launching dashboard tabs.

### 3.3 `dexlet-ui` (On-Demand Dashboard Binary)
* **Zero-Idle-RAM Design:** Exists in memory *only* while open. Closing the window flushes dirty notes synchronously and terminates the process cleanly.
* **CPU-Rendered `cpui` Interface:** Built with `cpui 0.4.0` + `cpui-icons 0.4.0` (native font shaping, selection, clipboard, IME, built-in widgets, and Aurora dark theme).
* **Dual-Pipe Sync:** Hosts `IpcServer` on `UI_PIPE_NAME` bridged to `cpui::Waker` to switch tabs and focus/unminimize immediately when `FocusTab` arrives; sends `PomodoroSync` and `TriggerReaction` to `DEFAULT_PIPE_NAME`.

---

## 4. Process Lifecycle & Concurrency Model

### 4.1 Startup Sequence (`dexlet-overlay`)
1. Probe `DEFAULT_PIPE_NAME` (`\\.\pipe\dexlet-ipc`) with `IpcMessage::WakePet`; if reachable, exit with `ExitCode::SUCCESS`.
2. Open `%LOCALAPPDATA%\Dexlet\dexlet.db` via `Storage::open_default()`, applying pragmas (`busy_timeout`, `WAL`, `synchronous = NORMAL`, `foreign_keys = ON`) and idempotent migrations.
3. Check `pet_profile` (`id = 1`): if missing, show onboarding card; otherwise load and clamp `(anchor_x, anchor_y)` to `SPI_GETWORKAREA`.
4. Start background `IpcServer` listener on `DEFAULT_PIPE_NAME` and register the `32×32` tray icon.
5. Enter `winit` `ControlFlow::WaitUntil(...)` event loop (1 Hz engine tick, 5 s reminder check, 30/100 ms global cursor hit-test poll, adaptive animation wakeup).

### 4.2 Threading Model
* **`dexlet-overlay`:** Main thread runs the `winit` event loop, `tiny-skia` renderer, `softbuffer` surface, and state machines (`ControlFlow::WaitUntil`). One lightweight background thread runs `IpcServer` on `DEFAULT_PIPE_NAME`.
* **`dexlet-ui`:** Main thread runs `cpui::run` (`App::ui` / `App::update`). A lightweight background thread bridges `IpcServer` on `UI_PIPE_NAME` to `cpui::Waker`, and an on-demand timer waker wakes `cpui` only when Pomodoro is running, a note save debounce is pending, or a saved toast is expiring.

---

## 5. Key End-to-End Data Flows

### 5.1 Passive Screen-Time Tracking (with Self-Exclusion)
```text
[1 Hz Tick]
   -> PlatformTracker::idle_duration()
   -> IF idle >= idle_threshold_secs (default 180s):
        - UsageTracker flushes & closes active session
        - Emit Drowsy (>=180s) / Sleep (>=600s)
   -> ELSE:
        - PlatformTracker::active_window() -> (exe_name, display_name)
        - IF exe_name in ["dexlet-overlay.exe", "dexlet-ui.exe"] (case-insensitive):
             - Flush previous session and record nothing
        - ELSE:
             - Aggregate duration (discarding switches < 3s)
             - Extend/insert row in SQLite WAL `app_usage_sessions`
```

### 5.2 Radial Wheel Launch & Task Check-Off Reaction
```text
[Left-Click Dexlet] -> Open 6-segment radial wheel -> Click "TASKS"
   -> dexlet-overlay sends IpcMessage::FocusTab { tab: Todos } to \\.\pipe\dexlet-ui-ipc
   -> If unreachable, spawns sibling `dexlet-ui.exe --tab todos`
   -> User checks off a task in `dexlet-ui`
   -> `dexlet-ui` commits `completed = 1` to SQLite WAL
   -> `dexlet-ui` sends IpcMessage::TriggerReaction { reaction: TaskComplete } to \\.\pipe\dexlet-ipc
   -> `dexlet-overlay` plays TaskComplete (^ ^ + sparkles) for 1800 ms
```

---

## 6. Architectural Trade-Offs & Decisions

| Decision | Choice | Rationale |
| :--- | :--- | :--- |
| **Single vs. Split Binary** | Split (`dexlet-overlay` + `dexlet-ui`) | Keeps resident RAM minimal and guarantees `0 MB` dashboard overhead when closed. |
| **UI Split** | `tiny-skia`+`softbuffer` (overlay) / `cpui` (dashboard) | Transparent shaped mascot needs raw alpha pixmap control; dashboard needs native font shaping, multiline textarea, IME, clipboard, and built-in widgets—both 100% CPU, zero GPU. |
| **Database Engine** | Embedded SQLite (`WAL` mode) | Zero external dependencies, ACID durability, safe concurrent access across both binaries. |
| **IPC Mechanism** | Dual OS Named Pipes + NDJSON | Zero-dependency local messaging with zero pipe collisions and zero open TCP ports. |
