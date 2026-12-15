# Product Requirements Document (PRD) — Dexlet (V1)

- **Document Version:** 1.0.0
- **Status:** Source of Truth (Locked for V1)
- **Product Name:** Dexlet
- **Primary Target Platform (V1):** Windows 11 (x86_64)
- **Architecture Paradigm:** Local-first, native Rust, 100% CPU-rendered 2D vector UI

---

## 1. Executive Summary

**Dexlet** is a minimalist, local-first desktop companion and personal productivity suite written in Rust. It bridges the gap between ambient desktop pets and high-craft developer utilities (inspired by the flat, OS-native aesthetic of Linear, Raycast, and Apple Dynamic Island).

Unlike Electron/WebView productivity apps that consume hundreds of megabytes of RAM or 3D desktop pets that drain GPU resources and feel like plastic toys, Dexlet runs as a featherweight, CPU-rasterized 2D vector sprite anchored to the user's taskbar. It passively tracks active screen time, reflects the user's work/focus rhythm through expressive states, and expands into a 6-segment radial action wheel for instant access to core daily utilities.

---

## 2. Problem Statement & Target Audience

### 2.1 Target Users
- Developers, students, writers, and knowledge workers who spend extended hours on desktop environments.
- Users who value minimalist, distraction-free, native software with strict privacy guarantees and zero subscription or cloud lock-in.

### 2.2 Core Problems Solved
1. **Context-Switching Friction:** Checking timers, jotting quick notes, or ticking off tasks typically requires switching browser tabs or opening heavy apps.
2. **Resource Bloat:** Modern productivity widgets and desktop companions rely on Chromium/WebView2 or GPU shaders, causing unnecessary RAM and battery drain.
3. **Lack of Ambient Feedback:** Traditional productivity tools are passive until opened; they do not provide peripheral, non-intrusive awareness of focus sessions, long work streaks, or break times.

---

## 3. Product Principles & Brand Identity

All implementation and UI decisions MUST adhere to these locked principles:

1. **OS-Native Flat 2D Vector Aesthetic:** Strictly flat 2D vector geometry. **Zero** 3D shading, glossy plastic bevels, skeuomorphic textures, drop shadows, or limbs (no arms/legs).
2. **Local-First & Zero Telemetry:** 100% of user data resides in a local SQLite database. Zero network requests, zero analytics, zero accounts.
3. **Peripheral, Never Intrusive:** Dexlet must never steal OS keyboard focus during ambient animations, reminders, or state transitions.
4. **Locked Visual Identity (Aurora Palette):**
   - **Aurora Mint (`#2AEAB9`):** Outer flat-bottomed, flat-topped rounded hexagon body, visor eyes, smile, antennae outline, primary accent.
   - **Midnight Abyss (`#061826`):** Inner chamfered hexagonal visor fill, antennae diamond centers, deepest UI canvas.
   - **Oceanic Slate (`#173247`):** Elevated dashboard cards, radial wheel segments, secondary vector props (e.g., focus headphones).
   - **Ice Mint Mist (`#CBEFEB`):** Eye pixel highlights, active icons, primary typography, subtle sparkle/badge accents.

---

## 4. Functional Requirements (V1)

### 4.1 First-Run Onboarding (`FR-01`)
- **FR-01.1:** On initial launch (when no `pet_profile` record exists in SQLite), Dexlet spawns on the bottom-right edge of the primary monitor above the taskbar.
- **FR-01.2:** A compact, flat-styled floating prompt card appears directly above the mascot asking: `"Name your Dexlet:"`.
- **FR-01.3:** Input rules: max 24 characters, leading/trailing whitespace trimmed. Submitting an empty string defaults the name to `"Dex"`.
- **FR-01.4:** Upon submission, the profile is persisted to SQLite, Dexlet plays the `TaskComplete` celebration expression, and normal operation begins.

### 4.2 Desktop Overlay & Mascot Physics (`FR-02`)
- **FR-02.1:** Dexlet renders inside a borderless, transparent, always-on-top overlay window (`dexlet-overlay`).
- **FR-02.2:** **Per-Pixel Click-Through:** Transparent pixels outside the mascot silhouette (and outside the radial wheel when open) MUST pass mouse clicks directly through to underlying desktop windows and icons.
- **FR-02.3:** **Drag & Edge Snapping:** Left-clicking and dragging (`> 4 px` movement threshold) moves Dexlet smoothly. Releasing the mouse snaps Dexlet flush to the nearest screen edge or top border of the Windows taskbar and persists the logical `(anchor_x, anchor_y)` coordinates to SQLite.
- **FR-02.4:** **Multi-Monitor Resilience:** On startup or display-change events, persisted coordinates MUST be clamped within the active virtual desktop bounds so Dexlet is never stranded off-screen.
- **FR-02.5:** **Fullscreen Auto-Hide:** When a foreground application enters exclusive or borderless fullscreen on Dexlet's monitor (e.g., games, videos), Dexlet pauses rendering and hides itself until fullscreen exits (configurable in settings; enabled by default).
- **FR-02.6:** **System Tray Fallback:** A minimal `16x16` Aurora Mint hexagon icon resides in the Windows system tray, providing quick access to *Open Dashboard*, *Wake / Show Dexlet*, *Start/Pause Pomodoro*, and *Quit*.

### 4.3 Reactive State & Expression Engine (`FR-03`)
Dexlet's personality is driven strictly by vector eye/mouth morphs, twin diamond spark antennae angles, and minimal `#CBEFEB` / `#173247` vector props:

- **FR-03.1 (Idle & Ambient Loop):**
  - `NeutralIdle`: Vertical pill eyes with `#CBEFEB` corner pixel highlights, gentle smile, upright antennae, subtle 2 px vertical float.
  - `NaturalBlink`: Randomized every 3–5 seconds (~120 ms vertical eye squash).
  - `CursorGlance`: Eyes and highlights smoothly track toward the user's mouse cursor within screen radius.
  - `Drowsy`: Triggered after 3–5 minutes of zero OS input (half-lidded eyes, drooping antennae).
  - `Sleep`: Triggered after 10+ minutes of OS idle or manual `Sleep / Hide` selection (closed downward-curved eyes, folded antennae, floating `z Z z` glyphs).
- **FR-03.2 (Autonomous Micro-Animations):** Every 2–4 minutes while active, Dexlet may trigger a subtle, non-intrusive animation (*Spark Pulse*, *Curious Tilt*, *Micro-Hop*, *Left-Right Scan*, *Quick Yawn*, or *Taskbar Peek*).
- **FR-03.3 (Event-Driven Reactions):**
  - `TaskComplete`: Upward-arched `^ ^` eyes, open grin, perked antennae with extra `#CBEFEB` sparkles (triggered when a To-Do is checked off or a Pomodoro block finishes).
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

### 4.4 6-Segment Radial Action Wheel (`FR-04`)
- **FR-04.1:** A single left-click (without drag) on Dexlet toggles the 6-segment radial action wheel open or closed around the mascot.
- **FR-04.2:** The six segments map clockwise from the top-right to:
  1. **Pomodoro** (Focus timer controls)
  2. **To-Do** (Quick task list)
  3. **Notepad** (Auto-saved scratchpad)
  4. **Reminders** (Scheduled alerts & nudges)
  5. **Sleep / Hide** (Puts Dexlet into sleep mode or minimizes to tray)
  6. **Screen Time** (Daily app usage analytics)
- **FR-04.3:** Hovering a segment highlights its border/icon in `#2AEAB9` / `#CBEFEB`. Clicking a utility segment opens `dexlet-ui` directly to that tab (or focuses the existing dashboard window and switches tabs via IPC). Clicking outside the wheel or pressing `Esc` closes it.

### 4.5 Local Screen-Time & Idle Tracker (`FR-05`)
- **FR-05.1:** Polls the foreground Windows executable name and display name at `1 Hz` (`1000 ms`).
- **FR-05.2:** Queries OS hardware idle time (`GetLastInputInfo`). When idle time exceeds the configurable threshold (default `180 seconds`), active tracking pauses and the current session closes so AFK time is never counted.
- **FR-05.3:** **Noise Coalescing:** Rapid window switches lasting `< 3 seconds` are discarded/coalesced to prevent database churn.
- **FR-05.4:** Persists aggregated usage sessions to SQLite WAL (`app_usage_sessions`) and exposes daily totals and per-app breakdowns in the dashboard.

### 4.6 Pomodoro Focus Timer (`FR-06`)
- **FR-06.1:** Supports `Focus` (default `25 min`), `Short Break` (default `5 min`), and `Long Break` (default `15 min`, triggered every 4 focus blocks). All durations are user-configurable.
- **FR-06.2:** Uses monotonic clock deltas (`Instant`) so system clock adjustments or sleep/wake cycles do not corrupt timer state.
- **FR-06.3:** Live state syncs between `dexlet-overlay` and `dexlet-ui`: starting a focus block immediately switches Dexlet to `PomodoroFocus`; completing it logs the session to SQLite and triggers `TaskComplete`.

### 4.7 Quick To-Do List (`FR-07`)
- **FR-07.1:** Users can create, edit, reorder, complete, and delete local tasks.
- **FR-07.2:** Checking off a task commits `completed = 1` with a timestamp to SQLite and sends an IPC event to `dexlet-overlay` to immediately play the `TaskComplete` celebration animation.

### 4.8 Scratchpad Notepad (`FR-08`)
- **FR-08.1:** Provides a fast, plain-text / Markdown-friendly scratchpad inside the dashboard.
- **FR-08.2:** Changes auto-save to SQLite with a short debounce (`500 ms`) so no notes are lost when the dashboard window is closed.

### 4.9 Local Reminder Scheduler (`FR-09`)
- **FR-09.1:** Supports one-time scheduled reminders and recurring rules (`daily`, `weekdays`, or `hourly_interval:<mins>` for hydration/stretch nudges).
- **FR-09.2:** Evaluated every `5 seconds` against local wall-clock time. Firing a reminder triggers `ReminderPing` on the mascot and displays a non-focus-stealing visual banner/notification.

### 4.10 On-Demand Productivity Dashboard (`FR-10`)
- **FR-10.1:** Implemented as a separate, CPU-rendered binary (`dexlet-ui`) spawned only when the user opens a utility from the radial wheel or system tray.
- **FR-10.2:** Closing the dashboard window terminates the `dexlet-ui` process completely, reclaiming 100% of dashboard memory while `dexlet-overlay` remains resident.

---

## 5. Non-Functional Requirements (NFR)

| ID | Category | Target / Constraint |
| :--- | :--- | :--- |
| **NFR-01** | **Memory Footprint** | `dexlet-overlay` resident working set (RSS) **< 15 MB** during steady-state desktop operation. |
| **NFR-02** | **GPU Usage** | **0% GPU utilization** across all crates (100% CPU rasterization via `tiny-skia` + `softbuffer` + `cpui`). |
| **NFR-03** | **CPU Overhead** | **< 0.5% average CPU** when stationary (dirty-rect / event-driven frame presentation; no 60 FPS busy-looping). |
| **NFR-04** | **Startup Latency** | `dexlet-ui` cold start from radial wheel click to first rendered frame **< 100 ms**. |
| **NFR-05** | **Privacy & Security** | Zero network/HTTP dependencies; zero keystroke logging; zero screen capture/screenshots; all data stored in `%LOCALAPPDATA%\Dexlet\`. |
| **NFR-06** | **Data Integrity** | SQLite configured in `WAL` mode with `synchronous = NORMAL` and foreign keys enabled; graceful shutdown flushes open sessions on `SIGINT`/`SIGTERM`/`WM_CLOSE`. |

---

## 6. Explicit V1 Non-Goals (Out of Scope)

To keep V1 focused and shippable, the following are explicitly excluded:
- Cloud sync, user accounts, authentication, or telemetry.
- WebView2, Electron, Tauri, or GPU-accelerated rendering pipelines (wgpu/OpenGL/DirectX).
- Multi-pet networking, social features, or third-party skin marketplaces (internal rendering traits will remain extensible for V2).
- macOS and Linux native platform trackers (V1 ships Windows 11 native tracking with a clean `PlatformTracker` trait stub for other OSes).
- AI/LLM chat integration inside the pet.

---

## 7. V1 Release Acceptance Criteria

V1 is considered complete when all of the following are verified on Windows 11:
1. Fresh launch triggers the `"Name your Dexlet:"` onboarding flow and persists the profile to SQLite.
2. Dexlet sits flush on the Windows 11 taskbar, supports drag-and-snap, passes clicks outside its vector silhouette through to underlying windows, and uses `< 15 MB` RAM with `0%` GPU.
3. All 6 radial wheel segments respond to hover/click and launch/focus the corresponding `dexlet-ui` tab in `< 100 ms`.
4. Closing `dexlet-ui` terminates its process cleanly (`0 MB` residual RAM) while `dexlet-overlay` continues tracking screen time and running timers.
5. Checking off a To-Do in `dexlet-ui` triggers Dexlet's `TaskComplete` expression on `dexlet-overlay` in real time via local IPC.
6. Leaving the PC idle for `> 180 s` pauses screen-time logging and transitions Dexlet into `Drowsy` / `Sleep`.