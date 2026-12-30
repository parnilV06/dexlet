# Product Requirements Document (PRD) — Dexlet (V1)

- **Document Version:** 1.3.0
- **Status:** v1.0.0 Launch Ready (Locked for V1)
- **Product Name:** Dexlet
- **License:** Apache-2.0
- **Primary Target Platform (V1):** Windows 11 (x86_64)
- **Architecture Paradigm:** Local-first, native Rust, 100% CPU-rendered 2D vector UI

---

## 1. Executive Summary

**Dexlet** is a minimalist, local-first desktop companion and personal productivity companion written in Rust. It bridges the gap between ambient desktop pets and high-craft developer utilities (inspired by the floating-island craft of Raycast, Linear, and Apple Dynamic Island).

Unlike Electron/WebView productivity apps that consume hundreds of megabytes of RAM or 3D desktop pets that drain GPU resources and feel like plastic toys, Dexlet runs as a featherweight, CPU-rasterized 2D vector sprite anchored above the user's taskbar. It passively tracks active screen time, reflects the user's work/focus rhythm through expressive states, and **the pet is the interface**: clicking Dexlet opens a compact, borderless, translucent dark-glass popover attached directly to it, with a live mini-pill above the pet whenever a Focus timer runs while the popover is closed.

---

## 2. Problem Statement & Target Audience

### 2.1 Target Users
- Developers, students, writers, and knowledge workers who spend extended hours on desktop environments.
- Users who value minimalist, distraction-free, native software with strict privacy guarantees and zero subscription or cloud lock-in.

### 2.2 Core Problems Solved
1. **Context-Switching Friction:** Checking timers, jotting quick notes, or ticking off tasks typically requires switching browser tabs or opening heavy apps. Dexlet puts them in a popover that grows right out of the pet.
2. **Resource Bloat:** Modern productivity widgets and desktop companions rely on Chromium/WebView2 or GPU shaders, causing unnecessary RAM and battery drain.
3. **Lack of Ambient Feedback:** Traditional productivity tools are passive until opened; they do not provide peripheral, non-intrusive awareness of focus sessions, long work streaks, or break times.

---

## 3. Product Principles & Brand Identity

All implementation and UI decisions MUST adhere to these locked principles:

1. **OS-Native Flat 2D Vector Aesthetic:** The mascot is strictly flat 2D vector geometry. **Zero** 3D shading, glossy plastic bevels, skeuomorphic textures, or limbs (no arms/legs). The popover follows the "Quiet Dark Glass" language: one translucent rounded island, a single hairline rim, one soft shadow, flat tonal row fills, and restrained Aurora Mint accents.
2. **Local-First & Zero Telemetry:** 100% of user data resides in a local SQLite database. Zero network requests, zero analytics, zero accounts.
3. **Peripheral, Never Intrusive:** Dexlet must never steal OS keyboard focus during ambient animations, reminders, or state transitions. The popover takes focus only while the user is actively using it and collapses when focus is lost (unless pinned).
4. **Locked Visual Identity (Aurora Palette):**
   - **Aurora Mint (`#2AEAB9`):** Outer flat-bottomed, flat-topped rounded hexagon body, visor eyes, smile, antennae outline, progress arcs/rings, single primary CTA, active checks.
   - **Midnight Abyss (`#061826`):** Inner chamfered hexagonal visor fill, antennae diamond centers, glass base, text on Aurora Mint buttons.
   - **Oceanic Slate (`#173247`):** Elevated surfaces, secondary vector props (e.g., focus headphones), soft inner glass layers.
   - **Ice Mint Mist (`#CBEFEB`):** Eye pixel highlights, primary typography, hairline rim tint, subtle sparkle/badge accents.

---

## 4. Functional Requirements (V1)

### 4.1 First-Run Onboarding (`FR-01`)
- **FR-01.1:** On initial launch (when no `pet_profile` record exists in SQLite), Dexlet spawns on the bottom-right edge of the primary monitor above the taskbar.
- **FR-01.2:** Clicking Dexlet (or any launch attempt while no profile exists) opens the pet-attached glass popover with a centered onboarding card rendered in crisp shaped text asking the user to name their Dexlet. No painted stroke-glyph text is used.
- **FR-01.3:** Input rules: max 24 characters, leading/trailing whitespace trimmed. Submitting an empty string defaults the name to `"Dex"`. `Enter` submits; `Esc` commits `"Dex"` so onboarding can never get stuck.
- **FR-01.4:** Upon submission, the profile is persisted to SQLite, Dexlet plays the `TaskComplete` celebration expression, and normal operation begins.

### 4.2 Desktop Overlay & Mascot Physics (`FR-02`)
- **FR-02.1:** Dexlet renders inside a borderless, transparent, always-on-top overlay window (`dexlet-overlay`).
- **FR-02.2:** **Per-Pixel Click-Through:** Transparent pixels outside the mascot silhouette and the live mini-pill MUST pass mouse clicks directly through to underlying desktop windows and icons. The borderless popover is its own window focused on the nearby pet.
- **FR-02.3:** **Drag & Edge Snapping:** Left-clicking and dragging (`> 4 px` movement threshold) moves Dexlet smoothly. Releasing the mouse snaps Dexlet to the nearest edge or top border of the active monitor's work area and persists the logical `(anchor_x, anchor_y)` coordinates to SQLite. An open popover re-anchors to follow the pet.
- **FR-02.4:** **Multi-Monitor Resilience:** `EnumDisplayMonitors` + `GetMonitorInfoW` enumerate every active monitor's `rcWork`. Snapping, clamping, and popover placement use the work area of the monitor that contains Dexlet, falling back to the primary monitor only when needed.
- **FR-02.5:** **Fullscreen Auto-Hide:** When a foreground application enters exclusive or borderless fullscreen on Dexlet's monitor (e.g., games, videos), Dexlet pauses rendering and hides itself until fullscreen exits (configurable in settings; enabled by default).
- **FR-02.6:** **System Tray Fallback:** A minimal Aurora Mint hexagon icon resides in the Windows system tray, providing quick access to *Open Dexlet*, *Start / Pause Focus*, *Toggle Sleep*, *Reset Position*, and *Quit Dexlet*.

### 4.3 Reactive State & Expression Engine (`FR-03`)
Dexlet's personality is driven strictly by vector eye/mouth morphs, twin diamond spark antennae angles, and minimal `#CBEFEB` / `#173247` vector props:

- **FR-03.1 (Idle & Ambient Loop):**
  - `NeutralIdle`: Vertical pill eyes with `#CBEFEB` corner pixel highlights, gentle smile, upright antennae, subtle 2 px vertical float.
  - `NaturalBlink`: Randomized every 3–5 seconds (~120 ms vertical eye squash).
  - `CursorGlance`: Eyes and highlights smoothly track toward the user's mouse cursor within screen radius.
  - `Drowsy`: Triggered after the configured idle threshold (default 3 minutes of zero OS input; half-lidded eyes, drooping antennae).
  - `Sleep`: Triggered after 10+ minutes of OS idle or manual `Toggle Sleep` (closed downward-curved eyes, folded antennae, floating `z Z z` glyphs).
- **FR-03.2 (Autonomous Micro-Animations):** Every 2–4 minutes while active, Dexlet may trigger a subtle, non-intrusive animation (*Spark Pulse*, *Curious Tilt*, *Micro-Hop*, *Left-Right Scan*, *Quick Yawn*, or *Taskbar Peek*).
- **FR-03.3 (Event-Driven Reactions):**
  - `TaskComplete`: Upward-arched `^ ^` eyes, open grin, perked antennae with extra `#CBEFEB` sparkles (triggered when a To-Do is checked off or a Pomodoro focus block finishes).
  - `PetClicked`: Blissful `u u` closed-eye smile with cheek dashes on double-click.
  - `ReminderPing`: Wide attentive eyes, small `o` mouth, pulsing ring around antennae.
  - `SkepticalCheck`: Asymmetric raised brow when a user-configured distraction app is focused during an active Pomodoro session.
  - `OverdueAlert`: Brief `X X` eyes and wavy mouth when a reminder is overdue or an action fails.
- **FR-03.4 (Contextual Task Looks):**
  - `PomodoroFocus`: Determined angled brows + minimal `#173247` / `#CBEFEB` over-ear headphones hugging the hexagon sides.
  - `DeepFlow`: Confident smirk + brighter `#CBEFEB` eye core after 2+ consecutive Pomodoro blocks or 45+ minutes uninterrupted work.
  - `BreakHydration`: Relaxed `u u` smile + minimal `#CBEFEB` water droplet or mug badge during breaks/nudges.
  - `CodingMode`: Minimal `#CBEFEB` visor glasses or `< >` code-glint eye highlights when an IDE or terminal is the foreground window.
  - `LateNightOwl`: Half-lidded eyes + floating `#CBEFEB` crescent moon badge after 11:30 PM local time while active.

### 4.4 Pet-Attached Glass Popover (`FR-04`)
- **FR-04.1:** A single left-click (without drag) on Dexlet toggles a compact, borderless, translucent dark-glass popover anchored directly to the pet (opening on Focus by default). It visually grows out of the pet rather than appearing as a separate titled app window.
- **FR-04.2:** The popover is a floating `392 × 552` logical window (`368 × 528` panel plus shadow margin, radius `20 px`) with a subtle hairline rim and soft outer shadow. It keeps Dexlet visible and reactive below/beside it.
- **FR-04.3:** **Edge-Aware Anchoring:** Placement uses the active monitor's work area: prefer above the pet with a `10 px` gap, flip below when there is no room above, and clamp inside the work area horizontally with an `8 px` margin.
- **FR-04.4:** **In-Place Navigation:** A compact floating segmented pill bar switches between `Focus`, `Tasks`, `Notes`, `Remind`, and `Stats`, with the active pill sliding; a small Settings gear sits in the header alongside Pin and Close. Panels keep a stable height so switching does not jump.
- **FR-04.5:** **Dismissal:** `Esc`, clicking the pet again, the Close button, or clicking outside collapses the popover back into the pet. A Pin toggle keeps it open when focus is lost. Unpinned dismissal exits cleanly, returning popover memory to `0 MB`.
- **FR-04.6:** **Keyboard Input:** Real keyboard input (typing, selection, clipboard copy/paste, caret, IME) works in Tasks, Notes, Reminders, and onboarding inside the focused popover.
- **FR-04.7:** **Live Focus Mini-Pill:** While a Focus timer is running and the popover is closed, a compact translucent capsule floats above Dexlet showing a mint ring gauge and tabular `MM:SS`. Clicking Dexlet or the pill expands back to Focus.

### 4.5 Local Screen-Time & Idle Tracker (`FR-05`)
- **FR-05.1:** Polls the foreground Windows executable name and display name at `1 Hz` (`1000 ms`).
- **FR-05.2:** Queries OS hardware idle time (`GetLastInputInfo`). When idle time exceeds the configurable threshold (default `180 seconds`), active tracking pauses and the current session closes so AFK time is never counted.
- **FR-05.3:** **Noise Coalescing:** Rapid window switches lasting `< 3 seconds` are discarded/coalesced to prevent database churn.
- **FR-05.4:** **Self-Exclusion & Clean Names:** Dexlet's own executables and window names (`dexlet-overlay.exe`, `dexlet-ui.exe`, `dexlet overlay`, `dexlet ui`) are excluded from tracking and summaries. App names strip `.exe`/`.Root`, unions PascalCase, and polish common Windows/UWP names.
- **FR-05.5:** **Coding Detection:** Coding-app detection is case-insensitive and tolerant of executable spelling, and includes Antigravity IDE (`antigravity.exe`, `antigravityide.exe`), Zed, and Sublime Text by default so coding share is accurate.
- **FR-05.6:** Persists aggregated usage sessions to SQLite WAL (`app_usage_sessions`) and exposes daily totals and per-app breakdowns in the Stats view.

### 4.6 Pomodoro Focus Timer (`FR-06`)
- **FR-06.1:** Supports `Focus` (default `25 min`), `Short Break` (default `5 min`), and `Long Break` (default `15 min`, triggered every 4 focus blocks). All durations are user-configurable through presets.
- **FR-06.2:** Uses monotonic clock deltas (`Instant`) so system clock adjustments or sleep/wake cycles do not corrupt timer state.
- **FR-06.3:** The resident overlay owns the timer. The popover shows a context-aware single primary CTA (`Start Focus` / `Pause` / `Resume`) with `Skip` and `Reset` disabled when idle, and mirrors the overlay's live state. Starting Focus immediately switches Dexlet to `PomodoroFocus`; completing a focus block logs the session to SQLite and triggers `TaskComplete`. The mini-pill stays live even when the popover is closed.
- **FR-06.4:** Recent Sessions filters out all brief accidental runs under `10 seconds` (completed or aborted) and uses distinct icons for Focus versus break rows.

### 4.7 Quick To-Do List (`FR-07`)
- **FR-07.1:** Users can create, reorder, complete, and delete local tasks. Filters: `All` / `Active` / `Done`.
- **FR-07.2:** Checking off a task commits `completed = 1` with a timestamp to SQLite and sends an IPC event to `dexlet-overlay` to immediately play the `TaskComplete` celebration animation.

### 4.8 Scratchpad Notepad (`FR-08`)
- **FR-08.1:** Provides a fast, plain-text / Markdown-friendly scratchpad with multiple notes, editable title, word count, and a quiet `Saved` indicator.
- **FR-08.2:** Changes auto-save to SQLite with a short debounce (`500 ms`); switching notes or tabs, collapsing, or closing flushes synchronously so no notes are lost.

### 4.9 Local Reminder Scheduler (`FR-09`)
- **FR-09.1:** Supports one-time scheduled reminders and recurring rules (`daily`, `weekdays`, or `hourly_interval:<mins>` for hydration/stretch nudges), with offset presets `+15m`, `+30m`, `+1h`, `+3h` and human-readable trigger labels.
- **FR-09.2:** Evaluated every `5 seconds` against local wall-clock time. Firing a reminder triggers `ReminderPing` on the mascot without stealing focus.

### 4.10 On-Demand Popover Process (`FR-10`)
- **FR-10.1:** Implemented as a separate, CPU-rendered binary (`dexlet-ui`) spawned by the overlay when needed (clicking Dexlet or its tray entry) and already-running instances are reused and re-anchored via IPC.
- **FR-10.2:** Collapsing the popover terminates the `dexlet-ui` process completely, reclaiming 100% of popover memory while `dexlet-overlay` remains resident and continues tracking, running Focus, and drawing the mini-pill.
- **FR-10.3:** **Live Settings:** Saving settings (pet name, fullscreen auto-hide, idle threshold, Pomodoro presets, break nudge, motion style, autostart) applies immediately to the running overlay without a restart; `Motion: Spring / Calm` controls popover motion and `Start with Windows` manages the `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry.

---

## 5. Non-Functional Requirements (NFR)

| ID | Category | Target / Constraint |
| :--- | :--- | :--- |
| **NFR-01** | **Memory Footprint** | `dexlet-overlay` resident working set (RSS) **< 15 MB** during steady-state desktop operation. |
| **NFR-02** | **GPU Usage** | **0% GPU utilization** across all crates (100% CPU rasterization via `tiny-skia` + `softbuffer` + `cpui`). |
| **NFR-03** | **CPU Overhead** | **< 0.5% average CPU** when stationary (dirty-flag/event-driven frame presentation; no 60 FPS busy-looping; springs sleep when settled). |
| **NFR-04** | **Startup Latency** | `dexlet-ui` cold start to first rendered popover frame **< 100 ms**. |
| **NFR-05** | **Privacy & Security** | Zero network/HTTP dependencies; zero keystroke logging; zero screen capture/screenshots; all data stored in `%LOCALAPPDATA%\Dexlet\`. |
| **NFR-06** | **Data Integrity** | SQLite configured in `WAL` mode with `synchronous = NORMAL` and foreign keys enabled; graceful shutdown flushes open sessions and dirty notes. |

---

## 6. Explicit V1 Non-Goals (Out of Scope)

To keep V1 focused and shippable, the following are explicitly excluded:
- Cloud sync, user accounts, authentication, or telemetry.
- WebView2, Electron, Tauri, or GPU-accelerated rendering pipelines (wgpu/OpenGL/DirectX).
- A separate full-size dashboard window, radial wheel, or painted stroke-glyph UI.
- Multi-pet networking, social features, or third-party skin marketplaces.
- macOS and Linux native platform trackers (V1 ships Windows 11 native tracking with a clean `PlatformTracker` trait stub for other OSes).
- AI/LLM chat integration inside the pet.

---

## 7. V1 Release Acceptance Criteria

V1 is considered complete when all of the following are verified on Windows 11:
1. Fresh launch shows Dexlet; clicking it opens the glass onboarding card, and naming the pet persists the profile to SQLite.
2. Dexlet sits above the Windows 11 taskbar, supports drag-and-snap on any monitor, passes clicks outside its silhouette and mini-pill through to underlying windows, and uses `< 15 MB` RAM with `0%` GPU.
3. Clicking Dexlet opens the attached glass popover above it (or below when near the top edge); tabs switch in place; `Esc`, clicking the pet again, Close, or clicking outside collapses it cleanly to `0 MB` popover memory, while Pin keeps it open.
4. Starting Focus keeps the timer running after the popover closes, shows the live mini-pill with ring + `MM:SS`, and clicking it reopens Focus on the exact remaining time.
5. Checking off a To-Do in the popover triggers Dexlet's `TaskComplete` expression in real time via local IPC.
6. Leaving the PC idle for `> 180 s` pauses screen-time logging and transitions Dexlet into `Drowsy` / `Sleep`; Dexlet's own windows never appear in Stats and Antigravity IDE counts as coding.
