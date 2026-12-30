# Low-Level Design (LLD) — Dexlet (V1)

* **Document Version:** 1.2.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/SPECS.md`, `docs/UI-REDESIGN.md`, `docs/dexlet_v1_implementation_plan.md`

---

## 1. Cargo Workspace & Actual Module Tree (`src/`)

All Rust source code lives under `src/`. The workspace uses `resolver = "2"` and enforces strict unidirectional dependencies (`dexlet-overlay -> dexlet-core`, `dexlet-ui -> dexlet-core`).

**Non-Negotiable UI Split Rule:** `dexlet-overlay` uses pure CPU `winit` + `softbuffer` + `tiny-skia`; `dexlet-ui` uses **`cpui` + `cpui-icons`** (zero GPU backends, zero custom `tiny-skia` stroke-glyph fallback).

```text
src/
├── Cargo.toml                              # Workspace manifest & shared deps
└── crates/
    ├── dexlet-core/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs                      # Public re-exports
    │       ├── error.rs                    # CoreError (thiserror) & CoreResult
    │       ├── palette.rs                  # Locked Aurora RGBA/Hex constants
    │       ├── models.rs                   # Domain DTOs (DashboardTab, PomodoroCommand, PetReaction, ToggleHotkey, ...)
    │       ├── db/
    │       │   ├── mod.rs                  # Storage (WAL init, migrations & typed CRUD)
    │       │   └── schema.sql              # Idempotent V1 DDL (7 tables)
    │       ├── platform/
    │       │   ├── mod.rs                  # PlatformTracker trait, ActiveWindowInfo, FullscreenWindowInfo/is_true_fullscreen, human_display_name
    │       │   ├── win32.rs                # #[cfg(windows)] Win32 API implementation
    │       │   └── stub.rs                 # #[cfg(not(windows))] safe fallback stub
    │       ├── tracker.rs                  # UsageTracker (idle cutoff, <3s coalescing, coding apps, self-exclusion)
    │       ├── pomodoro.rs                 # PomodoroEngine (monotonic Instant state machine)
    │       ├── reminders.rs                # ReminderScheduler (recurrence & break nudge)
    │       └── ipc.rs                      # Dual-pipe NDJSON protocol (DEFAULT_PIPE_NAME, UI_PIPE_NAME)
    │
    ├── dexlet-overlay/
    │   ├── Cargo.toml
    │   ├── build.rs                        # Procedural multi-res .ico (16/32/48/256) + winresource
    │   └── src/
    │       ├── main.rs                     # GUI subsystem, WakePet guard, winit<UserEvent> loop, hit-test poll, timer, popover launch
    │       ├── window.rs                   # Transparent 240x240 window, monitor work areas, popover placement, force_always_on_top
    │       ├── hotkey.rs                   # Global RegisterHotKey thread (WM_HOTKEY -> EventLoopProxy<UserEvent>)
    │       ├── visibility.rs               # VisibilityState (manual hide, fullscreen suppression, summon override)
    │       ├── drag.rs                     # Click/double-click/drag controller & 24px edge snap
    │       ├── hit_test.rs                 # AlphaHitMask (forgiving padding), mini-pill hit & local logical cursor
    │       ├── pet.rs                      # PetStateMachine (moods, blink, 8 micro-actions, reactions, priority)
    │       ├── toast.rs                    # ToastState queue (25 s dwell, hover pause, +5 min snooze, +N badge)
    │       ├── roam.rs                     # RoamState signature tricks (Glide, PeekABoo, SkyLoop), cadence/personality scaling, guards/cancel
    │       ├── sound.rs                    # Pure-Rust 24 kHz PCM WAV synth (8 cues) + heap-retained PlaySoundW async playback
    │       ├── tray.rs                     # Procedural 32x32 RGBA tray icon & menu actions
    │       └── render/
    │           ├── mod.rs                  # OverlayRenderer (dirty-flag pixmap -> softbuffer, mascot + pill + toast)
    │           ├── mascot.rs               # Hexagon body, visor, spark antennae & MascotPose
    │           ├── expressions.rs          # Eye/mouth morphs, brows, contextual props, micro-action overlays
    │           ├── text.rs                 # TextEngine using pure-CPU ab_glyph with Segoe UI from %WINDIR%\Fonts
    │           ├── toast.rs                # Toast pill geometry, hit rects & tiny-skia card/buttons/sparkle
    │           └── pill.rs                 # Live Focus mini-pill (ring gauge + 7-segment MM:SS) + pill hit rect
    │
    └── dexlet-ui/
        ├── Cargo.toml                      # cpui 0.4.0 + cpui-icons 0.4.0 (zero GPU)
        ├── build.rs                        # Procedural multi-res .ico (16/32/48/256) + winresource
        └── src/
            ├── main.rs                     # GUI subsystem, CLI parsing & cpui::run entry point
            ├── app.rs                      # DashboardApp (cpui::App, popover shell, IPC/Waker, springs, autosave, onboarding)
            ├── spring.rs                   # Interruptible damped spring + MotionStyle::{Spring, Calm}
            ├── autostart.rs                # HKCU Run registry toggle for sibling dexlet-overlay.exe
            ├── theme.rs                    # Quiet Dark Glass cpui Theme, formatting & filter helpers
            └── views/
                ├── mod.rs                  # row_style, section_label, ring_gauge, slim_bar, dot, CONTENT_HEIGHT
                ├── focus.rs                # Focus Timer (ring gauge, CTA, filtered recent sessions)
                ├── tasks.rs                # To-Dos (input, filters, checkboxes, icon buttons)
                ├── notes.rs                # Notes (List <-> Editor, relative times, snippets, cpui textarea, word count)
                ├── reminders.rs            # Reminders (In | At time | Every composer, style selector, edit/save, live preview, 12h labels, switches)
                ├── stats.rs                # Screen Time (range toggle, ring gauge, tiles, slim bars)
                └── settings.rs             # Pet identity, switches, segmented presets, idle roaming, previews, autostart
```

---

## 2. Database Schema & Persistence Layer (`dexlet-core::db`)

### 2.1 SQLite DDL (`src/crates/dexlet-core/src/db/schema.sql`)

Pragmas (`busy_timeout = 3000`, `journal_mode = WAL`, `synchronous = NORMAL`, `foreign_keys = ON`) are applied outside the migration transaction on every open; DDL runs inside a transaction when `PRAGMA user_version < 1`. `SCHEMA_VERSION = 2` adds `reminders.kind` via `PRAGMA table_info` + `ALTER TABLE` when missing, then seeds the default Water/Break reminders once (`default_reminders_seeded = 1`).

Tables:
* `pet_profile` (`id = 1` CHECK, `name`, `anchor_x`, `anchor_y`, `created_at`) — onboarding is complete when row `id = 1` exists.
* `settings` (`key PRIMARY KEY`, `value`)
* `app_usage_sessions` (`id`, `app_exe`, `app_display_name`, `started_at`, `ended_at`, `duration_secs`) + `idx_usage_started_at`
* `pomodoro_sessions` (`id`, `phase`, `planned_secs`, `actual_secs`, `completed`, `started_at`, `ended_at`)
* `todos` (`id`, `title`, `completed`, `sort_order`, `created_at`, `completed_at`)
* `notes` (`id`, `title`, `content`, `updated_at`)
* `reminders` (`id`, `title`, `trigger_at`, `repeat_rule`, `enabled`, `last_fired_at`, `kind` `general|water|break`)

### 2.2 Storage Methods (`src/crates/dexlet-core/src/db/mod.rs`)
* Openers: `Storage::open`, `Storage::open_in_memory`, `Storage::default_db_path`, `Storage::open_default`, `migrate`.
* Pet Profile: `get_pet_profile`, `upsert_pet_profile` (trims, clamps to 24 chars, defaults empty to `"Dex"`), `update_pet_anchor`.
* Settings: `get_setting`, `set_setting`, `load_app_settings`, `save_app_settings`, `load_toggle_hotkey`, `save_toggle_hotkey`, plus `ToggleHotkey::{ALL, as_setting, from_setting, label, is_off}` (`ctrl+alt+d`, `ctrl+alt+space`, `alt+shift+d`, `ctrl+shift+x`, `off`).
* Screen Time: `insert_or_extend_usage_session`, `daily_usage_summary` (post-filters Dexlet self rows, polishes names via `human_display_name`, merges duplicates, re-sorts).
* Pomodoro: `insert_pomodoro_session`, `complete_pomodoro_session`, `recent_pomodoro_sessions`.
* To-Dos: `list_todos`, `add_todo`, `toggle_todo`, `delete_todo`, `reorder_todos`.
* Notes: `get_or_create_default_note`, `list_notes`, `create_note`, `rename_note`, `save_note`, `delete_note`.
* Reminders: `list_reminders`, `add_reminder` (General), `add_reminder_with_kind`, `update_reminder(id, title, trigger_at, repeat_rule, kind)` (clears `last_fired_at`), `toggle_reminder`, `delete_reminder`, `mark_reminder_fired`, `seed_default_reminders`.

---

## 3. Core Domain Engines (`dexlet-core`)

### 3.1 Platform Abstraction (`dexlet-core::platform`)
* `ActiveWindowInfo { exe_name, display_name }`
* `PlatformTracker`: `active_window()`, `idle_duration()`, `cursor_position()`, `is_foreground_fullscreen()`
* `NotificationState { D3dFullScreen, Busy, Other }` + `FullscreenWindowInfo { class_name, exe_name, is_own_process, is_zoomed, has_caption, has_thick_frame, covers_full_monitor, notification_state }` + `is_true_fullscreen(&info)` + `is_shell_class(name)` — pure classifier shared by Win32 probing and tests. Rejects shell windows (`Shell_TrayWnd`, `Shell_SecondaryTrayWnd`, `Progman`, `WorkerW`) and Dexlet's own windows; requires full-monitor coverage; rejects `IsZoomed`, `WS_CAPTION`, and `WS_THICKFRAME`; accepts `QUNS_RUNNING_D3D_FULL_SCREEN` once covering the monitor and borderless full-monitor (`QUNS_BUSY` / F11 / video) windows that pass the style checks.
* `default_platform_tracker() -> Box<dyn PlatformTracker>`
* `human_display_name(exe_name) -> String`: strips `.exe` / `.Root`, maps known Windows/UWP names, unions PascalCase, title-cases separators, falls back to the raw stem.

### 3.2 Usage Tracker (`dexlet-core::tracker`)
* **Constants:** `MIN_SESSION_SECS = 3`, `DEEP_SLEEP_IDLE_SECS = 600`, `EXCLUDED_SELF_EXES = ["dexlet-overlay.exe", "dexlet-ui.exe"]`.
* **Self-Tracking Exclusion:** Any foreground window matching `is_excluded_self_executable` / `is_excluded_self_identity` (case-insensitive, also `dexlet overlay` / `dexlet ui` window names) flushes the previous session and records no usage row.
* **Coding Detection:** `is_coding_executable` matches normalized executable names tolerantly (case-insensitive, `.exe` optional) against configured `coding_apps`; defaults include `Code.exe`, `devenv.exe`, `WindowsTerminal.exe`, `alacritty.exe`, `wezterm-gui.exe`, `idea64.exe`, `rustrover64.exe`, `antigravity.exe`, `antigravityide.exe`, `zed.exe`, `sublime_text.exe`.
* **Idle Cutoff:** When `idle_duration >= settings.idle_threshold_secs`, flushes active session and returns `is_idle = true` (and `is_deep_sleep = true` at `>= 600 s`).
* **Short-Switch Coalescing:** Switches lasting `< 3 s` are discarded without writing to SQLite.

### 3.3 Pomodoro Engine (`dexlet-core::pomodoro`)
* `PomodoroPhase`: `Idle` (`#[default]`), `Focus`, `ShortBreak`, `LongBreak`.
* `PomodoroEvent`: `PhaseCompleted { completed_phase, next_phase }`.
* Monotonic `std::time::Instant` countdown with `start_focus`, `pause`, `resume`, `reset`, `skip_phase`, `tick`, `tick_at`, plus `phase()`, `remaining()`, `is_running()`, `progress()`, `completed_focus_blocks()`. Every 4th completed focus block triggers `LongBreak`.

### 3.4 Reminder Scheduler (`dexlet-core::reminders`)
* `evaluate_due(now, storage)` handles one-time (`None`), `daily`, `weekdays`, and `hourly_interval:<mins>` (including `1`, `60`, and `120` minute intervals; after firing, the next trigger is `now + mins`).
* `should_trigger_break_nudge(continuous_active_secs, settings)` evaluates continuous active work streaks; `should_trigger_break_nudge_mins(continuous_active_secs, interval_mins)` is the explicit interval form. The overlay fires the legacy nudge only when no enabled `Break` reminder exists and `break_nudge_mins > 0`; enabling a Break reminder retires the nudge and resets the streak.

---

## 4. Dual-Pipe IPC Protocol Specification (`dexlet-core::ipc`)

* **Overlay Pipe (`DEFAULT_PIPE_NAME`):** `\\.\pipe\dexlet-ipc` (Unix: `/tmp/dexlet-ipc.sock`).
* **Popover Pipe (`UI_PIPE_NAME`):** `\\.\pipe\dexlet-ui-ipc` (Unix: `/tmp/dexlet-ui-ipc.sock`).
* **Encoding:** Newline-delimited JSON (`NDJSON`), UTF-8, max payload `16,384` bytes, Windows `ERROR_PIPE_BUSY` wait capped at `250 ms`.

```rust
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum IpcMessage {
    FocusTab { tab: DashboardTab },
    TriggerReaction { reaction: PetReaction },
    OpenPopover { tab: DashboardTab, dx: f32, dy: f32, work_w: f32, work_h: f32 },
    ClosePopover,
    OpenOnboarding { dx: f32, dy: f32, work_w: f32, work_h: f32 },
    SettingsUpdated,
    RemindersUpdated,
    TriggerPreview { preview: PreviewKind }, // Water | Break | Glide | Peek | Loop
    PlaySound { cue: SoundCue },             // TaskComplete | NoteAdded | Reminder* | Glide | FocusComplete | PetPlayful
    TogglePomodoro,
    PomodoroCommand { command: PomodoroCommand }, // Start | Pause | Resume | Skip | Reset | Toggle
    PomodoroSync { phase: PomodoroPhase, remaining_secs: u64, is_running: bool, completed_blocks: u32 },
    HotkeyStatus { preset: ToggleHotkey, registered: bool },
    WakePet,
    Ping,
}
```

Ownership of each pipe:
* Overlay (`DEFAULT_PIPE_NAME`) receives `TriggerReaction`, `PomodoroCommand`, `SettingsUpdated`, `RemindersUpdated`, `TriggerPreview`, `ClosePopover`, `WakePet`, `Ping`, and legacy `FocusTab`; `RemindersUpdated` reloads reminders live from SQLite. It sends `PomodoroSync` to `UI_PIPE_NAME` (immediately after opening/a command, then at most twice a second while open and changed) and `HotkeyStatus { preset, registered }` when the popover opens and whenever the shortcut changes.
* Popover (`UI_PIPE_NAME`) receives `OpenPopover`, `OpenOnboarding`, `ClosePopover`, `FocusTab`, `PomodoroSync`, `TogglePomodoro`, `HotkeyStatus`. It sends `PomodoroCommand`, `TriggerReaction`, `SettingsUpdated`, `RemindersUpdated`, `TriggerPreview`, and `ClosePopover` to `DEFAULT_PIPE_NAME`.

---

## 5. Overlay Rendering, Hit-Testing & Popover Anchoring (`dexlet-overlay`)

* **Logical Canvas:** `240 × 240` logical px scaled by `window.scale_factor()`. While a reminder toast is visible, the window grows to `240 × 280` via `request_inner_size`, keeping the outer top-left and the mascot anchor fixed; it shrinks back when the toast closes.
* **Reminder Toast (`toast.rs`, `render/toast.rs`, `render/text.rs`):** `ToastState` holds one active item plus a FIFO queue and in-memory snoozes (`+5 min`). Dwell is `25 s`, paused while hovered or while the overlay is hidden/fullscreen-suppressed. `TextEngine` loads `%WINDIR%\Fonts\segoeui.ttf` / `segoeuib.ttf` through pure-CPU `ab_glyph` (graceful no-op if missing) so titles render as crisp anti-aliased mixed-case text. Card is `236 × 56` at `x = 2`, `y = 80` (above) or `y = 222` (below); `window::toast_placement` flips it below near the top of `rcWork`. Hit testing uses the active canvas size plus `toast_contains`; `Done`, `+5m`, and `×` consume the first click at 100/125/150 % DPI, and all other toast pixels stay click-through.
* **Idle Micro-Actions & Desktop Glide:** `PetStateMachine` schedules bounded micro-actions every `25–55 s` while awake/idle. `RoamState` schedules a lap every `1800–3600 s`; `lap_frame` is clamped to `rcWork`, guards live in `RoamGuards`, and cancellation (`RoamCancel::{SnapHome, GlideHome}`) returns to the saved anchor over `200 ms` without writing SQLite. The overlay snaps home on click, popover open, hide, focus, fullscreen, or sleep, and clears the roam trip before any anchor save.
* **Mascot Anchor:** `(120.0, 188.0)`, body footprint `56 × 52` logical px.
* **Live Focus Mini-Pill (`render/pill.rs`):** Capsule at `x = 62`, `y = 80`, `w = 116`, `h = 40` logical px, drawn when the Focus timer is running, the popover is closed, and onboarding is done. Ring gauge centered at `(PILL_X + 35.5, 100)`, radius `11`, stroke `3`, start angle `-π/2`; seven-segment `MM:SS` starts at `x = PILL_X + 54.5` with 5.6 × 9.6 px digits and 2.4 px gaps. Mint on focus, ice-mint/mist on breaks. `PillState` carries `visible`, `progress`, `remaining_secs`, `is_break`.
* **Multi-Monitor Work Areas (`window.rs`):** `enumerate_work_areas()` uses `EnumDisplayMonitors` + `GetMonitorInfoW` (`rcWork` in physical px); `work_area_for_point(point)` selects the monitor containing the point and falls back to primary. `popover_placement(pet_rect, work_area)` returns `(dx, dy)` logical offsets from the work-area origin: horizontally centred over the pet and clamped with an `8 px` margin; vertically above the pet with a `10 px` gap when it fits, else below with the same gap, else clamped.
* **Constants:** `POPOVER_WINDOW_W = 392`, `POPOVER_WINDOW_H = 552`, `POPOVER_PET_GAP = 10`, `POPOVER_WORK_MARGIN = 8`.
* **Hit-Testing (`WS_EX_TRANSPARENT` Fix):** `screen_cursor_to_local_logical(cursor_screen, inner_position, scale_factor)` is polled every `30 ms` inside window bounds (`100 ms` outside) so `set_cursor_hittest(true)` always recovers cleanly after click-through. `AlphaHitMask::is_hit_forgiving` adds `3.0` logical px padding around opaque pixels (`alpha >= 16`). `should_hit_logical` also accepts the drag/click rect and the visible mini-pill hit rect.
* **Visibility State Machine (`visibility.rs`):** `VisibilityState { manual_hidden, summoned_over_fullscreen, fullscreen_detected }`; `is_visible() = !manual_hidden && (!fullscreen_detected || summoned_over_fullscreen)`. `update_fullscreen(detected)` clears `summoned_over_fullscreen` when fullscreen ends. `toggle()` hides a visible overlay (`manual_hidden = true`, popover collapsed, engines still running) or shows a hidden one (`manual_hidden = false`, `summoned_over_fullscreen = fullscreen_detected`).
* **Fullscreen Engine Tick:** `should_hide = settings.hide_in_fullscreen && status.is_fullscreen` feeds `visibility.update_fullscreen(should_hide)`; the overlay window is shown/hidden through `apply_visibility`, which also closes the popover whenever Dexlet hides.
* **Always-on-Top Keep-Alive (`window::force_always_on_top`):** while visible, calls `SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)` so other apps cannot push Dexlet behind normal windows without stealing focus.
* **Global Hotkey (`hotkey.rs`):** `HotkeyService::start(preset, on_toggle)` spawns a dedicated thread that calls `RegisterHotKey(NULL, 0x0DE1, mods, vk)`, forces the thread message queue with `PeekMessageW`, and pumps `GetMessageW` until `WM_QUIT`, forwarding `WM_HOTKEY` to the `winit` `EventLoopProxy<UserEvent::ToggleHotkey>`. `stop()` posts `WM_QUIT` and joins; the thread calls `UnregisterHotKey`. Registration failure returns `registered() == false` without panicking. Presets map to `MOD_CONTROL|MOD_ALT + VK_D` (`Ctrl+Alt+D`), `Ctrl+Alt+Space`, `Alt+Shift+D`, `Ctrl+Shift+X`, and `Off` (no thread).
* **Single-Instance Guard:** Probes `DEFAULT_PIPE_NAME` with `IpcMessage::WakePet` on launch and exits with `ExitCode::SUCCESS` if reachable.

---

## 6. Pet-Attached Glass Popover (`dexlet-ui` on `cpui`)

* **Framework:** `cpui 0.4.0` + `cpui-icons 0.4.0` (100% CPU, zero GPU context, native font shaping, selection, clipboard, IME, per-pixel alpha layered window).
* **Window:** `Options` with `size(392, 552)`, `resizable(false)`, `decorations(false)`, `transparent(true)`, `always_on_top(true)`, `skip_taskbar(true)`, `focused(true)`; visible panel `368 × 528` with `12 px` shadow margin, radius `20`.
* **CLI Contract:** `dexlet-ui [--tab <stats|focus|tasks|notes|reminders|settings>] [--onboarding] [--start-focus] [--dx <f32> --dy <f32> --work-w <f32> --work-h <f32>]` (also accepts legacy aliases `screen_time`, `pomodoro`, `todos`, `notepad`; defaults to `stats`).
* **Theme:** Quiet Dark Glass (`GLASS = #08131E @ 95 %` for crisp readability over text-heavy apps, `GLASS_SOFT = #0E2130 @ 55 %`, `ROW_TINT = #FFFFFF @ 4.5 %`, `ROW_TINT_HOVER = #FFFFFF @ 8.5 %`, `RIM = #CBEFEB @ 10 %`, `MINT = #2AEAB9`, `MIST = #E6F4F1`, `SLATE_TEXT = #8EA3B0`, `MUTED_SLATE = #5F7483`, `TRACK = #FFFFFF @ 8 %`, `DANGER = #EF6464`). Disabled `+` buttons in Tasks and Reminders use the neutral secondary fill instead of dim mint. See `docs/UI-REDESIGN.md`.
* **Shell:** fixed panel height (content height `398`); top sheen, header (pet name + status, Settings gear, Pin, Close), 5-item sliding segmented pill (`Stats`, `Focus`, `Tasks`, `Notes`, `Remind`, with `Stats` first and default), then the active view. Onboarding swaps the body for a centered glass card (`Name your Dexlet`, 24-char input, `Let's go`).
* **Spring Motion (`spring.rs`):** `Spring::preset(value, stiffness, damping)` with semi-implicit stepping, `set_target`, `snap_to`, `is_settled`, and `step(dt, MotionStyle)`; `MotionStyle::{Spring, Calm}` where Calm snaps immediately. Entrance/exit uses stiffness `420`, damping `34`, stepped at `16 ms`; exit quits after `CLOSE_ANIMATION_MAX = 220 ms`.
* **Focus Timer UX:** Context-aware primary button (`Start Focus` when `Idle`, `Pause` when running, `Resume` when paused); `Skip`/`Reset` disabled while idle. `PomodoroEngine` lives in the overlay; the popover mirrors `PomodoroSync` and sends `PomodoroCommand`. `filter_recent_sessions` hides every row with `actual_secs < 10` (completed or aborted). Focus and break rows use distinct icons (`Timer` mint vs `Coffee` slate).
* **Anchor Apply:** `PopoverAnchor { dx, dy, work_w, work_h }`; on first frame and after each `OpenPopover`/`OpenOnboarding`, the app finds the `ui.monitors()` entry whose `work_area` matches `(work_w, work_h)` (primary fallback), adds `dx`/`dy`, and calls `ui.set_window_position`.
* **Focus & Dismissal:** `FOCUS_LOSS_GRACE = 260 ms`; once the window has been focused, loss of focus collapses the popover unless pinned. `Esc`, Close, `ClosePopover`, or clicking the pet again collapse it. `reopen()` cancels a pending close if the overlay re-opens mid-fade.
* **Notes List ↔ Editor:** `NotesMode::{List, Editor}`. List rows show title, first non-empty body line snippet, relative timestamp (`Just now`, `Today`, `Yesterday`, `2d ago` … short date), and a delete icon; `+ New note` creates and opens a note. Editor shows `‹ Notes (N)`, `+ New`, delete, title input, textarea, word count, and `Saved` / `Saving...`. The old single-row `both_axes()` pill strip was removed because a `both_axes` scroll has no natural height and collapsed inside an auto-height row, leaving only `+` visible.
* **Notes Autosave:** `NOTE_AUTOSAVE_DEBOUNCE = 500 ms`; synchronous `flush_note` on note open/switch, back-to-list, tab switch, collapse, `close_requested`, and `Drop`. `delete_note_and_select` falls back to the first remaining note or clears the selection and returns to List when the last note is deleted. On exit the popover sends `ClosePopover` to `DEFAULT_PIPE_NAME` so the overlay clears its open-tab state.
* **Live Settings:** saves through `Storage::save_app_settings`, flashes `Saved`, and sends `SettingsUpdated` to the overlay, which reloads settings, re-registers the hotkey, updates the tray label, pushes `HotkeyStatus`, and re-syncs the timer. `motion_style` is persisted under `settings.motion_style` (`spring` | `calm`) and the shortcut under `settings.toggle_hotkey`.
* **To-Do Reaction Hook:** Checking an incomplete task complete persists to SQLite and sends `IpcMessage::TriggerReaction { reaction: PetReaction::TaskComplete }` to `DEFAULT_PIPE_NAME`.
* **Reminders:** 3-mode composer (`ReminderMode::{In, AtTime, Every}`) resolved by pure `build_reminder_schedule`. `parse_clock_time` accepts `13:00`, `09:30`, `1:00 PM`, `1:30pm`, `9:05 am`; `next_clock_trigger` rolls past times to tomorrow; `parse_interval_minutes` validates `1–1440` minutes via `min`/`hr`; `interval_repeat_rule` writes `hourly_interval:<mins>` (e.g. `hourly_interval:1`, `hourly_interval:60`, `hourly_interval:120`); presets include `1m`. A `Style` segmented selector sets `ReminderKind` (`General` / `Water` / `Break`). Rows show a kind icon (bell / droplet / coffee), title, 12-hour local trigger label (`Today · 1:00 PM`, `Tomorrow · 9:30 AM`, `Dec 20 · 9:15 PM`, `Jan 4, 2027 · 8:05 AM`), humanized repeat badge (`Every 1 hr`, `Daily`, `Weekdays`, `Once`), ON/OFF switch, edit pencil, and delete. Edit loads the reminder back into the composer (`Save reminder` / `Cancel`); `repeat_index_for_rule` and `interval_fields_for_minutes` invert stored rules. Add/save/toggle/delete send `RemindersUpdated` to the overlay.
* **Settings Extras:** `Idle roaming` switch persists `idle_roam_enabled` (disabled with `Paused in Calm mode` when `Motion: Calm`). The `Preview` row sends `TriggerPreview { preview }` for `Water`, `Break`, and `Glide`; the overlay's Glide preview bypasses popover/Focus/enabled guards but still respects Calm, hidden, and fullscreen suppression.

---

## 7. Test & Offscreen Verification Hooks

* `dexlet-core`: unit tests for storage/WAL, self-exclusion, Antigravity detection, human names, Pomodoro, reminders (including 60/120-minute intervals), fullscreen classifier rules, `ToggleHotkey` round-trip, IPC round-trip.
* `dexlet-overlay`: unit tests for popover placement/clamping, work-area selection, pill rendering/hit, mascot alpha hit-testing, drag/double-click, visibility state machine, hotkey presets/Off, tray label, and mini-pill → Focus / pet → Stats click routing.
* `dexlet-ui`: unit tests for spring convergence/interruption/calm, theme filters/formatting, Notes relative times/snippets and create/switch/delete state, time parser/rollover/interval serialization/previews, default `Stats` tab, reminder labels, CLI parsing; plus `every_tab_and_onboarding_render_offscreen`, which renders all six tabs, Notes editor, Reminders composer modes, and onboarding through `cpui::Offscreen` (and dumps raw RGBA frames when `DEXLET_PREVIEW_DIR` is set for visual review).
