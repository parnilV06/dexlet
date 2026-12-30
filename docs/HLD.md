# High-Level Design (HLD) — Dexlet (V1)

* **Document Version:** 1.2.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Primary Target Platform (V1):** Windows 11 (`x86_64-pc-windows-msvc`)
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/LLD.md`, `docs/SPECS.md`, `docs/UI-REDESIGN.md`, `docs/dexlet_v1_implementation_plan.md`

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
        └── dexlet-ui/          # On-demand glass popover (cpui + cpui-icons)
```

* **Non-Negotiable UI Split Rule:**
  * `dexlet-overlay` MUST use pure CPU `winit` + `softbuffer` + `tiny-skia`.
  * `dexlet-ui` MUST use **`cpui`** (`0.4.x`) + **`cpui-icons`** (`0.4.x`).
  * GPU UI toolkits (`eframe`, `egui`, `wgpu`, `glow`, `iced`, WebView) and custom `tiny-skia` stroke-glyph widgets in `dexlet-ui` are forbidden.
* **Dependency Rule:** Neither `dexlet-overlay` nor `dexlet-ui` may depend on each other; both depend exclusively on `dexlet-core`.

---

## 2. System Architecture Overview

Dexlet uses a **split-process, shared-storage, dual-pipe IPC architecture** to keep resident memory minimal and GPU usage at `0%`. The pet *is* the interface: the resident overlay owns the mascot and Focus timer, and on demand hosts a lightweight borderless glass popover that attaches to the pet and exits when dismissed.

```text
+---------------------------------------------------------------------------------+
|                          dexlet-overlay (Resident Bin)                          |
|                                                                                 |
|  [winit Transparent Window] ---> [tiny-skia Renderer] ---> [softbuffer]         |
|  [Global Cursor Polling / WS_EX_TRANSPARENT Fix]   [Drag, Multi-Monitor Snap]   |
|  [PetStateMachine + 13 Moods]  [Live Focus Mini-Pill]  [PomodoroEngine Owner]   |
|  [32x32 Procedural Tray Icon]  [IPC Server: \\.\pipe\dexlet-ipc]                |
+----------------------------------------+----------------------------------------+
                                         |  ^
                 Direct Rust Link        |  |  PomodoroCommand / TriggerReaction /
                                         |  |  SettingsUpdated / ClosePopover (NDJSON)
                                         v  |
+---------------------------------------------------------------------------------+
|                            dexlet-core (Shared Lib)                             |
|                                                                                 |
|  [Storage (SQLite WAL)]         [PlatformTracker (Win32 / Stub)]                |
|  [UsageTracker (self-excluded)] [PomodoroEngine (Monotonic Instant)]            |
|  [ReminderScheduler]            [Dual-Pipe IPC & Locked Aurora Palette]         |
+----------------------------------------+----------------------------------------+
                                         ^  |  OpenPopover / OpenOnboarding /
                 Direct Rust Link        |  |  ClosePopover / PomodoroSync (NDJSON)
                                         |  v  \\.\pipe\dexlet-ui-ipc
+---------------------------------------------------------------------------------+
|                           dexlet-ui (On-Demand Bin)                             |
|                                                                                 |
|  [cpui 0.4 + cpui-icons 0.4 Borderless Transparent Glass Popover, 392 x 552]    |
|  [Views: Stats | Focus | Tasks | Notes | Reminders | Settings + Onboarding]     |
|  [Spring Entrance/Exit] [Pin / Esc / Outside-Click Collapse] [Autostart Reg]    |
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
* **Domain Engines:** Pure-Rust state machines for `UsageTracker` (excluding Dexlet's own executables/window names), `PomodoroEngine`, and `ReminderScheduler`.
* **Shared Contracts:** Defines `IpcMessage` (incl. `PomodoroCommand`, `OpenPopover`, `OpenOnboarding`, `ClosePopover`, `SettingsUpdated`, `PomodoroSync`), `DEFAULT_PIPE_NAME`, `UI_PIPE_NAME`, `DashboardTab` (with CLI slugs), `PetReaction`, and the locked Aurora palette constants.

### 3.2 `dexlet-overlay` (Persistent Resident Binary)
* **Window & Presentation:** Borderless, transparent, always-on-top `winit` window (`240 × 240` logical px scaled by HiDPI) with `with_skip_taskbar(true)` and `windows_subsystem = "windows"`, blitted via `softbuffer`.
* **Click-Through Resilience:** Forgiving alpha hit-mask paired with adaptive global cursor polling (`30 ms` inside window bounds, `100 ms` outside) so `WS_EX_TRANSPARENT` never deadlocks `CursorMoved`. Hit regions cover the mascot and the live mini-pill.
* **Procedural Vector Rendering:** Rasterizes the Dexlet hexagon mascot, all 13 moods/expressions/props, the live Focus mini-pill (ring gauge + seven-segment `MM:SS`), and the `32×32` tray icon via `tiny-skia`.
* **Focus Timer Owner:** Runs the monotonic `PomodoroEngine`, persists sessions, celebrates completed focus blocks, reflects the phase on the pet (headphones / break), and pushes `PomodoroSync` snapshots to the popover.
* **Placement & Launch:** Enumerates monitor work areas (`EnumDisplayMonitors` + `GetMonitorInfoW`), snaps/clamps the pet to the active monitor's `rcWork`, computes the edge-aware popover offset, sends `OpenPopover` / `OpenOnboarding` to `UI_PIPE_NAME`, or spawns sibling `dexlet-ui.exe` when no popover is running.

### 3.3 `dexlet-ui` (On-Demand Glass Popover Binary)
* **Zero-Idle-RAM Design:** Exists in memory *only* while open. Dismissing collapses with a short spring exit (`≤ 220 ms`), flushes notes synchronously, sends `ClosePopover` to the overlay, and terminates cleanly.
* **CPU-Rendered `cpui` Interface:** Built with `cpui 0.4.0` + `cpui-icons 0.4.0` (native font shaping, selection, clipboard, IME, built-in widgets, quiet dark-glass theme, interruptible spring entrance/exit, `Spring`/`Calm` motion setting).
* **Dual-Pipe Sync:** Hosts `IpcServer` on `UI_PIPE_NAME` bridged to `cpui::Waker` to switch tabs, update the anchor, and apply `PomodoroSync`; sends `PomodoroCommand`, `TriggerReaction`, `SettingsUpdated`, and `ClosePopover` to `DEFAULT_PIPE_NAME`.
* **Dismissal & Focus:** Borderless transparent window that collapses on `Esc`, the close button, clicking the pet again (via overlay), or losing focus unless pinned.

---

## 4. Process Lifecycle & Concurrency Model

### 4.1 Startup Sequence (`dexlet-overlay`)
1. Probe `DEFAULT_PIPE_NAME` with `IpcMessage::WakePet`; if reachable, exit with `ExitCode::SUCCESS`.
2. Open `%LOCALAPPDATA%\Dexlet\dexlet.db` via `Storage::open_default()`, applying pragmas and idempotent migrations.
3. Check `pet_profile` (`id = 1`): if missing, set onboarding pending; otherwise load and clamp `(anchor_x, anchor_y)` to the work area of the monitor that contains it (`EnumDisplayMonitors`, primary fallback).
4. Start background `IpcServer` listener on `DEFAULT_PIPE_NAME` and register the `32×32` tray icon.
5. Enter `winit` `ControlFlow::WaitUntil(...)` event loop (1 Hz engine tick, 5 s reminder check, 30/100 ms global cursor hit-test poll, adaptive animation wakeups, Focus timer tick).

### 4.2 Threading Model
* **`dexlet-overlay`:** Main thread runs the `winit` event loop, `tiny-skia` renderer, `softbuffer` surface, and state machines. One lightweight background thread runs `IpcServer` on `DEFAULT_PIPE_NAME`.
* **`dexlet-ui`:** Main thread runs `cpui::run` (`App::ui` / `App::update`). A background thread bridges `IpcServer` on `UI_PIPE_NAME` to `cpui::Waker`; a fast/slow timer thread wakes `cpui` every `16 ms` during spring motion and every `250 ms` while a note debounce, saved flash, or live Stats view needs ticking. When all springs settle and no tick is due, the popover sleeps until input or IPC.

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
`daily_usage_summary` also filters self rows, polishes display names, and merges duplicates for existing databases.

### 5.2 Pet Click → Attached Glass Popover
```text
[Left-Click Dexlet]
   -> overlay computes work area of pet's monitor + popover placement (above/below/centered, clamped)
   -> IF pet_profile missing: send OpenOnboarding { dx, dy, work_w, work_h } to UI_PIPE_NAME
   -> ELSE if popover already open: send ClosePopover to UI_PIPE_NAME
   -> ELSE: send OpenPopover { tab: Stats, dx, dy, work_w, work_h } to UI_PIPE_NAME
            (if unreachable: spawn dexlet-ui.exe --tab stats --dx .. --dy .. --work-w .. --work-h ..)
            (clicking the live mini-pill sends OpenPopover { tab: Focus, .. })
   -> popover receives the message (or startup args), positions itself, focuses, and springs in
   -> overlay hides its mini-pill while the popover is open
```

### 5.3 Focus Command → Resident Timer → Mini-Pill & Popover Sync
```text
[User clicks Start Focus / Pause / Resume / Skip / Reset in popover]
   -> dexlet-ui sends IpcMessage::PomodoroCommand { command } to \\.\pipe\dexlet-ipc
   -> dexlet-overlay mutates its PomodoroEngine, writes SQLite pomodoro_sessions,
      triggers TaskComplete on completed focus blocks
   -> overlay sends PomodoroSync { phase, remaining_secs, is_running, completed_blocks }
      to \\.\pipe\dexlet-ui-ipc (immediately on command, then once per second/changed)
   -> while popover is closed and timer is running, overlay draws the live mini-pill
      above the pet; clicking the pet or pill opens Focus again
```

### 5.4 Task Check-Off Reaction
```text
[User checks off a task in dexlet-ui]
   -> dexlet-ui commits `completed = 1` to SQLite WAL
   -> dexlet-ui sends IpcMessage::TriggerReaction { reaction: TaskComplete } to \\.\pipe\dexlet-ipc
   -> dexlet-overlay plays TaskComplete (^ ^ + sparkles) for 1800 ms
```

### 5.5 Dismissal
```text
[Esc / close button / outside click while unpinned]
   -> dexlet-ui flushes dirty note, plays exit spring (≤ 220 ms), sends ClosePopover to overlay, quits
[Click pet again while popover open]
   -> overlay sends ClosePopover to UI_PIPE_NAME and clears its open-tab state; popover exits the same way
```

---

## 6. Architectural Trade-Offs & Decisions

| Decision | Choice | Rationale |
| :--- | :--- | :--- |
| **Single vs. Split Binary** | Split (`dexlet-overlay` + `dexlet-ui`) | Keeps resident RAM minimal, guarantees `0 MB` popover overhead when closed, and lets the overlay keep owning the mascot's alpha hit-mask and timer. |
| **UI Split** | `tiny-skia`+`softbuffer` (overlay mascot/mini-pill) / `cpui` (glass popover) | Transparent shaped mascot needs raw alpha pixmap control; the popover needs native font shaping, multiline textarea, IME, clipboard, and built-in widgets—both 100% CPU, zero GPU. |
| **Popover Window** | Borderless, transparent, always-on-top `cpui` window (Path B) | Delivers a floating pet-attached glass island without DirectComposition/DirectX, keeping the zero-DirectX guardrail and small binaries. No live DWM blur (see `docs/UI-REDESIGN.md`). |
| **Focus Timer Ownership** | Resident `dexlet-overlay` | Timers and mini-pill must keep running accurately when the popover process has exited. |
| **Database Engine** | Embedded SQLite (`WAL` mode) | Zero external dependencies, ACID durability, safe concurrent access across both binaries. |
| **IPC Mechanism** | Dual OS Named Pipes + NDJSON | Zero-dependency local messaging with zero pipe collisions and zero open TCP ports. |
