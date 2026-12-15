# V1 Product & Behavioral Specifications — Dexlet

* **Document Version:** 1.0.0
* **Status:** Source of Truth (Strict V1 Scope Lock)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/V1-IMPLEMENTATION.md`

---

## 1. AI Agent Scope Lock (Mandatory Guardrails)

Any AI agent or developer implementing Dexlet V1 **MUST** treat this document as a hard boundary—neither under-delivering required V1 behaviors nor inventing unrequested V2 features.

* **DO NOT** add network/HTTP crates, cloud sync, user accounts, telemetry, or AI chat features.
* **DO NOT** introduce WebView2, Electron, Tauri, or GPU rendering (`wgpu`, OpenGL, DirectX).
* **DO NOT** add 3D shading, glossy plastic bevels, drop-shadow blur passes, bitmap sprite sheets, or limbs (arms/legs) to the mascot.
* **DO NOT** invent extra radial wheel segments, extra dashboard tabs, or unrequested plugins/themes beyond the locked Aurora palette.
* **DO** enforce every threshold, timeout, default value, and edge-case rule defined below.

---

## 2. Visual & Rendering Specifications

### 2.1 Locked Aurora Palette
All rendering in `dexlet-overlay` and `dexlet-ui` MUST use these exact four colors:
* `MIDNIGHT_ABYSS`: `#061826` — Inner chamfered visor fill, antennae diamond centers, deepest UI canvas.
* `OCEANIC_SLATE`: `#173247` — Radial wheel segments, dashboard cards, secondary vector props (e.g., focus headphones).
* `AURORA_MINT`: `#2AEAB9` — Outer hexagon body, visor eyes, smile, antennae outline, primary active accent.
* `ICE_MINT_MIST`: `#CBEFEB` — Eye square highlights, active icons, primary text, subtle badges/sparkles.

### 2.2 Overlay Canvas & Mascot Geometry
* **Canvas Size:** Fixed `240 x 240` logical pixels, scaled dynamically by `window.scale_factor()` for crisp HiDPI rendering.
* **Mascot Dimensions:** `56 x 52` logical pixels, centered horizontally at `(120.0, 186.0)` inside the canvas.
* **Frame Pacing:** Event-driven redraws ONLY. `softbuffer` MUST NOT blit when no visual state has changed.
* **Click-Through Rule:** Transparent pixels (`alpha < 16`) outside the mascot silhouette (and outside the radial wheel when open) MUST pass all mouse events straight through to underlying desktop windows.

---

## 3. First-Run Onboarding Specification

* **Trigger Condition:** `pet_profile` row (`id = 1`) does not exist in `%LOCALAPPDATA%\Dexlet\dexlet.db`.
* **Initial Spawn Position:** Bottom-right quadrant of the primary monitor, resting flush on top of the Windows taskbar with a `24 px` right margin.
* **Prompt UI:** A compact, flat-styled floating card rendered directly above Dexlet with:
  * Label: `"Name your Dexlet:"`
  * Single-line text input: max length `24` characters.
  * Submit action: `Enter` key or Confirm button.
* **Validation & Defaults:** Leading and trailing whitespace is trimmed. If the resulting string is empty, default the name to `"Dex"`.
* **Completion:** Persist `(name, anchor_x, anchor_y, created_at)` to SQLite, dismiss the onboarding card, play `TaskComplete` for `1500 ms`, and enter `NeutralIdle`.

---

## 4. Mascot Interaction Specifications

| Input Action | Condition | Exact Behavior |
| :--- | :--- | :--- |
| **Left-Click (Release)** | Pointer moved `<= 4 px` since press | If `Sleep`, wake to `NeutralIdle`. Otherwise, toggle the 6-segment radial action wheel open/closed. |
| **Left-Click + Drag** | Pointer moved `> 4 px` while pressed | Close radial wheel (if open) and move the overlay window smoothly with the cursor. On release, snap flush to the nearest screen edge or taskbar top border and persist `(anchor_x, anchor_y)` to SQLite. |
| **Double Left-Click** | Two clicks within `350 ms` | Close radial wheel (if open) and trigger `PetClicked` (`u u` eyes + `#CBEFEB` cheek dashes) for `1200 ms`. |
| **Right-Click** | On mascot silhouette | Open native/lightweight context menu: *Open Dashboard*, *Start/Pause Pomodoro*, *Sleep / Wake*, *Quit Dexlet*. |
| **`Esc` Key / Outside Click** | While radial wheel is open | Close the radial wheel immediately and restore click-through outside the mascot. |

---

## 5. Mascot State Machine & Expression Specifications

### 5.1 Priority Order (Highest to Lowest)
1. `RadialMenuOpen` (Alert centered gaze, upright antennae)
2. Transient Reactions (`TaskComplete`, `PetClicked`, `ReminderPing`, `SkepticalCheck`, `OverdueAlert`)
3. `Sleep` (OS idle `>= 600 s` OR manual `Sleep / Hide`)
4. `Drowsy` (OS idle `>= 180 s` and `< 600 s`)
5. Active Pomodoro (`PomodoroFocus`, `DeepFlow`, `BreakHydration`)
6. Contextual Ambient (`CodingMode`, `LateNightOwl`)
7. Baseline (`NeutralIdle` + `NaturalBlink` + `CursorGlance` + Micro-Animations)

### 5.2 Exact Timing & Trigger Thresholds
* **Natural Blink:** Randomized interval `3000 ms – 5000 ms`; blink squash duration `120 ms`.
* **Cursor Glance:** Active when in `NeutralIdle` or `CodingMode`; eyes offset smoothly toward global cursor position, clamped to `±3.5 px` horizontal and `±2.0 px` vertical.
* **Autonomous Micro-Animations:** Randomized interval `120 s – 240 s` while active and not in `Sleep`/`Drowsy`. Randomly selects one of: *Spark Pulse*, *Curious Tilt* (`6°–8°`), *Micro-Hop*, *Left-Right Scan*, *Quick Yawn*, or *Taskbar Peek*.
* **Transient Reaction Durations:**
  * `TaskComplete`: `1800 ms`
  * `PetClicked`: `1200 ms`
  * `ReminderPing`: `2500 ms` (or until dismissed)
  * `SkepticalCheck`: `2000 ms`
  * `OverdueAlert`: `2000 ms`
* **Contextual Triggers:**
  * `CodingMode`: Foreground executable matches configurable dev-tool list (default: `Code.exe`, `devenv.exe`, `WindowsTerminal.exe`, `alacritty.exe`, `wezterm-gui.exe`, `idea64.exe`, `rustrover64.exe`).
  * `DeepFlow`: Active when `completed_focus_blocks >= 2` consecutively OR uninterrupted active work `>= 45 min`.
  * `LateNightOwl`: Local wall-clock time `>= 23:30` and `< 04:00` while user is active.

---

## 6. 6-Segment Radial Action Wheel Specification

* **Geometry:** Centered on mascot `(120.0, 186.0)`, inner deadzone radius `36.0 px`, outer radius `104.0 px`.
* **Visuals:** Translucent `OCEANIC_SLATE` (`#173247`) segments with `1 px` hairline borders. Hovered segment highlights border and icon in `AURORA_MINT` (`#2AEAB9`) / `ICE_MINT_MIST` (`#CBEFEB`).
* **Sector Mapping (Clockwise from 12 o'clock):**
  * `0` (`0°–60°`): **Pomodoro** $\rightarrow$ launches/focuses `dexlet-ui --tab pomodoro`.
  * `1` (`60°–120°`): **To-Do** $\rightarrow$ launches/focuses `dexlet-ui --tab todos`.
  * `2` (`120°–180°`): **Notepad** $\rightarrow$ launches/focuses `dexlet-ui --tab notepad`.
  * `3` (`180°–240°`): **Reminders** $\rightarrow$ launches/focuses `dexlet-ui --tab reminders`.
  * `4` (`240°–300°`): **Sleep / Hide** $\rightarrow$ toggles `PetMood::Sleep` (does NOT spawn `dexlet-ui`).
  * `5` (`300°–360°`): **Screen Time** $\rightarrow$ launches/focuses `dexlet-ui --tab screen_time`.

---

## 7. Core Utility Specifications (`dexlet-core` + `dexlet-ui`)

### 7.1 Screen Time & Idle Tracker
* **Poll Interval:** `1000 ms` (`1 Hz`).
* **Idle Cutoff:** Default `180 s` (configurable in Settings: `60 s – 600 s`). Time after cutoff is never logged.
* **Noise Coalescing:** Foreground app switches lasting `< 3 s` are discarded and not written to SQLite.
* **Checkpoint Interval:** Active sessions are flushed/updated in SQLite every `30 s` and on app switch or shutdown.
* **Dashboard View:** Displays today's total active time (`Xh Ym`), a sorted per-app horizontal bar breakdown, and a 7-day daily summary.

### 7.2 Pomodoro Focus Timer
* **Default Durations:** Focus = `25 min`, Short Break = `5 min`, Long Break = `15 min` (every `4` completed focus blocks).
* **Clock Source:** Monotonic `std::time::Instant` for countdown accuracy across sleep/wake or NTP clock shifts.
* **Controls:** Start, Pause/Resume, Skip Phase, Reset.
* **Sync:** State changes immediately sync between `dexlet-ui` and `dexlet-overlay` via IPC `PomodoroSync`.

### 7.3 Quick To-Do List
* **Operations:** Create task (Enter to add), toggle complete, delete task.
* **Reaction Hook:** Checking a task from incomplete (`0`) to complete (`1`) persists `completed = 1` + `completed_at` to SQLite and dispatches IPC `TriggerReaction(TaskComplete)`.

### 7.4 Scratchpad Notepad
* **Behavior:** Single persistent default note (`Quick Note`) loaded immediately on tab open.
* **Auto-Save:** Debounced `500 ms` after last keystroke; synchronous flush guaranteed on window close.

### 7.5 Reminder Scheduler
* **Evaluation Interval:** Every `5 s` against `chrono::Local::now()`.
* **Supported Rules:** One-time (`NULL`), `daily`, `weekdays`, and `hourly_interval:<mins>`.
* **Delivery:** Fires `ReminderPing` on `dexlet-overlay` and displays a non-focus-stealing alert banner. Never steals keyboard focus from the user's active window.

### 7.6 Settings
Persisted in the SQLite `settings` key-value table with the following V1 keys and defaults:
* `idle_threshold_secs`: `"180"`
* `pomodoro_focus_mins`: `"25"`
* `pomodoro_short_break_mins`: `"5"`
* `pomodoro_long_break_mins`: `"15"`
* `hide_in_fullscreen`: `"true"`
* `coding_apps`: `"Code.exe,devenv.exe,WindowsTerminal.exe,alacritty.exe,wezterm-gui.exe,idea64.exe,rustrover64.exe"`
* `distraction_apps`: `""` (empty by default; triggers `SkepticalCheck` during active Focus if populated)

---

## 8. Edge Cases & Platform Resilience

1. **Multi-Monitor Disconnect:** On startup or monitor change, clamp `(anchor_x, anchor_y)` inside the current virtual desktop bounds so Dexlet is always visible.
2. **Fullscreen Applications:** When `hide_in_fullscreen == true` and a non-shell foreground window covers 100% of Dexlet's monitor, hide the overlay window and suspend animation timers (`0%` CPU) until fullscreen exits.
3. **System Tray Fallback:** Always register a `16x16` Aurora Mint hexagon tray icon so the user can wake, open the dashboard, or quit Dexlet even if hidden or asleep.
4. **Dashboard Process Lifecycle:** Closing `dexlet-ui` MUST terminate the process cleanly (`exit(0)`) so dashboard RAM drops to `0 MB`. Clicking a radial wheel slice while `dexlet-ui` is already running sends IPC `FocusTab` instead of spawning a duplicate window.
5. **Graceful Shutdown:** Intercept `SIGINT`, `SIGTERM`, `WM_CLOSE`, and Tray `Quit` to flush any open `app_usage_sessions` row to SQLite before exiting.