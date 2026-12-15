# High-Level Design (HLD) — Dexlet (V1)

* **Document Version:** 1.0.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Primary Target Platform (V1):** Windows 11 (`x86_64-pc-windows-msvc`)
* **Related Docs:** `docs/PRD.md`, `docs/TRD.md`, `docs/LLD.md`, `docs/V1-SPECS.md`, `docs/V1-IMPLEMENTATION.md`

---

## 1. Repository & Workspace Topology

The repository is organized into three top-level directories at the root (`Project Dexlet/`):

```text
Project Dexlet/
├── design/                     # Master PNGs, SVG vectors, Figma exports, brand inspo
├── docs/                       # Source-of-truth blueprints (PRD, TRD, HLD, LLD, V1-SPECS, V1-IMPLEMENTATION)
└── src/                        # Rust Cargo workspace root (all executable & library code)
    ├── Cargo.toml              # Workspace manifest (resolver = "2")
    └── crates/
        ├── dexlet-core/        # Shared domain library (DB, platform tracking, timers, IPC)
        ├── dexlet-overlay/     # Resident desktop pet overlay binary (winit + tiny-skia + softbuffer)
        └── dexlet-ui/          # On-demand productivity dashboard binary (cpui)
```

* **Architectural Rule:** All Cargo commands (`cargo build`, `cargo test`, `cargo clippy`) are executed from `src/`. Neither `dexlet-overlay` nor `dexlet-ui` may depend on each other; both depend exclusively on `dexlet-core`.

---

## 2. System Architecture Overview

Dexlet uses a **split-process, shared-storage architecture** designed to keep resident memory strictly `< 15 MB` and GPU usage at `0%` while still offering a full-featured productivity dashboard on demand.

```text
+-----------------------------------------------------------------------------+
|                         dexlet-overlay (Resident Bin)                       |
|                                                                             |
|  [winit Transparent Window] ---> [tiny-skia Renderer] ---> [softbuffer]     |
|  [Hit-Test & Drag Engine]        [Pet State Machine]                        |
|  [6-Segment Radial Wheel]        [System Tray Icon]                         |
|  [1 Hz Activity & Timer Loop]    [Local IPC Server (\\.\pipe\dexlet-ipc)]   |
+-------------------------------------+---------------------------------------+
                                      |
               Direct Rust Link       |        OS-Native Named Pipe (NDJSON)
                                      v
+-----------------------------------------------------------------------------+
|                           dexlet-core (Shared Lib)                          |
|                                                                             |
|  [Storage Layer (SQLite WAL)]    [PlatformTracker Trait (Win32 / Stub)]     |
|  [UsageTracker Aggregator]       [PomodoroEngine (Monotonic Instant)]       |
|  [ReminderScheduler]             [IPC Protocol Types & Aurora Palette]      |
+-------------------------------------+---------------------------------------+
                                      ^
               Direct Rust Link       |        Spawned On-Demand / Exits Cleanly
                                      |
+-----------------------------------------------------------------------------+
|                         dexlet-ui (On-Demand Bin)                           |
|                                                                             |
|  [cpui CPU-Rendered Window]                                                 |
|  [Views: Screen Time | Pomodoro | To-Do | Notepad | Reminders | Settings]   |
|  [Local IPC Client -> sends reactions & timer/settings sync to overlay]     |
+-----------------------------------------------------------------------------+
                                      |
                                      v
                +-------------------------------------------+
                |  %LOCALAPPDATA%\Dexlet\dexlet.db (WAL)    |
                +-------------------------------------------+
```

---

## 3. Component Responsibilities

### 3.1 `dexlet-core` (Shared Domain & Persistence Library)
* **Single Source of Truth:** Owns all SQLite schema migrations, WAL pragmas, and typed CRUD operations.
* **OS Abstraction:** Isolates Win32 API calls (`GetForegroundWindow`, `QueryFullProcessImageNameW`, `GetLastInputInfo`, `GetCursorPos`, fullscreen detection) behind the `PlatformTracker` trait so core logic remains unit-testable and cross-platform compilable.
* **Domain Engines:** Houses pure-Rust state machines for `UsageTracker`, `PomodoroEngine`, and `ReminderScheduler`.
* **Shared Contracts:** Defines the `IpcMessage` enum, `DashboardTab` enum, `PetMood` / `PetReaction` enums, and the locked Aurora color palette constants (`#061826`, `#173247`, `#2AEAB9`, `#CBEFEB`).

### 3.2 `dexlet-overlay` (Persistent Resident Binary)
* **Window & Presentation:** Hosts a single borderless, transparent, always-on-top `winit` window (`240 x 240` logical px scaled by HiDPI factor) blitted via `softbuffer` with zero GPU usage.
* **Procedural Vector Rendering:** Rasterizes the finalized Dexlet hexagon mascot, all facial expressions/props, and the 6-segment radial wheel using `tiny-skia`.
* **Per-Pixel Click-Through:** Computes an alpha-based hit mask so clicks outside the mascot (and outside the open radial wheel) pass straight through to underlying desktop windows.
* **Background Coordinator:** Runs the 1 Hz screen-time & idle polling loop, 5-second reminder evaluation loop, Pomodoro tick loop, and the local IPC server.
* **Process Launcher:** Spawns `dexlet-ui --tab <tab>` when a radial wheel utility slice is clicked, or sends `IpcMessage::FocusTab(<tab>)` if `dexlet-ui` is already active.

### 3.3 `dexlet-ui` (On-Demand Dashboard Binary)
* **Zero-Idle-RAM Design:** Exists in memory *only* while the user is actively interacting with Screen Time, Pomodoro, To-Do, Notepad, Reminders, or Settings. Closing the window terminates the process immediately.
* **CPU-Rendered Interface:** Built with `cpui` using the locked Aurora palette.
* **Live Synchronization:** Reads/writes directly to SQLite WAL via `dexlet-core` and emits lightweight fire-and-forget IPC events (`TriggerReaction`, `PomodoroSync`, `SettingsUpdated`) to `dexlet-overlay`.

---

## 4. Process Lifecycle & Concurrency Model

### 4.1 Startup Sequence (`dexlet-overlay`)
1. Initialize structured logging (`tracing`).
2. Open `%LOCALAPPDATA%\Dexlet\dexlet.db` via `dexlet-core`, applying `WAL`, `synchronous = NORMAL`, `foreign_keys = ON`, and `busy_timeout = 3000`.
3. Run idempotent schema migrations.
4. Check `pet_profile` (`id = 1`):
   * If missing $\rightarrow$ enter `Onboarding` mode (`"Name your Dexlet:"` floating prompt).
   * If present $\rightarrow$ load persisted `(anchor_x, anchor_y)` and clamp to active virtual monitor bounds.
5. Bind the local IPC listener (`\\.\pipe\dexlet-ipc`) on a lightweight background thread.
6. Register the Windows system tray icon (`16x16` Aurora Mint hexagon).
7. Enter the `winit` event loop (event-driven redraws only; no 60 FPS spin-loop).

### 4.2 Threading Model (`dexlet-overlay`)
* **Main Thread (UI & Event Loop):** Owns the `winit` window, `softbuffer` surface, `tiny-skia` rasterizer, and `PetStateMachine`. Never performs blocking I/O.
* **Background Worker Thread (Ticker + IPC):** Runs the 1 Hz `UsageTracker` / `PomodoroEngine` / `ReminderScheduler` tick and listens for incoming IPC messages from `dexlet-ui`, pushing lightweight `OverlayEvent` values into the `winit::EventLoopProxy` to wake the main thread only when a visual state change occurs.

### 4.3 Shutdown Sequence
* On `SIGINT`, `SIGTERM`, `WM_CLOSE`, or Tray `Quit`:
  1. Signal the background worker to flush any open `app_usage_sessions` row to SQLite.
  2. Close the IPC listener cleanly.
  3. Destroy the tray icon and exit with status code `0`.

---

## 5. Key End-to-End Data Flows

### 5.1 Passive Screen-Time & Idle Tracking
```text
[1 Hz Tick]
   -> PlatformTracker::idle_duration()
   -> IF idle >= idle_threshold_secs (default 180s):
        - UsageTracker flushes & closes active session in SQLite
        - Emit OverlayEvent::IdleState(Drowsy / Sleep)
   -> ELSE:
        - PlatformTracker::active_window() -> (exe_name, display_name)
        - UsageTracker aggregates duration (discarding switches < 3s)
        - Periodic commit to SQLite WAL (`app_usage_sessions`)
        - If exe_name matches dev tools -> Emit OverlayEvent::ContextMood(CodingMode)
```

### 5.2 Radial Wheel Launch & Task Check-Off Reaction
```text
[User Left-Clicks Dexlet]
   -> Overlay toggles 6-Segment Radial Wheel open (dirty flag -> redraw)
   -> User clicks "To-Do" slice
   -> Overlay spawns `dexlet-ui --tab todos` (or sends IPC `FocusTab(Todos)`)
   -> User checks off a task in `dexlet-ui`
   -> `dexlet-ui` commits `completed = 1` to SQLite WAL
   -> `dexlet-ui` sends IPC `TriggerReaction(TaskComplete)` to `\\.\pipe\dexlet-ipc`
   -> `dexlet-overlay` receives IPC -> wakes EventLoopProxy -> plays `TaskComplete` expression
```

### 5.3 Fullscreen Auto-Hide
```text
[1 Hz Tick (if hide_in_fullscreen == true)]
   -> PlatformTracker::is_fullscreen_on_monitor(overlay_monitor)
   -> IF true AND overlay visible:
        - Hide overlay window & pause animation timers (0% CPU)
   -> IF false AND overlay hidden by fullscreen:
        - Restore overlay window & resume idle loop
```

---

## 6. Architectural Trade-Offs & Decisions

| Decision | Choice | Rationale |
| :--- | :--- | :--- |
| **Single vs. Split Binary** | Split (`dexlet-overlay` + `dexlet-ui`) | Keeps resident RAM `< 15 MB` and guarantees `0 MB` dashboard overhead when closed. |
| **Database Engine** | Embedded SQLite (`WAL` mode) | Zero external dependencies, ACID durability, and safe concurrent access across both binaries. |
| **Rendering Pipeline** | `tiny-skia` + `softbuffer` (CPU) | Eliminates GPU context memory overhead (`30–80 MB` typical for wgpu/DirectX) and guarantees `0%` GPU usage. |
| **IPC Mechanism** | OS Named Pipe + NDJSON | Zero-dependency, sub-millisecond local messaging without opening TCP ports or triggering Windows Firewall prompts. |