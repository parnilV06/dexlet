# Low-Level Design (LLD) — Dexlet (V1)

* **Document Version:** 1.0.0
* **Status:** Source of Truth (Locked for V1)
* **Product Name:** Dexlet
* **Workspace Root:** `src/`
* **Related Docs:** `docs/PRD.md`, `docs/TRD.md`, `docs/HLD.md`, `docs/V1-SPECS.md`, `docs/V1-IMPLEMENTATION.md`

---

## 1. Cargo Workspace & Module Tree (`src/`)

All Rust source code lives under `src/`. The workspace uses `resolver = "2"` and enforces strict unidirectional dependencies (`dexlet-overlay -> dexlet-core`, `dexlet-ui -> dexlet-core`).

```text
src/
├── Cargo.toml                          # Workspace manifest & shared dependency versions
└── crates/
    ├── dexlet-core/
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs                  # Public re-exports
    │       ├── error.rs                # CoreError (thiserror)
    │       ├── palette.rs              # Locked Aurora RGBA/Hex constants
    │       ├── models.rs               # Domain DTOs (PetProfile, Todo, Note, Reminder, UsageSummary)
    │       ├── db/
    │       │   ├── mod.rs              # Storage struct, WAL init, migration runner
    │       │   ├── schema.sql          # Idempotent V1 DDL
    │       │   └── queries.rs          # Typed CRUD & aggregation queries
    │       ├── platform/
    │       │   ├── mod.rs              # PlatformTracker trait & ActiveWindowInfo
    │       │   ├── win32.rs            # #[cfg(windows)] Win32 API implementation
    │       │   └── stub.rs             # #[cfg(not(windows))] safe fallback stub
    │       ├── tracker.rs              # UsageTracker (idle cutoff & <3s coalescing)
    │       ├── pomodoro.rs             # PomodoroEngine (monotonic Instant state machine)
    │       ├── reminders.rs            # ReminderScheduler (recurrence & due evaluation)
    │       └── ipc.rs                  # IpcMessage NDJSON protocol & pipe client/server
    │
    ├── dexlet-overlay/
    │   ├── Cargo.toml
    │   ├── build.rs                    # Windows .ico resource embedding
    │   └── src/
    │       ├── main.rs                 # winit event loop, worker thread, graceful shutdown
    │       ├── events.rs               # Custom OverlayEvent enum for EventLoopProxy
    │       ├── pet.rs                  # PetStateMachine (mood priority, blink, micro-anims)
    │       ├── hit_test.rs             # Per-pixel alpha hit mask & radial sector math
    │       ├── tray.rs                 # System tray icon & fallback menu
    │       ├── onboarding.rs           # First-run "Name your Dexlet:" floating card state
    │       └── render/
    │           ├── mod.rs              # Canvas compositor (240x240 logical px -> softbuffer)
    │           ├── mascot.rs           # Base hexagon, chamfered visor, diamond spark antennae
    │           ├── expressions.rs      # Eye/mouth morphs & contextual props (headphones, moon)
    │           └── radial_wheel.rs     # 6-segment translucent radial menu & icons
    │
    └── dexlet-ui/
        ├── Cargo.toml
        └── src/
            ├── main.rs                 # CLI arg parsing (--tab), cpui window bootstrap, IPC client
            ├── state.rs                # AppState, active tab, debounced note save timer
            └── views/
                ├── mod.rs              # Sidebar/tab navigation shell
                ├── screen_time.rs      # Daily totals & per-app bar breakdown
                ├── pomodoro.rs         # Live timer controls & session history
                ├── todos.rs            # Keyboard-first task list (emits TaskComplete IPC)
                ├── notes.rs            # Auto-saving scratchpad (500ms debounce)
                ├── reminders.rs        # One-time & recurring reminder manager
                └── settings.rs         # Idle threshold, Pomodoro durations, fullscreen auto-hide
```

---

## 2. Database Schema & Persistence Layer (`dexlet-core::db`)

### 2.1 SQLite DDL (`crates/dexlet-core/src/db/schema.sql`)

Executed inside a transaction on startup if `PRAGMA user_version < 1`.

```sql
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 3000;

CREATE TABLE IF NOT EXISTS pet_profile (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    name TEXT NOT NULL,
    anchor_x INTEGER NOT NULL DEFAULT -1,
    anchor_y INTEGER NOT NULL DEFAULT -1,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_usage_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    app_exe TEXT NOT NULL,
    app_display_name TEXT NOT NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT NOT NULL,
    duration_secs INTEGER NOT NULL CHECK (duration_secs >= 0)
);
CREATE INDEX IF NOT EXISTS idx_usage_started_at ON app_usage_sessions(started_at);

CREATE TABLE IF NOT EXISTS pomodoro_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    phase TEXT NOT NULL CHECK (phase IN ('focus', 'short_break', 'long_break')),
    planned_secs INTEGER NOT NULL CHECK (planned_secs > 0),
    actual_secs INTEGER NOT NULL CHECK (actual_secs >= 0),
    completed INTEGER NOT NULL DEFAULT 0 CHECK (completed IN (0, 1)),
    started_at TEXT NOT NULL,
    ended_at TEXT
);

CREATE TABLE IF NOT EXISTS todos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    completed INTEGER NOT NULL DEFAULT 0 CHECK (completed IN (0, 1)),
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    completed_at TEXT
);

CREATE TABLE IF NOT EXISTS notes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL DEFAULT 'Quick Note',
    content TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS reminders (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    trigger_at TEXT NOT NULL,
    repeat_rule TEXT, -- NULL | 'daily' | 'weekdays' | 'hourly_interval:<mins>'
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    last_fired_at TEXT
);
```

### 2.2 Storage Interface & Error Types

```rust
// crates/dexlet-core/src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("invalid configuration value for key '{key}': {reason}")]
    InvalidSetting { key: String, reason: String },
}

pub type CoreResult<T> = Result<T, CoreError>;
```

Key `Storage` methods in `crates/dexlet-core/src/db/mod.rs`:
* `Storage::open_default() -> CoreResult<Self>` (resolves `%LOCALAPPDATA%\Dexlet\dexlet.db` or `DEXLET_DB_PATH`).
* `Storage::open_in_memory() -> CoreResult<Self>` (for unit tests).
* `get_pet_profile(&self) -> CoreResult<Option<PetProfile>>`
* `upsert_pet_profile(&self, name: &str, anchor_x: i32, anchor_y: i32) -> CoreResult<PetProfile>`
* `update_anchor(&self, anchor_x: i32, anchor_y: i32) -> CoreResult<()>`
* `get_settings(&self) -> CoreResult<AppSettings>` / `set_setting(&self, key: &str, value: &str) -> CoreResult<()>`
* `insert_usage_session(&self, session: &NewUsageSession) -> CoreResult<i64>`
* `query_daily_usage(&self, date_iso: &str) -> CoreResult<Vec<AppUsageSummary>>`
* `list_todos(&self) -> CoreResult<Vec<TodoItem>>`, `create_todo`, `toggle_todo`, `delete_todo`
* `get_or_create_default_note(&self) -> CoreResult<Note>`, `save_note(&self, id: i64, content: &str) -> CoreResult<()>`
* `list_reminders(&self) -> CoreResult<Vec<Reminder>>`, `upsert_reminder`, `mark_reminder_fired`, `delete_reminder`

---

## 3. Core Domain Engines (`dexlet-core`)

### 3.1 Platform Abstraction (`dexlet-core::platform`)

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveWindowInfo {
    pub exe_name: String,     // e.g., "Code.exe"
    pub display_name: String, // e.g., "Visual Studio Code"
}

pub trait PlatformTracker: Send + Sync {
    /// Returns the currently focused foreground application, if resolvable.
    fn active_window(&self) -> Option<ActiveWindowInfo>;
    /// Returns elapsed duration since the last hardware keyboard/mouse input.
    fn idle_duration(&self) -> std::time::Duration;
    /// Returns global desktop cursor coordinates (logical or physical px).
    fn cursor_position(&self) -> Option<(i32, i32)>;
    /// Returns true if a non-shell foreground window covers the entire target monitor.
    fn is_fullscreen_on_monitor(&self, anchor_x: i32, anchor_y: i32) -> bool;
}
```

### 3.2 Usage Tracker (`dexlet-core::tracker`)

* **State:** Holds `current_session: Option<PendingSession>`, `idle_threshold_secs: u64` (default `180`), and `min_session_secs: u64` (default `3`).
* **Tick Behavior (`tick(&mut self, now_mono: Instant, now_wall: DateTime<Local>, tracker: &dyn PlatformTracker) -> UsageTickResult`):**
  1. Query `idle = tracker.idle_duration()`.
  2. If `idle.as_secs() >= self.idle_threshold_secs`: flush `current_session` (if duration $\ge 3$ s), set `current_session = None`, and return `UsageTickResult::Idle(idle)`.
  3. Otherwise, query `active = tracker.active_window()`.
  4. If `active.exe_name` matches `current_session.exe_name`, extend `ended_at` and accumulate monotonic duration. Periodically checkpoint to SQLite every `30 s` to protect against power loss.
  5. If `active.exe_name` changed, flush the previous session if `duration_secs >= 3` (discarding rapid Alt-Tab noise `< 3 s`) and start a new `PendingSession`.
  6. Check `exe_name` against the configurable developer-tool list (`Code.exe`, `devenv.exe`, `WindowsTerminal.exe`, `alacritty.exe`, `wezterm-gui.exe`, `idea64.exe`, `rustrover64.exe`) to set `is_coding_context: bool`.

### 3.3 Pomodoro Engine (`dexlet-core::pomodoro`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PomodoroPhase {
    Idle,
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PomodoroSnapshot {
    pub phase: PomodoroPhase,
    pub remaining_secs: u64,
    pub total_secs: u64,
    pub is_paused: bool,
    pub completed_focus_blocks: u32,
}
```

* Uses `std::time::Instant` to track elapsed time while running.
* On pause, freezes `remaining_secs` and clears `last_resumed_at`.
* On `remaining_secs == 0`:
  * If `Focus`: increments `completed_focus_blocks`, emits `PomodoroEvent::FocusCompleted`, transitions to `LongBreak` if `completed_focus_blocks % 4 == 0` else `ShortBreak`.
  * If `ShortBreak` or `LongBreak`: emits `PomodoroEvent::BreakCompleted`, transitions to `Idle`.

### 3.4 Reminder Scheduler (`dexlet-core::reminders`)

* Evaluated every `5 s` against `chrono::Local::now()`.
* A reminder fires when `enabled == true`, `trigger_at <= now`, and `last_fired_at.map_or(true, |lf| lf < trigger_at)`.
* **Recurrence Advancement:**
  * `NULL`: sets `enabled = false`.
  * `'daily'`: advances `trigger_at` by $+1$ day.
  * `'weekdays'`: advances `trigger_at` to the next Monday–Friday date.
  * `'hourly_interval:<mins>'`: advances `trigger_at` by $+\text{mins}$ minutes from `now`.

---

## 4. IPC Protocol Specification (`dexlet-core::ipc`)

* **Transport:** Windows Named Pipe `\\.\pipe\dexlet-ipc` (Unix fallback: `/tmp/dexlet-ipc.sock`).
* **Encoding:** Newline-delimited JSON (`NDJSON`), UTF-8, max payload `16,384` bytes, client timeout `250 ms`.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DashboardTab {
    ScreenTime,
    Pomodoro,
    Todos,
    Notepad,
    Reminders,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetReaction {
    TaskComplete,
    ReminderPing,
    SkepticalCheck,
    OverdueAlert,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum IpcMessage {
    FocusTab(DashboardTab),
    TriggerReaction(PetReaction),
    PomodoroSync(PomodoroSnapshot),
    SettingsUpdated,
    Ping,
    Pong,
}
```

**Wire Example:**
```json
{"type":"trigger_reaction","payload":"task_complete"}
```

---

## 5. Overlay Rendering, State Machine & Math (`dexlet-overlay`)

### 5.1 Mascot State Machine & Priority Resolution (`pet.rs`)

Multiple signals can be active simultaneously (e.g., user is coding at midnight during a Pomodoro). `PetStateMachine::resolve_mood()` evaluates states in strict priority order:

1. **Radial Menu Open (`RadialMenuOpen`):** Always takes top visual focus when the wheel is expanded.
2. **Active Transient Reaction (`TaskComplete`, `PetClicked`, `ReminderPing`, `SkepticalCheck`, `OverdueAlert`):** Overrides base mood until `expires_at: Instant` elapses (typically `1200 ms`–`2500 ms`).
3. **Sleep / Manual Hide (`Sleep`):** Active when OS idle $\ge 600$ s or user selects `Sleep / Hide`.
4. **Drowsy (`Drowsy`):** Active when OS idle $\ge 180$ s.
5. **Active Pomodoro (`PomodoroFocus`, `DeepFlow`, `BreakHydration`):** Driven by `PomodoroEngine` phase (`DeepFlow` activates after 2+ consecutive focus blocks).
6. **Contextual Ambient (`CodingMode`, `LateNightOwl`):** Active when foreground app is a dev tool or local time $\ge 23{:}30$.
7. **Baseline (`NeutralIdle` + `NaturalBlink` + `CursorGlance` + Micro-Animations).**

### 5.2 Canvas & Vector Geometry (`render/mascot.rs`)

* **Logical Canvas:** $240 \times 240$ logical px, scaled by $s = \text{window.scale\_factor()}$ to physical `Pixmap` dimensions $\lceil 240 s \rceil \times \lceil 240 s \rceil$.
* **Mascot Anchor inside Canvas:** Centered horizontally at $c_x = 120.0$, resting near the bottom at $c_y = 186.0$ (height $52.0$ px, width $56.0$ px) so the 6-segment radial wheel opens comfortably above and around the mascot without clipping against the taskbar.
* **Vector Primitives:**
  * **Outer Shell:** Flat-bottomed, flat-topped rounded hexagon (`#2AEAB9` fill) built via `tiny_skia::PathBuilder` using quadratic Bézier corner fillets ($r = 6.0$ logical px).
  * **Inner Visor:** Inset chamfered hexagon (`#061826` fill) scaled proportionally ($0.72 \times$ width, $0.52 \times$ height) centered inside the outer shell.
  * **Twin Diamond Spark Antennae:** Two 4-point concave star paths (`#061826` fill, `#2AEAB9` stroke) perched symmetrically above the top flat edge with stems that tilt $\pm 12^\circ$ based on mood/cursor glance.
  * **Cursor Glance Offset:** Given global cursor $(m_x, m_y)$ and mascot screen center $(w_x, w_y)$, compute clamped eye offset:
    $$\Delta x = \text{clamp}\left(\frac{m_x - w_x}{180.0}, -1.0, 1.0\right) \cdot 3.5, \quad \Delta y = \text{clamp}\left(\frac{m_y - w_y}{180.0}, -1.0, 1.0\right) \cdot 2.0$$

### 5.3 Per-Pixel Click-Through Hit-Testing (`hit_test.rs`)

* After each `tiny-skia` render pass, `HitMask` retains a compact alpha-channel lookup (`Vec<u8>` or direct read from `Pixmap::pixels()`).
* On pointer move/click at physical pixel $(x, y)$:
  * If `radial_wheel_open`: hit if pixel alpha $\ge 16$ OR pointer is inside the radial wheel ring.
  * If `!radial_wheel_open`: hit **only** if pixel alpha $\ge 16$ inside the mascot bounding box.
* On Windows, `winit`'s `window.set_cursor_hittest(is_hit)` (backed by `WS_EX_TRANSPARENT` toggling) ensures non-hit regions pass clicks straight through to the desktop.

### 5.4 6-Segment Radial Wheel Math (`hit_test.rs` & `render/radial_wheel.rs`)

* **Geometry:** Centered at $(c_x, c_y) = (120.0, 186.0)$ with inner deadzone radius $R_{\text{in}} = 36.0$ logical px and outer radius $R_{\text{out}} = 104.0$ logical px.
* **Sector Hit Calculation:** For logical pointer $(p_x, p_y)$:
  $$dx = p_x - c_x, \quad dy = p_y - c_y, \quad r = \sqrt{dx^2 + dy^2}$$
  If $R_{\text{in}} \le r \le R_{\text{out}}$, compute clockwise angle from 12 o'clock:
  $$\theta = \left(\text{atan2}(dy, dx) + \frac{\pi}{2}\right) \bmod 2\pi$$
  $$\text{sector\_idx} = \left\lfloor \frac{\theta}{\pi / 3} \right\rfloor \in \{0, 1, 2, 3, 4, 5\}$$

| `sector_idx` | Angle Range | Action Label | Target |
| :--- | :--- | :--- | :--- |
| `0` | $0^\circ - 60^\circ$ | **Pomodoro** | `dexlet-ui --tab pomodoro` |
| `1` | $60^\circ - 120^\circ$ | **To-Do** | `dexlet-ui --tab todos` |
| `2` | $120^\circ - 180^\circ$ | **Notepad** | `dexlet-ui --tab notepad` |
| `3` | $180^\circ - 240^\circ$ | **Reminders** | `dexlet-ui --tab reminders` |
| `4` | $240^\circ - 300^\circ$ | **Sleep / Hide** | Toggles `PetMood::Sleep` (no UI spawn) |
| `5` | $300^\circ - 360^\circ$ | **Screen Time** | `dexlet-ui --tab screen_time` |

---

## 6. On-Demand Dashboard Architecture (`dexlet-ui`)

* **CLI Contract:** `dexlet-ui [--tab <screen_time|pomodoro|todos|notepad|reminders|settings>]` (defaults to `screen_time`).
* **Single-Instance Behavior:** On launch, `dexlet-overlay` first attempts to send `IpcMessage::FocusTab(tab)` if a `dexlet-ui` instance is already tracked; otherwise it spawns `dexlet-ui` as a detached child process.
* **Notepad Auto-Save:** Keystrokes mark `note_dirty = true` and record `last_edit = Instant::now()`. Once `last_edit.elapsed() >= Duration::from_millis(500)`, `Storage::save_note` commits to SQLite WAL. On window close, any pending dirty note is flushed synchronously before process exit.
* **To-Do Reaction Hook:** Toggling a task from incomplete (`0`) to complete (`1`) commits to SQLite and immediately dispatches `IpcMessage::TriggerReaction(PetReaction::TaskComplete)` over `\\.\pipe\dexlet-ipc` (fire-and-forget, `<= 250 ms` timeout).