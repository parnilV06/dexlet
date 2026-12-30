# V1 Product & Behavioral Specifications — Dexlet

* **Document Version:** 1.2.0
* **Status:** Source of Truth (Strict V1 Scope Lock)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/LLD.md`, `docs/UI-REDESIGN.md`, `docs/dexlet_v1_implementation_plan.md`

---

## 1. AI Agent Scope Lock (Mandatory Guardrails)

Any AI agent or developer implementing Dexlet V1 **MUST** treat this document as a hard boundary—neither under-delivering required V1 behaviors nor inventing unrequested V2 features.

* **UI Split Rule (Non-Negotiable):** `dexlet-overlay` uses pure CPU `winit` + `softbuffer` + `tiny-skia`; `dexlet-ui` uses **`cpui`** (`0.4.x`) + **`cpui-icons`** (`0.4.x`). Do **NOT** use `eframe`, `egui`, `wgpu`, `glow`, `iced`, WebView, or custom `tiny-skia` stroke-glyph widgets in `dexlet-ui`.
* **DO NOT** add network/HTTP crates, cloud sync, user accounts, telemetry, or AI chat features.
* **DO NOT** introduce WebView2, Electron, Tauri, or GPU rendering (`wgpu`, OpenGL, DirectX).
* **DO NOT** add 3D shading, glossy plastic bevels, bitmap sprite sheets, or limbs (arms/legs) to the mascot.
* **DO NOT** bring back the 6-segment radial wheel, a separate opaque dashboard window, or overlay-drawn onboarding/stroke-glyph text.
* **DO NOT** invent extra tabs, plugins, or themes beyond the locked Aurora palette and Quiet Dark Glass tokens in `docs/UI-REDESIGN.md`.
* **DO** enforce every threshold, timeout, default value, and edge-case rule defined below.

---

## 2. Visual & Rendering Specifications

### 2.1 Locked Aurora Palette
Brand tokens live in `dexlet-core::palette` and all rendering derives from them:
* `MIDNIGHT_ABYSS`: `#061826` — Inner chamfered visor fill, antennae diamond centers, glass base, text on Aurora Mint filled buttons.
* `OCEANIC_SLATE`: `#173247` — Elevated surfaces, secondary vector props (e.g., focus headphones), soft inner layers.
* `AURORA_MINT`: `#2AEAB9` — Outer hexagon body, visor eyes, smile, antennae outline, progress arcs/rings, single primary CTA, active checks.
* `ICE_MINT_MIST`: `#CBEFEB` — Eye square highlights, primary text, hairline rim tint, subtle badges/sparkles.

Popover-specific glass tokens (`GLASS #08131E @ 95 %` so text-heavy apps behind the popover never bleed through, `GLASS_SOFT #0E2130 @ 55 %`, `ROW_TINT #FFFFFF @ 4.5 %`, `ROW_TINT_HOVER #FFFFFF @ 8.5 %`, `RIM #CBEFEB @ 10 %`, `TRACK #FFFFFF @ 8 %`, `MINT #2AEAB9`, `MIST #E6F4F1`, `SLATE_TEXT #8EA3B0`, `MUTED_SLATE #5F7483`, `DANGER #EF6464`) live in `dexlet-ui::theme` and are recorded in `docs/UI-REDESIGN.md`.

### 2.2 Overlay Canvas & Mascot Geometry
* **Canvas Size:** Fixed `240 × 240` logical pixels, scaled dynamically by `window.scale_factor()` for crisp HiDPI rendering.
* **Mascot Dimensions:** `56 × 52` logical pixels, centered horizontally at `(120.0, 188.0)` inside the canvas.
* **Frame Pacing:** Event-driven redraws ONLY. `softbuffer` MUST NOT blit when no visual state has changed.
* **Click-Through Rule:** Transparent pixels (`alpha < 16`, with `3.0` logical px forgiving padding around opaque silhouette) outside the mascot and the visible mini-pill pass mouse events through to underlying desktop windows. Adaptive global cursor polling (`30 ms` inside window bounds, `100 ms` outside) prevents the Win32 `WS_EX_TRANSPARENT` `CursorMoved` deadlock. First click on the mascot, mini-pill, or popover works at 100%, 125%, and 150% DPI.
* **Mini-Pill Rendering:** Seven-segment digits only inside the overlay pill (no stroke-glyph copy); all other product text is shaped by `cpui`.

---

## 3. First-Run Onboarding & Glass Popover Specification

### 3.1 Onboarding
* **Trigger Condition:** `pet_profile` row (`id = 1`) does not exist in `%LOCALAPPDATA%\Dexlet\dexlet.db`.
* **Initial Spawn Position:** Bottom-right quadrant of the primary monitor work area, resting on top of the Windows taskbar with a `24 px` right margin.
* **Prompt UI:** The pet-attached glass popover opens with the onboarding card centered in the panel:
  * Title: `"Name your Dexlet"` (shaped `cpui` typography, not stroke glyphs).
  * Subtitle: `"What should I call your little companion?"`
  * Single-line text input: max length `24` characters, placeholder `"Dex"`, crisp caret/selection/clipboard/IME.
  * Primary button: `"Let's go"` (Aurora Mint with dark text).
  * Hint: `"Up to 24 characters. You can rename later."`
* **Validation & Defaults:** Leading and trailing whitespace is trimmed. If the resulting string is empty, default the name to `"Dex"`.
* **Completion:** Persist `(name, anchor_x, anchor_y, created_at)` to SQLite, dismiss onboarding, play `TaskComplete` for `1800 ms`, and enter `NeutralIdle`.

### 3.2 Pet-Attached Glass Popover
* **Window:** `392 × 552` logical px (`368 × 528` panel + `12 px` shadow margin), radius `20`, borderless, transparent, always-on-top, skip-taskbar, non-resizable.
* **Surface:** one translucent midnight-slate glass island, soft top sheen, one `1 px` ice-mint hairline rim, one soft outer shadow. Rows are flat tonal fills (`ROW_TINT`); no nested teal borders, no competing solid-mint buttons.
* **Placement (`popover_placement`, pure + tested):** use the work area of the monitor containing the pet's center.
  * Horizontal: center over the pet, clamp inside the work area with an `8 px` margin.
  * Vertical: above the pet with a `10 px` gap when it fits; else below with the same gap; else clamp inside the work area.
* **Navigation:** sliding segmented pill with `Stats`, `Focus`, `Tasks`, `Notes`, `Remind` (`Stats` is first and the primary default screen); Settings gear in the header next to Pin and Close (outlined active state when Settings is open). Content height `398` is stable across tabs.
* **Motion:** popover entrance uses the pure spring (`k = 420`, `c = 34`) stepped at `16 ms`; exit collapses and quits within `220 ms`; `Motion: Calm` in Settings snaps immediately and never wakes the fast timer. Only active springs, pending timers/debounces, or input/IPC wake the popover.
* **Dismissal:** `Esc`, Close button, clicking the pet again, and losing window focus (after a `260 ms` opening grace and at least one focus) collapse the popover unless pinned. Clicking the pet again or re-opening mid-fade cancels the close.
* **IPC Sync:** overlay sends `OpenPopover { tab, dx, dy, work_w, work_h }` / `OpenOnboarding { .. }` / `ClosePopover` / `PomodoroSync` / `HotkeyStatus { preset, registered }`; popover sends `PomodoroCommand`, `TriggerReaction`, `SettingsUpdated`, `RemindersUpdated`, `TriggerPreview { preview }`, `ClosePopover`. A closing popover notifies the overlay so the next pet click opens immediately.

---

## 4. Mascot Interaction Specifications

| Input Action | Condition | Exact Behavior |
| :--- | :--- | :--- |
| **Left-Click (Release)** | Pointer moved `<= 4 px` since press | If onboarding is incomplete, opens the glass onboarding popover. Else if the click lands on the live mini-pill, opens the popover on Focus. Else if the popover is open, collapses it. Else opens the popover on **Stats** (and hides the mini-pill while it is open). |
| **Left-Click + Drag** | Pointer moved `> 4 px` while pressed | Moves the overlay window smoothly with the cursor. On release, snaps to the nearest work-area edge within `24 px` of the active monitor and persists `(anchor_x, anchor_y)` to SQLite. An open popover re-anchors. |
| **Double Left-Click** | Two clicks within `350 ms` | Triggers `PetClicked` (`u u` eyes + `#CBEFEB` cheek dashes) for `1200 ms`. |
| **Right-Click** | On mascot silhouette | Opens the popover on Stats. Holding `Shift` toggles the Focus timer (`PomodoroCommand::Toggle`). |
| **Tray** | Menu click | *Open Dexlet* (Stats popover), *Show / Hide Dexlet (active hotkey)*, *Start / Pause Focus* (toggles resident timer even when popover is closed), *Toggle Sleep*, *Reset Position*, *Quit Dexlet*. |
| **Global Hotkey** | `Ctrl+Alt+D` by default (configurable) | If visible, sets `manual_hidden = true`, collapses the popover, and hides the mascot without exiting (tracker, Focus timer, and reminders keep running). If hidden (tucked away or fullscreen-suppressed), shows it on top (`HWND_TOPMOST`) immediately; when suppressed by fullscreen, sets `summoned_over_fullscreen = true`. Exiting fullscreen clears the override. |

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
* **Idle Micro-Expressions & Personality (`PetPersonality`):**
  * `Serious`: every `90–150 s`, calm subset only (visor glint, gentle curious tilt, subtle nod), `0.75×` amplitude, `2.0×` roam multiplier (`Glide` only), passive SFX muted.
  * `Balanced` (default): every `18–35 s`, full 8-expression repertoire (`2.4–3.6 s` readable holds with crisp vector props: music notes, `?`, heart, sparkles, stretch `"O"` yawn, visor sweep, alert look-around, sleepy nod `z`), `1.0×` amplitude, `1.0×` roam multiplier, all 3 signature tricks.
  * `Playful`: every `8–18 s`, weighted toward energetic expressions, `1.25×` amplitude (clamped inside `240×240`), `0.55×` roam multiplier (`5 min` floor), all 3 signature tricks + playful chirp.
  * Normal active typing/mouse work does **not** suppress idle expressions; only sleep, Focus headphones, popover open, toast active, dragging, or roaming pauses them.
* **Signature Roam Tricks (`Glide`, `PeekABoo`, `SkyLoop`):** Configurable `roam_interval_mins` (`10 / 20 / 30 / 60`, default `30`), randomized `0.8×..=1.2×` × personality multiplier, floored at `5 min`. Non-repeating rotation across allowed tricks; explicit previews close the popover/toast first so they run immediately. Same safety guards apply (awake, visible, not fullscreen-suppressed, popover closed, no toast, not in Focus, `idle_roam_enabled == true`, `Spring` motion, never writes saved anchor).
* **Procedural Micro-Sounds:** In-memory `24 kHz` 16-bit mono PCM WAV cues synthesized in `dexlet-overlay/src/sound.rs` (`sound_enabled = true`, `sound_volume = 45` default). Played in the overlay via `PlaySoundW` so closing the popover never clips audio. Passive cues (`Glide`, `PetPlayful`) mute during sleep, hidden, fullscreen, Focus, and `Serious` mode.
* **Natural Blink:** Randomized interval `3000 ms – 5000 ms`; blink squash duration `120 ms`.
* **Cursor Glance:** Clamped to `±3.5 px` horizontal and `±2.0 px` vertical.
* **Autonomous Micro-Animations:** Randomized interval `120 s – 240 s` while active (`SparkPulse`, `CuriousTilt`, `MicroHop`, `LeftRightScan`, `QuickYawn`; `420–900 ms`).
* **Transient Reaction Durations:** `TaskComplete` `1800 ms`; `PetClicked` `1200 ms`; `ReminderPing` `3000 ms`; `SkepticalCheck` `2000 ms` (edge-triggered when switching to a configured distraction app during `Focus`); `OverdueAlert` `2000 ms`.
* **Contextual Triggers:**
  * `CodingMode`: Foreground executable matches configurable dev-tool list (default: `Code.exe`, `devenv.exe`, `WindowsTerminal.exe`, `alacritty.exe`, `wezterm-gui.exe`, `idea64.exe`, `rustrover64.exe`, `antigravity.exe`, `antigravityide.exe`, `zed.exe`, `sublime_text.exe`), matched case-insensitively with optional `.exe`.
  * `DeepFlow`: Active when `completed_focus_blocks >= 2` OR uninterrupted active work `>= 45 min`.
  * `LateNightOwl`: Local wall-clock time `>= 23:30` and `< 04:00` while user is active.

---

## 6. Focus Timer & Mini-Pill Specification

* **Ownership:** `dexlet-overlay` owns `PomodoroEngine`. `dexlet-ui` sends `PomodoroCommand` and mirrors `PomodoroSync { phase, remaining_secs, is_running, completed_blocks }`. Closing the popover never stops a running timer.
* **Default Durations:** Focus = `25 min`, Short Break = `5 min`, Long Break = `15 min` (every `4` completed focus blocks). Presets: `25/5/15`, `45/10/15`, `50/10/20`.
* **Clock Source:** Monotonic `std::time::Instant`.
* **Focus View:** big circular ring gauge (`168 px` diameter, `9 px` stroke) around crisp tabular `MM:SS` with the phase caption, four focus-block dots (filled for the current cycle), one context-aware primary control (`Idle` → `Start Focus`; running → `Pause`; paused → `Resume`), quiet icon-only `Skip` and `Reset` disabled while idle. Never show `Start Focus` and `Pause` side by side.
* **Recent Sessions:** filter out ALL rows with `actual_secs < 10` (completed or aborted) in the UI view without altering stored rows. Distinct icons: `Timer` in Aurora Mint for Focus rows, `Coffee` in slate for Short/Long Break rows; completed rows show a mint check.
* **Sync Cadence:** overlay pushes `PomodoroSync` immediately after opening or a command, then whenever state changes and at most twice a second while the popover is open.
* **Mini-Pill:** visible when a Pomodoro phase is running, the popover is closed, and onboarding is complete. Positioned above the pet (`x=62, y=80, w=116, h=40` logical px): mint progress ring (break: ice-mint) + seven-segment `MM:SS`. While visible it is part of the overlay hit-test region so the first click opens Focus.

---

## 7. Core Utility Specifications (`dexlet-core` + `dexlet-ui`)

### 7.1 Screen Time & Idle Tracker
* **Poll Interval:** `1000 ms` (`1 Hz`).
* **Self-Tracking Exclusion:** `dexlet-overlay.exe`, `dexlet-ui.exe`, `dexlet overlay`, `dexlet ui` (case-insensitive) are ignored by `UsageTracker`, and `daily_usage_summary` post-filters any historical self rows, polishes display names, merges duplicates, and re-sorts.
* **Human Names:** strip `.exe` / `.Root`; union PascalCase (`SnippingTool` → `Snipping Tool`); title-case separators; known map for common Windows/UWP apps (Visual Studio Code, WhatsApp, Snipping Tool, etc.).
* **Idle Cutoff:** Default `180 s` (Settings presets: `2m`, `3m`, `5m`, `10m`). Time after cutoff is never logged.
* **Noise Coalescing:** Foreground app switches lasting `< 3 s` are discarded and not written to SQLite.
* **Stats View:** `Today` / `7 Days` toggle, ring gauge for Coding Share, `Total Active` and `Top App` tiles, slim rounded bars (`6 px`) for Top Applications with clean names, right-aligned tabular durations and percentages, and a clean empty state.

### 7.2 Quick To-Do List
* **Operations:** Create task (`Enter` or mint `+`), `All` / `Active` / `Done` filter, rounded mint checkbox toggle, reorder (`ArrowUp` / `ArrowDown`), delete (`Trash`). Completed titles are muted with strikethrough feel via dimmed text.
* **Reaction Hook:** Toggling incomplete → complete commits to SQLite and dispatches `IpcMessage::TriggerReaction { reaction: PetReaction::TaskComplete }` to `\\.\pipe\dexlet-ipc`.

### 7.3 Scratchpad Notes
* **Behavior:** Clean **List ↔ Editor** workflow over every saved SQLite note. The default `Quick Note` is still created on first use, and all existing notes render in the List (title, one-line snippet, relative updated time: `Just now`, `Today`, `Yesterday`, `2d…6d ago`, short date beyond that, plus a delete icon) with a `+ New note` button.
* **Editor:** Top bar with `‹ Notes (N)` (back to the List, showing the count), `+ New`, and delete. Crisp title input plus a real `cpui` multiline `textarea` with native font shaping, caret, selection, clipboard copy/paste, and IME.
* **Auto-Save:** Debounced `500 ms` after last keystroke; synchronous flush on note switch, back-to-list, tab switch, collapse, and window close. Shows word count and a quiet `Saved` / `Saving...` indicator. The active note is remembered while switching tabs.
* **Delete Fallback:** Deleting the active note selects the first remaining note; deleting the last note clears the selection and returns to an empty List instead of leaving an invalid editor state.

### 7.4 Reminder Scheduler & View
* **Evaluation Interval:** Every `5 s` against `chrono::Local::now()`.
* **Supported Rules:** One-time (`NULL`), `daily`, `weekdays`, and `hourly_interval:<mins>` (existing rows stay compatible; `60` and `120` minute intervals fire every 1 hr / 2 hr; `1` minute is accepted for quick trials).
* **Default Reminders:** On first run and on upgrade from schema v1, `Drink water` (`Water`, `hourly_interval:60`, first fire `+60 min`) and `Take a break` (`Break`, `hourly_interval:60`, first fire `+30 min`) are seeded once via `default_reminders_seeded = 1`; users can edit, disable, or delete them.
* **Reminder Style (`kind`):** `general | water | break` selects the reaction animation (`ReminderPing`, `WaterReminder`, `BreakReminder`). Each row shows a matching style icon (bell / droplet / coffee) and an edit (pencil) button that loads the reminder into the composer (`Save reminder` / `Cancel`).
* **3-Mode Composer:** segmented `In` | `At time` | `Every`:
  * `In`: offset chips `+15m`, `+30m`, `+1h`, `+3h` + repeat `Once` / `Daily` / `Weekdays`.
  * `At time`: exact local clock input accepting 24-hour (`13:00`, `09:30`) and 12-hour (`1:00 PM`, `1:30pm`, `9:05 am`) formats, quick chips `9:00 AM`, `1:00 PM`, `6:00 PM`, and repeat `Once` / `Daily` / `Weekdays`. A time already passed today (or equal to the current minute) schedules for tomorrow.
  * `Every`: preset chips `1m`, `15m`, `30m`, `1h`, `2h` or a custom numeric value with `min` / `hr` (`1–1440` minutes), mapped to `hourly_interval:<mins>`; the first fire happens one interval after creation.
* **Preview & Validation:** a live plain-English line inside the composer (`Today · 1:00 PM · Once`, `Tomorrow · 9:30 AM · Daily`, `Every 1 hr · Next at 4:26 PM`), plus a subtle inline message when the typed time or interval is invalid. The add button is disabled until the title is non-empty and the inputs are valid.
* **Rows:** title, clear next trigger in 12-hour local time (`Today · 3:00 PM`, `Tomorrow · 9:30 AM`, `Dec 20 · 9:15 PM`, `Jan 4, 2027 · 8:05 AM`; raw fallback), humanized repeat badge (`Every 1 hr`, `Daily`, `Weekdays`, `Once`), clean ON/OFF switch (mint ON track with dark thumb, neutral slate OFF), delete icon.
* **Delivery:** Sends `RemindersUpdated`; the overlay reloads reminders live and shows a visible toast pill (`236 × 56` logical px above the mascot, flipping below when near the top of `rcWork`) with real mixed-case system-font text, title + subtitle, and `Done` / `+5m` / `×` buttons. The toast stays `25 s` (paused on hover), queues extra reminders behind a `+N` badge, and never steals focus. The reaction plays behind the toast (`3000 ms`; `WaterReminder` / `BreakReminder` for styled reminders). The legacy `break_nudge_mins` nudge fires only when no enabled `Break` reminder exists, so a custom Break reminder never double-fires.

### 7.5 Settings
Persisted in SQLite `settings` key-value table and applied live via `SettingsUpdated`:
* `idle_threshold_secs`: `"180"` (presets `2m`, `3m`, `5m`, `10m`)
* `pomodoro_focus_mins`: `"25"`, `pomodoro_short_break_mins`: `"5"`, `pomodoro_long_break_mins`: `"15"` (presets `25/5/15`, `45/10/15`, `50/10/20`)
* `hide_in_fullscreen`: `"true"`
* `coding_apps`: `"Code.exe,devenv.exe,WindowsTerminal.exe,alacritty.exe,wezterm-gui.exe,idea64.exe,rustrover64.exe,antigravity.exe,antigravityide.exe,zed.exe,sublime_text.exe"`
* `distraction_apps`: `""`
* `break_nudge_mins`: `"0"` (`Off`, `30m`, `45m`, `60m`)
* `motion_style`: `"spring"` (`Spring` | `Calm`)
* `idle_roam_enabled`: `"true"` (idle Desktop Glide; shown disabled with `Paused in Calm mode` when motion is `Calm`)
* `toggle_hotkey`: `"ctrl+alt+d"` (`ctrl+alt+d`, `ctrl+alt+space`, `alt+shift+d`, `ctrl+shift+x`, `off`)
* `autostart_enabled`: `"false"` (synced with `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` `"Dexlet"`)

**Settings View Layout:** compact single scroll column that fits all rows at default size with no clipped controls: pet name input + save/check button (`Saved` confirmation), Hide in fullscreen switch, Go quiet after, Focus rhythm, Stretch break, Motion, Idle roaming switch, Preview row (`Water`, `Break`, `Glide`) that triggers the matching overlay animation via `TriggerPreview`, Show / hide shortcut preset chips (plus a subtle note when the selected shortcut is already used by another app), Start with Windows switch.

---

## 8. Edge Cases & Platform Resilience

1. **Multi-Monitor Work Areas:** `EnumDisplayMonitors` + `GetMonitorInfoW` enumerate active monitors; dragging, snapping, startup clamping, and popover placement use the work area containing Dexlet. Primary fallback applies if enumeration fails. Live validation on physical multi-monitor/DPI hardware remains a manual checklist item.
2. **Fullscreen Applications:** When `hide_in_fullscreen == true`, hide the overlay only for genuine fullscreen: a foreground window that is not a shell/desktop window (`Shell_TrayWnd`, `Shell_SecondaryTrayWnd`, `Progman`, `WorkerW`), not Dexlet's own process/executables, covers the entire monitor, is not maximized (`IsZoomed`), and has no caption (`WS_CAPTION`) or sizing frame (`WS_THICKFRAME`); exclusive D3D fullscreen (`QUNS_RUNNING_D3D_FULL_SCREEN`) is always accepted once it covers the monitor. Maximized or borderless desktop apps (Chrome, VS Code, Electron/PWA like Gemini, Discord) never hide Dexlet. The hotkey can summon Dexlet over fullscreen (`summoned_over_fullscreen`); leaving fullscreen clears the override.
3. **System Tray Fallback:** Persistent procedural `32×32` Aurora Mint hexagon tray icon (*Open Dexlet*, *Show / Hide Dexlet (active hotkey)*, *Start / Pause Focus*, *Toggle Sleep*, *Reset Position*, *Quit Dexlet*).
4. **Dual-Pipe Single-Instance Lifecycle:** `dexlet-overlay` probes `\\.\pipe\dexlet-ipc` with `WakePet`; `dexlet-ui` binds `\\.\pipe\dexlet-ui-ipc` so `OpenPopover`/`OpenOnboarding`/`ClosePopover`/`PomodoroSync` reach the existing popover without spawning duplicates. Closing the popover terminates it cleanly (`0 MB` residual RAM) and notifies the overlay.
5. **Graceful Shutdown:** Flush active `app_usage_sessions` row on overlay exit and dirty note on popover collapse/close. Overlay shutdown sends `ClosePopover` to the popover first.
