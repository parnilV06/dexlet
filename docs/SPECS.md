# V1 Product & Behavioral Specifications — Dexlet

* **Document Version:** 1.1.0
* **Status:** Source of Truth (Strict V1 Scope Lock)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/dexlet_v1_implementation_plan.md`

---

## 1. AI Agent Scope Lock (Mandatory Guardrails)

Any AI agent or developer implementing Dexlet V1 **MUST** treat this document as a hard boundary—neither under-delivering required V1 behaviors nor inventing unrequested V2 features.

* **UI Split Rule (Non-Negotiable):** `dexlet-overlay` uses pure CPU `winit` + `softbuffer` + `tiny-skia`; `dexlet-ui` uses **`cpui`** (`0.4.x`) + **`cpui-icons`** (`0.4.x`). Do **NOT** use `eframe`, `egui`, `wgpu`, `glow`, `iced`, WebView, or custom `tiny-skia` stroke-glyph widgets in `dexlet-ui`.
* **DO NOT** add network/HTTP crates, cloud sync, user accounts, telemetry, or AI chat features.
* **DO NOT** introduce WebView2, Electron, Tauri, or GPU rendering (`wgpu`, OpenGL, DirectX).
* **DO NOT** add 3D shading, glossy plastic bevels, drop-shadow blur passes, bitmap sprite sheets, or limbs (arms/legs) to the mascot.
* **DO NOT** invent extra radial wheel segments, extra dashboard tabs, or unrequested plugins/themes beyond the locked Aurora palette.
* **DO** enforce every threshold, timeout, default value, and edge-case rule defined below.

---

## 2. Visual & Rendering Specifications

### 2.1 Locked Aurora Palette
All rendering in `dexlet-overlay` and `dexlet-ui` MUST use these exact four colors:
* `MIDNIGHT_ABYSS`: `#061826` — Inner chamfered visor fill, antennae diamond centers, deepest UI canvas, text on Aurora Mint filled buttons.
* `OCEANIC_SLATE`: `#173247` — Radial wheel segments, dashboard cards/sidebar, secondary vector props (e.g., focus headphones).
* `AURORA_MINT`: `#2AEAB9` — Outer hexagon body, visor eyes, smile, antennae outline, primary active accent.
* `ICE_MINT_MIST`: `#CBEFEB` — Eye square highlights, active icons, primary text, subtle badges/sparkles.

### 2.2 Overlay Canvas & Mascot Geometry
* **Canvas Size:** Fixed `240 × 240` logical pixels, scaled dynamically by `window.scale_factor()` for crisp HiDPI rendering.
* **Mascot Dimensions:** `56 × 52` logical pixels, centered horizontally at `(120.0, 188.0)` inside the canvas.
* **Frame Pacing:** Event-driven redraws ONLY. `softbuffer` MUST NOT blit when no visual state has changed.
* **Click-Through Rule:** Transparent pixels (`alpha < 16`, with `3.0` logical px forgiving padding around opaque silhouette) outside the mascot (and outside the open radial wheel / onboarding card) pass mouse events through to underlying desktop windows. Adaptive global cursor polling (`30 ms` inside window bounds, `100 ms` outside) prevents the Win32 `WS_EX_TRANSPARENT` `CursorMoved` deadlock.

---

## 3. First-Run Onboarding Specification

* **Trigger Condition:** `pet_profile` row (`id = 1`) does not exist in `%LOCALAPPDATA%\Dexlet\dexlet.db`.
* **Initial Spawn Position:** Bottom-right quadrant of the primary monitor work area (`SPI_GETWORKAREA`), resting flush on top of the Windows taskbar with a `24 px` right margin.
* **Prompt UI:** A compact, flat-styled floating card rendered directly above Dexlet with:
  * Label: `"NAME YOUR DEXLET:"`
  * Single-line text input: max length `24` characters, blinking cursor.
  * Submit action: `Enter` (or `Escape` commits default `"Dex"` so onboarding can never get stuck).
* **Validation & Defaults:** Leading and trailing whitespace is trimmed. If the resulting string is empty, default the name to `"Dex"`.
* **Completion:** Persist `(name, anchor_x, anchor_y, created_at)` to SQLite, dismiss the onboarding card, play `TaskComplete` for `1800 ms`, and enter `NeutralIdle`.

---

## 4. Mascot Interaction Specifications

| Input Action | Condition | Exact Behavior |
| :--- | :--- | :--- |
| **Left-Click (Release)** | Pointer moved `<= 4 px` since press | Toggles the 6-segment radial action wheel open/closed (or executes the hovered wedge when already open; clicking outside closes it). |
| **Left-Click + Drag** | Pointer moved `> 4 px` while pressed | Closes radial wheel (if open) and moves the overlay window smoothly with the cursor. On release, snaps flush to the nearest work-area edge within `24 px` and persists `(anchor_x, anchor_y)` to SQLite. |
| **Double Left-Click** | Two clicks within `350 ms` | Closes radial wheel (if open) and triggers `PetClicked` (`u u` eyes + `#CBEFEB` cheek dashes) for `1200 ms`. |
| **Right-Click** | On mascot silhouette | Opens/focuses `dexlet-ui` on `Stats` (holding `Shift` toggles Pomodoro instead). |
| **`Esc` Key** | While radial wheel is open / closed | Closes the radial wheel if open; otherwise flushes SQLite and exits cleanly. |

---

## 5. Mascot State Machine & Expression Specifications

### 5.1 Priority Order (Highest to Lowest)
1. Transient Reactions (`PetClicked`, `TaskComplete`, `ReminderPing`, `SkepticalCheck`, `OverdueAlert`)
2. `Sleep` (OS idle `>= 600 s` OR manual `Sleep`)
3. `Drowsy` (OS idle `>= 180 s` and `< 600 s`)
4. Active Pomodoro / Break (`BreakHydration`, `DeepFlow`, `PomodoroFocus`)
5. Contextual Ambient (`CodingMode`, `LateNightOwl`)
6. Baseline (`NeutralIdle` + `NaturalBlink` + `CursorGlance` + Micro-Animations)

### 5.2 Exact Timing & Trigger Thresholds
* **Natural Blink:** Randomized interval `3000 ms – 5000 ms`; blink squash duration `120 ms`.
* **Cursor Glance:** Clamped to `±3.5 px` horizontal and `±2.0 px` vertical.
* **Autonomous Micro-Animations:** Randomized interval `120 s – 240 s` while active (`SparkPulse`, `CuriousTilt`, `MicroHop`, `LeftRightScan`, `QuickYawn`; `420–900 ms`).
* **Transient Reaction Durations:**
  * `TaskComplete`: `1800 ms`
  * `PetClicked`: `1200 ms`
  * `ReminderPing`: `3000 ms`
  * `SkepticalCheck`: `2000 ms` (edge-triggered when switching to a configured distraction app during `Focus`)
  * `OverdueAlert`: `2000 ms`
* **Contextual Triggers:**
  * `CodingMode`: Foreground executable matches configurable dev-tool list (default: `Code.exe`, `devenv.exe`, `WindowsTerminal.exe`, `alacritty.exe`, `wezterm-gui.exe`, `idea64.exe`, `rustrover64.exe`).
  * `DeepFlow`: Active when `completed_focus_blocks >= 2` OR uninterrupted active work `>= 45 min`.
  * `LateNightOwl`: Local wall-clock time `>= 23:30` and `< 04:00` while user is active.

---

## 6. 6-Segment Radial Action Wheel Specification

* **Geometry:** Centered above mascot at `(120.0, 114.0)`, inner dead-zone radius `34.0 px`, outer radius `94.0 px`.
* **Visuals:** `OCEANIC_SLATE` (`#173247`) segments with `1.5 px` `#061826` dividers. Hovered segment highlights border, icon, and label in `AURORA_MINT` (`#2AEAB9`).
* **Sector Mapping (Clockwise from 12 o'clock):**
  * `0` (`0°–60°`): **FOCUS** → `dexlet-ui --tab focus` (alias `pomodoro`).
  * `1` (`60°–120°`): **TASKS** → `dexlet-ui --tab tasks` (alias `todos`).
  * `2` (`120°–180°`): **NOTES** → `dexlet-ui --tab notes` (alias `notepad`).
  * `3` (`180°–240°`): **REMIND** → `dexlet-ui --tab reminders`.
  * `4` (`240°–300°`): **STATS** → `dexlet-ui --tab stats` (alias `screen_time`).
  * `5` (`300°–360°`): **SLEEP** → toggles `PetStateMachine::toggle_manual_sleep()` (does NOT spawn `dexlet-ui`).

---

## 7. Core Utility Specifications (`dexlet-core` + `dexlet-ui`)

### 7.1 Screen Time & Idle Tracker
* **Poll Interval:** `1000 ms` (`1 Hz`).
* **Self-Tracking Exclusion:** `dexlet-overlay.exe` and `dexlet-ui.exe` (case-insensitive) are ignored and never recorded in `app_usage_sessions`.
* **Idle Cutoff:** Default `180 s` (Settings presets: `2m`, `3m`, `5m`, `10m`). Time after cutoff is never logged.
* **Noise Coalescing:** Foreground app switches lasting `< 3 s` are discarded and not written to SQLite.
* **Dashboard View:** `Today` / `7 Days` toggle, 3 KPI cards (`Total Active`, `Top App`, `Coding Share`), scrollable ranked per-app progress-bar breakdown, and clean empty state.

### 7.2 Pomodoro Focus Timer
* **Default Durations:** Focus = `25 min`, Short Break = `5 min`, Long Break = `15 min` (every `4` completed focus blocks). Presets: `25/5/15`, `45/10/15`, `50/10/20`.
* **Clock Source:** Monotonic `std::time::Instant`.
* **Context-Aware Primary Control:** `Idle` → `Start Focus`; running → `Pause`; paused → `Resume`. Never show `Start Focus` and `Pause` side-by-side. `Skip` and `Reset` are secondary actions.
* **Recent Sessions:** Filters out noisy aborted micro-runs (`!completed && actual_secs < 10`) in the UI view.
* **Sync:** State changes emit `IpcMessage::PomodoroSync` (and `TaskComplete` on focus completion) to `\\.\pipe\dexlet-ipc`.

### 7.3 Quick To-Do List
* **Operations:** Create task (`Enter` or `Add`), `All` / `Active` / `Done` filter, toggle complete, reorder (`arrow-up` / `arrow-down`), delete (`trash`).
* **Reaction Hook:** Toggling incomplete → complete commits to SQLite and dispatches `IpcMessage::TriggerReaction { reaction: PetReaction::TaskComplete }` to `\\.\pipe\dexlet-ipc`.

### 7.4 Scratchpad Notes
* **Behavior:** Supports default `Quick Note` plus creating/selecting/renaming/deleting multiple notes.
* **Auto-Save:** Debounced `500 ms` after last keystroke; synchronous flush on note switch, tab switch, and window close.
* **Editor:** Real `cpui` multiline `textarea` with native font shaping, caret, selection, clipboard copy/paste, and IME.

### 7.5 Reminder Scheduler
* **Evaluation Interval:** Every `5 s` against `chrono::Local::now()`.
* **Supported Rules:** One-time (`NULL`), `daily`, `weekdays`, and `hourly_interval:<mins>`.
* **Quick Presets:** `+15m`, `+30m`, `+1h`, `+3h`.
* **Delivery:** Triggers `ReminderPing` (`3000 ms`) on `dexlet-overlay` without stealing focus.

### 7.6 Settings
Persisted in SQLite `settings` key-value table:
* `idle_threshold_secs`: `"180"`
* `pomodoro_focus_mins`: `"25"`
* `pomodoro_short_break_mins`: `"5"`
* `pomodoro_long_break_mins`: `"15"`
* `hide_in_fullscreen`: `"true"`
* `coding_apps`: `"Code.exe,devenv.exe,WindowsTerminal.exe,alacritty.exe,wezterm-gui.exe,idea64.exe,rustrover64.exe"`
* `distraction_apps`: `""`
* `break_nudge_mins`: `"0"` (`Off`, `30m`, `45m`, `60m`)
* `autostart_enabled`: `"false"` (synced with `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` `"Dexlet"`)

---

## 8. Edge Cases & Platform Resilience

1. **Primary Work-Area Clamping:** Saved `(anchor_x, anchor_y)` coordinates are clamped against `SPI_GETWORKAREA` on startup (full multi-monitor `EnumDisplayMonitors` enumeration is still pending).
2. **Fullscreen Applications:** When `hide_in_fullscreen == true` and a non-shell foreground window covers the active monitor, hide the overlay window and pause redraws until fullscreen exits.
3. **System Tray Fallback:** Persistent procedural `32×32` Aurora Mint hexagon tray icon (*Open Dashboard*, *Start / Pause Pomodoro*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet*).
4. **Dual-Pipe Single-Instance Lifecycle:** `dexlet-overlay` probes `\\.\pipe\dexlet-ipc` with `WakePet`; `dexlet-ui` binds `\\.\pipe\dexlet-ui-ipc` so `FocusTab` focuses the existing window without spawning duplicates. Closing `dexlet-ui` terminates it cleanly (`0 MB` residual RAM).
5. **Graceful Shutdown:** Flush active `app_usage_sessions` row on overlay exit and dirty note on dashboard close.
