# Low-Level Design (LLD) — Dexlet (V1)

* **Document Version:** 1.1.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `docs/AGENTS.md`, `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/SPECS.md`, `docs/dexlet_v1_implementation_plan.md`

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
    │       ├── models.rs                   # Domain DTOs (incl. PomodoroSessionRecord)
    │       ├── db/
    │       │   ├── mod.rs                  # Storage (WAL init, migrations & typed CRUD)
    │       │   └── schema.sql              # Idempotent V1 DDL (7 tables)
    │       ├── platform/
    │       │   ├── mod.rs                  # PlatformTracker trait & ActiveWindowInfo
    │       │   ├── win32.rs                # #[cfg(windows)] Win32 API implementation
    │       │   └── stub.rs                 # #[cfg(not(windows))] safe fallback stub
    │       ├── tracker.rs                  # UsageTracker (idle cutoff, <3s coalescing, self-exclusion)
    │       ├── pomodoro.rs                 # PomodoroEngine (monotonic Instant state machine)
    │       ├── reminders.rs                # ReminderScheduler (recurrence & break nudge)
    │       └── ipc.rs                      # Dual-pipe NDJSON protocol (DEFAULT_PIPE_NAME, UI_PIPE_NAME)
    │
    ├── dexlet-overlay/
    │   ├── Cargo.toml
    │   ├── build.rs                        # Procedural multi-res .ico (16/32/48/256) + winresource
    │   └── src/
    │       ├── main.rs                     # GUI subsystem, WakePet guard, winit loop & global hit-test poll
    │       ├── window.rs                   # Transparent 240x240 window, SPI_GETWORKAREA & clamping
    │       ├── drag.rs                     # Click/double-click/drag controller & 24px edge snap
    │       ├── hit_test.rs                 # AlphaHitMask (forgiving padding) & screen_cursor_to_local_logical
    │       ├── pet.rs                      # PetStateMachine (13 moods, blink, micro-anims, priority)
    │       ├── radial_wheel.rs             # WheelAction & polar hit-testing
    │       ├── onboarding.rs               # First-run "NAME YOUR DEXLET:" state (24-char cap, "Dex")
    │       ├── tray.rs                     # Procedural 32x32 RGBA tray icon & open_or_focus_dashboard
    │       └── render/
    │           ├── mod.rs                  # OverlayRenderer (dirty-flag pixmap -> softbuffer)
    │           ├── mascot.rs               # Hexagon body, visor, spark antennae & MascotPose
    │           ├── expressions.rs          # Eye/mouth morphs, brows & contextual props
    │           ├── wheel.rs                # 6-segment Aurora radial wheel & vector icons
    │           ├── card.rs                 # Floating onboarding prompt card renderer
    │           └── glyphs.rs               # Overlay-only stroke vector glyphs (labels & onboarding)
    │
    └── dexlet-ui/
        ├── Cargo.toml                      # cpui 0.4.0 + cpui-icons 0.4.0 (zero GPU)
        ├── build.rs                        # Procedural multi-res .ico (16/32/48/256) + winresource
        └── src/
            ├── main.rs                     # GUI subsystem, --tab CLI parsing & cpui::run entry point
            ├── app.rs                      # DashboardApp (cpui::App, dual-pipe Waker bridge, autosave)
            ├── autostart.rs                # HKCU Run registry toggle for sibling dexlet-overlay.exe
            ├── theme.rs                    # Aurora Theme builder, formatting & filter helpers
            └── views/
                ├── mod.rs                  # Shared sidebar & view exports
                ├── stats.rs                # Screen Time analytics (Today / 7 Days, KPIs, bars)
                ├── focus.rs                # Focus Timer (context-aware CTA, filtered recent sessions)
                ├── tasks.rs                # To-Dos (input, filters, checkboxes, icon buttons)
                ├── notes.rs                # Quick Notes (tabs, title, cpui textarea, 500ms autosave)
                ├── reminders.rs            # Reminders (presets, repeat rules, switches, trash)
                └── settings.rs             # Pet identity, switches & segmented presets
```

---

## 2. Database Schema & Persistence Layer (`dexlet-core::db`)

### 2.1 SQLite DDL (`src/crates/dexlet-core/src/db/schema.sql`)

Pragmas (`busy_timeout = 3000`, `journal_mode = WAL`, `synchronous = NORMAL`, `foreign_keys = ON`) are applied outside the migration transaction on every open; DDL runs inside a transaction when `PRAGMA user_version < 1`.

Tables:
* `pet_profile` (`id = 1` CHECK, `name`, `anchor_x`, `anchor_y`, `created_at`) — onboarding is complete when row `id = 1` exists.
* `settings` (`key PRIMARY KEY`, `value`)
* `app_usage_sessions` (`id`, `app_exe`, `app_display_name`, `started_at`, `ended_at`, `duration_secs`) + `idx_usage_started_at`
* `pomodoro_sessions` (`id`, `phase`, `planned_secs`, `actual_secs`, `completed`, `started_at`, `ended_at`)
* `todos` (`id`, `title`, `completed`, `sort_order`, `created_at`, `completed_at`)
* `notes` (`id`, `title`, `content`, `updated_at`)
* `reminders` (`id`, `title`, `trigger_at`, `repeat_rule`, `enabled`, `last_fired_at`)

### 2.2 Storage Methods (`src/crates/dexlet-core/src/db/mod.rs`)
* Openers: `Storage::open`, `Storage::open_in_memory`, `Storage::default_db_path`, `Storage::open_default`, `migrate`.
* Pet Profile: `get_pet_profile`, `upsert_pet_profile` (trims, clamps to 24 chars, defaults empty to `"Dex"`), `update_pet_anchor`.
* Settings: `get_setting`, `set_setting`, `load_app_settings`, `save_app_settings`.
* Screen Time: `insert_or_extend_usage_session`, `daily_usage_summary`.
* Pomodoro: `insert_pomodoro_session`, `complete_pomodoro_session`, `recent_pomodoro_sessions`.
* To-Dos: `list_todos`, `add_todo`, `toggle_todo`, `delete_todo`, `reorder_todos`.
* Notes: `get_or_create_default_note`, `list_notes`, `create_note`, `rename_note`, `save_note`, `delete_note`.
* Reminders: `list_reminders`, `add_reminder`, `toggle_reminder`, `delete_reminder`, `mark_reminder_fired`.

---

## 3. Core Domain Engines (`dexlet-core`)

### 3.1 Platform Abstraction (`dexlet-core::platform`)
* `ActiveWindowInfo { exe_name, display_name }`
* `PlatformTracker`: `active_window()`, `idle_duration()`, `cursor_position()`, `is_foreground_fullscreen()`
* `default_platform_tracker() -> Box<dyn PlatformTracker>`

### 3.2 Usage Tracker (`dexlet-core::tracker`)
* **Constants:** `MIN_SESSION_SECS = 3`, `DEEP_SLEEP_IDLE_SECS = 600`, `EXCLUDED_SELF_EXES = ["dexlet-overlay.exe", "dexlet-ui.exe"]`.
* **Self-Tracking Exclusion:** Any foreground window matching `EXCLUDED_SELF_EXES` (case-insensitive) flushes the previous session and records no usage row.
* **Idle Cutoff:** When `idle_duration >= settings.idle_threshold_secs`, flushes active session and returns `is_idle = true` (and `is_deep_sleep = true` at `>= 600 s`).
* **Short-Switch Coalescing:** Switches lasting `< 3 s` are discarded without writing to SQLite.

### 3.3 Pomodoro Engine (`dexlet-core::pomodoro`)
* `PomodoroPhase`: `Idle` (`#[default]`), `Focus`, `ShortBreak`, `LongBreak`.
* `PomodoroEvent`: `PhaseCompleted { completed_phase, next_phase }`.
* Monotonic `std::time::Instant` countdown with `start_focus`, `pause`, `resume`, `reset`, `skip_phase`, `tick`, `tick_at`. Every 4th completed focus block triggers `LongBreak`.

### 3.4 Reminder Scheduler (`dexlet-core::reminders`)
* `evaluate_due(now, storage)` handles one-time (`None`), `daily`, `weekdays`, and `hourly_interval:<mins>`.
* `should_trigger_break_nudge(continuous_active_secs, settings)` evaluates continuous active work streaks.

---

## 4. Dual-Pipe IPC Protocol Specification (`dexlet-core::ipc`)

* **Overlay Pipe (`DEFAULT_PIPE_NAME`):** `\\.\pipe\dexlet-ipc` (Unix: `/tmp/dexlet-ipc.sock`).
* **Dashboard Pipe (`UI_PIPE_NAME`):** `\\.\pipe\dexlet-ui-ipc` (Unix: `/tmp/dexlet-ui-ipc.sock`).
* **Encoding:** Newline-delimited JSON (`NDJSON`), UTF-8, max payload `16,384` bytes, Windows `ERROR_PIPE_BUSY` wait capped at `250 ms`.

```rust
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum IpcMessage {
    FocusTab { tab: DashboardTab },
    TriggerReaction { reaction: PetReaction },
    PomodoroSync {
        phase: PomodoroPhase,
        remaining_secs: u64,
        is_running: bool,
    },
    WakePet,
    Ping,
}
```

---

## 5. Overlay Rendering, Hit-Testing & Radial Wheel (`dexlet-overlay`)

* **Logical Canvas:** `240 × 240` logical px scaled by `window.scale_factor()`.
* **Mascot Anchor:** `(120.0, 188.0)`, body footprint `56 × 52` logical px.
* **Radial Wheel Geometry:** Centered at `(120.0, 114.0)`, `R_in = 34.0`, `R_out = 94.0`:
  * `0` (`0°–60°`): **FOCUS** → `DashboardTab::Pomodoro` (`--tab focus`)
  * `1` (`60°–120°`): **TASKS** → `DashboardTab::Todos` (`--tab tasks`)
  * `2` (`120°–180°`): **NOTES** → `DashboardTab::Notepad` (`--tab notes`)
  * `3` (`180°–240°`): **REMIND** → `DashboardTab::Reminders` (`--tab reminders`)
  * `4` (`240°–300°`): **STATS** → `DashboardTab::ScreenTime` (`--tab stats`)
  * `5` (`300°–360°`): **SLEEP** → toggles `PetStateMachine::toggle_manual_sleep()`
* **Hit-Testing (`WS_EX_TRANSPARENT` Fix):** `screen_cursor_to_local_logical(cursor_screen, inner_position, scale_factor)` is polled every `30 ms` inside window bounds (`100 ms` outside) so `set_cursor_hittest(true)` always recovers cleanly after click-through. `AlphaHitMask::is_hit_forgiving` adds `3.0` logical px padding around opaque pixels (`alpha >= 16`).
* **Single-Instance Guard:** Probes `DEFAULT_PIPE_NAME` with `IpcMessage::WakePet` on launch and exits with `ExitCode::SUCCESS` if reachable.

---

## 6. On-Demand Dashboard Architecture (`dexlet-ui` on `cpui`)

* **Framework:** `cpui 0.4.0` + `cpui-icons 0.4.0` (100% CPU, zero GPU context, native font shaping, selection, clipboard, IME).
* **CLI Contract:** `dexlet-ui [--tab <stats|focus|tasks|notes|reminders|settings>]` (also accepts legacy aliases `screen_time`, `pomodoro`, `todos`, `notepad`; defaults to `ScreenTime`).
* **Theme Mapping:** `Theme::dark()` mapped to Aurora tokens (`background = #061826`, `surface = #0C2131`, `muted = #173247`, `accent = #2AEAB9`, `accent_foreground = #061826`, `foreground = #CBEFEB`).
* **Window:** Default `860 × 580` logical px, min `720 × 480`, title `"Dexlet — Companion Dashboard"`.
* **Focus Timer UX:** Context-aware primary button (`Start Focus` when `Idle`, `Pause` when running, `Resume` when paused); Recent Sessions hides aborted micro-runs (`!completed && actual_secs < 10`).
* **Notes Autosave:** Debounced `500 ms` after edits; synchronous flush on note switch, tab switch, and `close_requested`.
* **To-Do Reaction Hook:** Checking an incomplete task complete persists to SQLite and sends `IpcMessage::TriggerReaction { reaction: PetReaction::TaskComplete }` to `DEFAULT_PIPE_NAME`.
