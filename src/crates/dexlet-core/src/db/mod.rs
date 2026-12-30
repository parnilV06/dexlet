//! SQLite WAL persistence engine, schema migrations, and typed CRUD operations.

use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{CoreError, CoreResult};
use crate::models::{
    normalize_roam_interval_mins, AppSettings, AppUsageSummary, Note, PetPersonality, PetProfile,
    PomodoroSessionRecord, Reminder, ReminderKind, TodoItem, ToggleHotkey,
};

/// Current SQLite schema version tracked via `PRAGMA user_version`.
pub const SCHEMA_VERSION: i64 = 2;

/// Maximum allowed length (in Unicode scalar values) for the mascot's name.
pub const MAX_PET_NAME_LEN: usize = 24;

/// Default mascot name used when the sanitized input is empty.
pub const DEFAULT_PET_NAME: &str = "Dex";

const SCHEMA_SQL: &str = include_str!("schema.sql");

// Settings keys locked in docs/SPECS.md Section 7.6.
const KEY_IDLE_THRESHOLD_SECS: &str = "idle_threshold_secs";
const KEY_POMODORO_FOCUS_MINS: &str = "pomodoro_focus_mins";
const KEY_POMODORO_SHORT_BREAK_MINS: &str = "pomodoro_short_break_mins";
const KEY_POMODORO_LONG_BREAK_MINS: &str = "pomodoro_long_break_mins";
const KEY_HIDE_IN_FULLSCREEN: &str = "hide_in_fullscreen";
const KEY_CODING_APPS: &str = "coding_apps";
const KEY_DISTRACTION_APPS: &str = "distraction_apps";
const KEY_TOGGLE_HOTKEY: &str = "toggle_hotkey";
const KEY_IDLE_ROAM_ENABLED: &str = "idle_roam_enabled";
const KEY_ROAM_INTERVAL_MINS: &str = "roam_interval_mins";
const KEY_PET_PERSONALITY: &str = "pet_personality";
const KEY_SOUND_ENABLED: &str = "sound_enabled";
const KEY_SOUND_VOLUME: &str = "sound_volume";
const KEY_DEFAULT_REMINDERS_SEEDED: &str = "default_reminders_seeded";

/// Sanitize a user-supplied pet name: trim whitespace, clamp to 24 chars, and
/// fall back to `"Dex"` if empty.
pub fn sanitize_pet_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        DEFAULT_PET_NAME.to_owned()
    } else {
        trimmed.chars().take(MAX_PET_NAME_LEN).collect()
    }
}

/// Wrapper around a configured SQLite WAL connection.
pub struct Storage {
    conn: Connection,
}

impl Storage {
    /// Open (or create) a SQLite database at `path`, creating missing parent
    /// directories, applying WAL pragmas, and running idempotent migrations.
    pub fn open(path: impl AsRef<Path>) -> CoreResult<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        Self::init_connection(conn)
    }

    /// Open an isolated in-memory SQLite database (primarily for tests).
    pub fn open_in_memory() -> CoreResult<Self> {
        let conn = Connection::open_in_memory()?;
        Self::init_connection(conn)
    }

    /// Resolve the default platform database path.
    ///
    /// Honors `DEXLET_DB_PATH` if set and non-empty; otherwise resolves to
    /// `%LOCALAPPDATA%\Dexlet\dexlet.db` on Windows or
    /// `$XDG_DATA_HOME/dexlet/dexlet.db` / `$HOME/.local/share/dexlet/dexlet.db` on Unix.
    pub fn default_db_path() -> CoreResult<PathBuf> {
        if let Ok(override_path) = std::env::var("DEXLET_DB_PATH") {
            let trimmed = override_path.trim();
            if !trimmed.is_empty() {
                return Ok(PathBuf::from(trimmed));
            }
        }

        #[cfg(windows)]
        {
            let local_app_data =
                std::env::var_os("LOCALAPPDATA").ok_or_else(|| CoreError::InvalidSetting {
                    key: "LOCALAPPDATA".to_owned(),
                    reason: "environment variable is not set".to_owned(),
                })?;
            Ok(PathBuf::from(local_app_data)
                .join("Dexlet")
                .join("dexlet.db"))
        }

        #[cfg(not(windows))]
        {
            if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
                if !xdg.is_empty() {
                    return Ok(PathBuf::from(xdg).join("dexlet").join("dexlet.db"));
                }
            }
            let home = std::env::var_os("HOME").ok_or_else(|| CoreError::InvalidSetting {
                key: "HOME".to_owned(),
                reason: "environment variable is not set".to_owned(),
            })?;
            Ok(PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("dexlet")
                .join("dexlet.db"))
        }
    }

    /// Open the database at [`Self::default_db_path`].
    pub fn open_default() -> CoreResult<Self> {
        Self::open(Self::default_db_path()?)
    }

    /// Apply mandatory pragmas and run idempotent schema migrations.
    fn init_connection(conn: Connection) -> CoreResult<Self> {
        conn.busy_timeout(Duration::from_millis(3000))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )?;

        let mut storage = Self { conn };
        storage.migrate()?;
        Ok(storage)
    }

    /// Run idempotent schema migrations up to [`SCHEMA_VERSION`].
    pub fn migrate(&mut self) -> CoreResult<()> {
        let current_version: i64 = self
            .conn
            .query_row("PRAGMA user_version;", [], |row| row.get(0))?;

        if current_version < SCHEMA_VERSION {
            // Pragmas like `synchronous` cannot be changed inside a transaction;
            // `init_connection` applies them before calling `migrate`.
            let ddl: String = SCHEMA_SQL
                .lines()
                .filter(|line| {
                    !line
                        .trim_start()
                        .to_ascii_uppercase()
                        .starts_with("PRAGMA ")
                })
                .collect::<Vec<_>>()
                .join("\n");

            let tx = self.conn.transaction()?;
            tx.execute_batch(&ddl)?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
            tx.commit()?;
        }

        // V1 -> V2: existing databases created before `kind` existed need the
        // column added explicitly (CREATE TABLE IF NOT EXISTS does not alter).
        if !self.column_exists("reminders", "kind")? {
            self.conn.execute(
                "ALTER TABLE reminders ADD COLUMN kind TEXT NOT NULL DEFAULT 'general'",
                [],
            )?;
        }
        // Upgrade the stored version even when the DDL was already applied.
        if current_version < SCHEMA_VERSION {
            self.conn
                .pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }

        // Seed the two default styled reminders once for both fresh and
        // upgraded databases. Deleting or disabling them never re-inserts.
        self.seed_default_reminders()?;
        Ok(())
    }

    fn column_exists(&self, table: &str, column: &str) -> CoreResult<bool> {
        let mut stmt = self.conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let name: String = row.get(1)?;
            if name.eq_ignore_ascii_case(column) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Insert the default `Drink water` and `Take a break` reminders exactly
    /// once. Returns `true` when this call performed the one-time seed.
    pub fn seed_default_reminders(&mut self) -> CoreResult<bool> {
        if self.get_setting(KEY_DEFAULT_REMINDERS_SEEDED)?.as_deref() == Some("1") {
            return Ok(false);
        }

        let now = Local::now();
        let water_at = (now + chrono::Duration::minutes(60)).to_rfc3339();
        let break_at = (now + chrono::Duration::minutes(30)).to_rfc3339();
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO reminders (title, kind, trigger_at, repeat_rule, enabled, last_fired_at)
             VALUES (?1, ?2, ?3, ?4, 1, NULL)",
            params![
                "Drink water",
                ReminderKind::Water.as_setting(),
                water_at,
                "hourly_interval:60"
            ],
        )?;
        tx.execute(
            "INSERT INTO reminders (title, kind, trigger_at, repeat_rule, enabled, last_fired_at)
             VALUES (?1, ?2, ?3, ?4, 1, NULL)",
            params![
                "Take a break",
                ReminderKind::Break.as_setting(),
                break_at,
                "hourly_interval:60"
            ],
        )?;
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?1, '1')
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![KEY_DEFAULT_REMINDERS_SEEDED],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Return a reference to the underlying `rusqlite::Connection`.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    // -----------------------------------------------------------------------
    // Pet Profile
    // -----------------------------------------------------------------------

    /// Fetch the singleton `pet_profile` row (`id = 1`), if onboarding is complete.
    pub fn get_pet_profile(&self) -> CoreResult<Option<PetProfile>> {
        self.conn
            .query_row(
                "SELECT id, name, anchor_x, anchor_y, created_at
                 FROM pet_profile
                 WHERE id = 1",
                [],
                |row| {
                    Ok(PetProfile {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        anchor_x: row.get(2)?,
                        anchor_y: row.get(3)?,
                        created_at: row.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(CoreError::from)
    }

    /// Insert or update the singleton `pet_profile` row (`id = 1`).
    ///
    /// Trims whitespace, clamps to 24 characters, and defaults empty input to `"Dex"`.
    pub fn upsert_pet_profile(
        &self,
        name: &str,
        anchor_x: i32,
        anchor_y: i32,
    ) -> CoreResult<PetProfile> {
        let sanitized = sanitize_pet_name(name);
        let now = Local::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO pet_profile (id, name, anchor_x, anchor_y, created_at)
             VALUES (1, ?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 anchor_x = excluded.anchor_x,
                 anchor_y = excluded.anchor_y",
            params![sanitized, anchor_x, anchor_y, now],
        )?;

        self.get_pet_profile()?
            .ok_or_else(|| CoreError::InvalidSetting {
                key: "pet_profile".to_owned(),
                reason: "failed to read back upserted profile".to_owned(),
            })
    }

    /// Persist the overlay window's `(anchor_x, anchor_y)` position.
    pub fn update_pet_anchor(&self, x: i32, y: i32) -> CoreResult<()> {
        self.conn.execute(
            "UPDATE pet_profile SET anchor_x = ?1, anchor_y = ?2 WHERE id = 1",
            params![x, y],
        )?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Settings
    // -----------------------------------------------------------------------

    /// Read a raw setting string by key.
    pub fn get_setting(&self, key: &str) -> CoreResult<Option<String>> {
        self.conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(CoreError::from)
    }

    /// Insert or update a raw setting key-value pair.
    pub fn set_setting(&self, key: &str, value: &str) -> CoreResult<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value)
             VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Load the persisted global show/hide shortcut (defaults to `Ctrl+Alt+D`).
    pub fn load_toggle_hotkey(&self) -> CoreResult<ToggleHotkey> {
        Ok(self
            .get_setting(KEY_TOGGLE_HOTKEY)?
            .as_deref()
            .map_or_else(ToggleHotkey::default, ToggleHotkey::from_setting))
    }

    /// Persist the global show/hide shortcut in the `settings` table.
    pub fn save_toggle_hotkey(&self, preset: ToggleHotkey) -> CoreResult<()> {
        self.set_setting(KEY_TOGGLE_HOTKEY, preset.as_setting())
    }

    /// Load typed [`AppSettings`], falling back to defaults for any missing key.
    pub fn load_app_settings(&self) -> CoreResult<AppSettings> {
        let mut settings = AppSettings::default();

        if let Some(v) = self.get_setting(KEY_IDLE_THRESHOLD_SECS)? {
            settings.idle_threshold_secs = parse_u64(KEY_IDLE_THRESHOLD_SECS, &v)?;
        }
        if let Some(v) = self.get_setting(KEY_POMODORO_FOCUS_MINS)? {
            settings.pomodoro_focus_secs =
                parse_u64(KEY_POMODORO_FOCUS_MINS, &v)?.saturating_mul(60);
        }
        if let Some(v) = self.get_setting(KEY_POMODORO_SHORT_BREAK_MINS)? {
            settings.pomodoro_short_break_secs =
                parse_u64(KEY_POMODORO_SHORT_BREAK_MINS, &v)?.saturating_mul(60);
        }
        if let Some(v) = self.get_setting(KEY_POMODORO_LONG_BREAK_MINS)? {
            settings.pomodoro_long_break_secs =
                parse_u64(KEY_POMODORO_LONG_BREAK_MINS, &v)?.saturating_mul(60);
        }
        if let Some(v) = self.get_setting(KEY_HIDE_IN_FULLSCREEN)? {
            settings.hide_in_fullscreen = parse_bool(KEY_HIDE_IN_FULLSCREEN, &v)?;
        }
        if let Some(v) = self.get_setting(KEY_IDLE_ROAM_ENABLED)? {
            settings.idle_roam_enabled = parse_bool(KEY_IDLE_ROAM_ENABLED, &v)?;
        }
        if let Some(v) = self.get_setting(KEY_ROAM_INTERVAL_MINS)? {
            if let Ok(parsed) = v.trim().parse::<u32>() {
                settings.roam_interval_mins = normalize_roam_interval_mins(parsed);
            }
        }
        if let Some(v) = self.get_setting(KEY_PET_PERSONALITY)? {
            settings.pet_personality = PetPersonality::from_setting(&v);
        }
        if let Some(v) = self.get_setting(KEY_SOUND_ENABLED)? {
            if let Ok(enabled) = parse_bool(KEY_SOUND_ENABLED, &v) {
                settings.sound_enabled = enabled;
            }
        }
        if let Some(v) = self.get_setting(KEY_SOUND_VOLUME)? {
            if let Ok(vol) = v.trim().parse::<u8>() {
                settings.sound_volume = vol.min(100);
            }
        }
        if let Some(v) = self.get_setting(KEY_CODING_APPS)? {
            settings.coding_apps = split_csv(&v);
        }
        if let Some(v) = self.get_setting(KEY_DISTRACTION_APPS)? {
            settings.distraction_apps = split_csv(&v);
        }

        Ok(settings)
    }

    /// Persist all fields of [`AppSettings`] in a single transaction.
    pub fn save_app_settings(&mut self, settings: &AppSettings) -> CoreResult<()> {
        let tx = self.conn.transaction()?;
        let pairs: [(&str, String); 12] = [
            (
                KEY_IDLE_THRESHOLD_SECS,
                settings.idle_threshold_secs.to_string(),
            ),
            (
                KEY_POMODORO_FOCUS_MINS,
                (settings.pomodoro_focus_secs / 60).max(1).to_string(),
            ),
            (
                KEY_POMODORO_SHORT_BREAK_MINS,
                (settings.pomodoro_short_break_secs / 60).max(1).to_string(),
            ),
            (
                KEY_POMODORO_LONG_BREAK_MINS,
                (settings.pomodoro_long_break_secs / 60).max(1).to_string(),
            ),
            (
                KEY_HIDE_IN_FULLSCREEN,
                settings.hide_in_fullscreen.to_string(),
            ),
            (
                KEY_IDLE_ROAM_ENABLED,
                settings.idle_roam_enabled.to_string(),
            ),
            (
                KEY_ROAM_INTERVAL_MINS,
                normalize_roam_interval_mins(settings.roam_interval_mins).to_string(),
            ),
            (
                KEY_PET_PERSONALITY,
                settings.pet_personality.as_setting().to_owned(),
            ),
            (KEY_SOUND_ENABLED, settings.sound_enabled.to_string()),
            (KEY_SOUND_VOLUME, settings.sound_volume.min(100).to_string()),
            (KEY_CODING_APPS, settings.coding_apps.join(",")),
            (KEY_DISTRACTION_APPS, settings.distraction_apps.join(",")),
        ];

        for (key, value) in pairs {
            tx.execute(
                "INSERT INTO settings (key, value)
                 VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )?;
        }

        tx.commit()?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Screen Time (app_usage_sessions)
    // -----------------------------------------------------------------------

    /// Insert a new usage session or extend an existing one by `session_id`.
    ///
    /// Returns the row ID of the inserted or updated session.
    pub fn insert_or_extend_usage_session(
        &self,
        session_id: Option<i64>,
        app_exe: &str,
        app_display_name: &str,
        started_at: &str,
        ended_at: &str,
        duration_secs: u64,
    ) -> CoreResult<i64> {
        let duration_i64 = i64::try_from(duration_secs).unwrap_or(i64::MAX);

        if let Some(id) = session_id {
            let updated = self.conn.execute(
                "UPDATE app_usage_sessions
                 SET ended_at = ?1, duration_secs = ?2
                 WHERE id = ?3",
                params![ended_at, duration_i64, id],
            )?;
            if updated > 0 {
                return Ok(id);
            }
        }

        self.conn.execute(
            "INSERT INTO app_usage_sessions
                (app_exe, app_display_name, started_at, ended_at, duration_secs)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                app_exe,
                app_display_name,
                started_at,
                ended_at,
                duration_i64
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Aggregate daily screen-time usage for sessions whose `started_at` begins
    /// with `date_prefix` (e.g., `"2026-12-15"`), ordered by total duration descending.
    pub fn daily_usage_summary(&self, date_prefix: &str) -> CoreResult<Vec<AppUsageSummary>> {
        let pattern = format!("{date_prefix}%");
        let mut stmt = self.conn.prepare(
            "SELECT app_exe, app_display_name, SUM(duration_secs) AS total_secs
             FROM app_usage_sessions
             WHERE started_at LIKE ?1
             GROUP BY app_exe, app_display_name
             ORDER BY total_secs DESC, app_exe ASC",
        )?;

        let rows = stmt.query_map(params![pattern], |row| {
            let total_i64: i64 = row.get(2)?;
            Ok(AppUsageSummary {
                app_exe: row.get(0)?,
                app_display_name: row.get(1)?,
                total_secs: u64::try_from(total_i64).unwrap_or(0),
            })
        })?;

        let mut summary = rows.collect::<Result<Vec<_>, _>>()?;
        // Rows written by older builds (or swapped display names) may still
        // mention Dexlet itself; never report the companion as an app.
        for row in &mut summary {
            if crate::tracker::is_excluded_self_identity(&row.app_exe, &row.app_display_name) {
                continue;
            }
            if row.app_display_name.trim().is_empty() {
                row.app_display_name = crate::platform::human_display_name(&row.app_exe);
            } else {
                row.app_display_name = crate::platform::human_display_name(&row.app_display_name);
                if row.app_display_name.trim().is_empty() {
                    row.app_display_name = crate::platform::human_display_name(&row.app_exe);
                }
            }
        }
        // Merge rows that collapse to the same display name after cleanup.
        let mut merged: Vec<AppUsageSummary> = Vec::with_capacity(summary.len());
        for row in summary {
            if crate::tracker::is_excluded_self_identity(&row.app_exe, &row.app_display_name) {
                continue;
            }
            if let Some(existing) = merged
                .iter_mut()
                .find(|r| r.app_display_name == row.app_display_name)
            {
                existing.total_secs = existing.total_secs.saturating_add(row.total_secs);
            } else {
                merged.push(row);
            }
        }
        merged.sort_by(|a, b| {
            b.total_secs
                .cmp(&a.total_secs)
                .then_with(|| a.app_display_name.cmp(&b.app_display_name))
        });
        Ok(merged)
    }

    // -----------------------------------------------------------------------
    // Pomodoro Sessions
    // -----------------------------------------------------------------------

    /// Record the start of a Pomodoro phase (`'focus'`, `'short_break'`, `'long_break'`).
    pub fn insert_pomodoro_session(
        &self,
        phase: &str,
        planned_secs: u64,
        started_at: &str,
    ) -> CoreResult<i64> {
        let planned_i64 = i64::try_from(planned_secs).unwrap_or(i64::MAX);
        self.conn.execute(
            "INSERT INTO pomodoro_sessions (phase, planned_secs, actual_secs, completed, started_at)
             VALUES (?1, ?2, 0, 0, ?3)",
            params![phase, planned_i64, started_at],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Finalize a Pomodoro session row with actual duration and completion flag.
    pub fn complete_pomodoro_session(
        &self,
        id: i64,
        actual_secs: u64,
        completed: bool,
        ended_at: &str,
    ) -> CoreResult<()> {
        let actual_i64 = i64::try_from(actual_secs).unwrap_or(i64::MAX);
        let completed_int: i64 = i64::from(completed);
        self.conn.execute(
            "UPDATE pomodoro_sessions
             SET actual_secs = ?1, completed = ?2, ended_at = ?3
             WHERE id = ?4",
            params![actual_i64, completed_int, ended_at, id],
        )?;
        Ok(())
    }

    /// Fetch the most recent `limit` Pomodoro sessions (newest first).
    pub fn recent_pomodoro_sessions(&self, limit: usize) -> CoreResult<Vec<PomodoroSessionRecord>> {
        let limit_i64 = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut stmt = self.conn.prepare(
            "SELECT id, phase, planned_secs, actual_secs, completed, started_at, ended_at
             FROM pomodoro_sessions
             ORDER BY id DESC
             LIMIT ?1",
        )?;

        let rows = stmt.query_map(params![limit_i64], |row| {
            let planned_i64: i64 = row.get(2)?;
            let actual_i64: i64 = row.get(3)?;
            let completed_int: i64 = row.get(4)?;
            Ok(PomodoroSessionRecord {
                id: row.get(0)?,
                phase: row.get(1)?,
                planned_secs: u64::try_from(planned_i64).unwrap_or(0),
                actual_secs: u64::try_from(actual_i64).unwrap_or(0),
                completed: completed_int != 0,
                started_at: row.get(5)?,
                ended_at: row.get(6)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(CoreError::from)
    }

    // -----------------------------------------------------------------------
    // To-Dos
    // -----------------------------------------------------------------------

    /// List all to-do items ordered by `sort_order ASC, id ASC`.
    pub fn list_todos(&self) -> CoreResult<Vec<TodoItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, completed, sort_order, created_at, completed_at
             FROM todos
             ORDER BY sort_order ASC, id ASC",
        )?;

        let rows = stmt.query_map([], map_todo_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(CoreError::from)
    }

    /// Create a new incomplete to-do item appended at the end of the sort order.
    pub fn add_todo(&self, title: &str) -> CoreResult<TodoItem> {
        let now = Local::now().to_rfc3339();
        let next_order: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(sort_order) + 1, 0) FROM todos",
            [],
            |row| row.get(0),
        )?;

        self.conn.execute(
            "INSERT INTO todos (title, completed, sort_order, created_at, completed_at)
             VALUES (?1, 0, ?2, ?3, NULL)",
            params![title, next_order, now],
        )?;
        let id = self.conn.last_insert_rowid();

        Ok(TodoItem {
            id,
            title: title.to_owned(),
            completed: false,
            sort_order: next_order,
            created_at: now,
            completed_at: None,
        })
    }

    /// Toggle a to-do item's completion status, updating `completed_at`.
    pub fn toggle_todo(&self, id: i64) -> CoreResult<Option<TodoItem>> {
        let current: Option<i64> = self
            .conn
            .query_row(
                "SELECT completed FROM todos WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;

        let Some(completed_int) = current else {
            return Ok(None);
        };

        let new_completed = completed_int == 0;
        let completed_at = if new_completed {
            Some(Local::now().to_rfc3339())
        } else {
            None
        };

        self.conn.execute(
            "UPDATE todos SET completed = ?1, completed_at = ?2 WHERE id = ?3",
            params![i64::from(new_completed), completed_at, id],
        )?;

        self.conn
            .query_row(
                "SELECT id, title, completed, sort_order, created_at, completed_at
                 FROM todos
                 WHERE id = ?1",
                params![id],
                map_todo_row,
            )
            .optional()
            .map_err(CoreError::from)
    }

    /// Delete a to-do item by ID. Returns `true` if a row was deleted.
    pub fn delete_todo(&self, id: i64) -> CoreResult<bool> {
        let deleted = self
            .conn
            .execute("DELETE FROM todos WHERE id = ?1", params![id])?;
        Ok(deleted > 0)
    }

    /// Persist a new display order for the given to-do IDs inside a transaction.
    pub fn reorder_todos(&mut self, ordered_ids: &[i64]) -> CoreResult<()> {
        let tx = self.conn.transaction()?;
        for (idx, id) in ordered_ids.iter().enumerate() {
            let order = i64::try_from(idx).unwrap_or(i64::MAX);
            tx.execute(
                "UPDATE todos SET sort_order = ?1 WHERE id = ?2",
                params![order, id],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    // -----------------------------------------------------------------------
    // Notes
    // -----------------------------------------------------------------------

    /// Fetch the earliest existing note, or create the default `"Quick Note"` row.
    pub fn get_or_create_default_note(&self) -> CoreResult<Note> {
        let existing: Option<Note> = self
            .conn
            .query_row(
                "SELECT id, title, content, updated_at
                 FROM notes
                 ORDER BY id ASC
                 LIMIT 1",
                [],
                map_note_row,
            )
            .optional()?;

        if let Some(note) = existing {
            return Ok(note);
        }

        let now = Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO notes (title, content, updated_at) VALUES ('Quick Note', '', ?1)",
            params![now],
        )?;
        let id = self.conn.last_insert_rowid();

        Ok(Note {
            id,
            title: "Quick Note".to_owned(),
            content: String::new(),
            updated_at: now,
        })
    }

    /// List all notes ordered by `id ASC`.
    pub fn list_notes(&self) -> CoreResult<Vec<Note>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, content, updated_at
             FROM notes
             ORDER BY id ASC",
        )?;

        let rows = stmt.query_map([], map_note_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(CoreError::from)
    }

    /// Update the content and `updated_at` timestamp of a note.
    pub fn save_note(&self, id: i64, content: &str) -> CoreResult<()> {
        let now = Local::now().to_rfc3339();
        self.conn.execute(
            "UPDATE notes SET content = ?1, updated_at = ?2 WHERE id = ?3",
            params![content, now, id],
        )?;
        Ok(())
    }

    /// Create a new note with the given title and content.
    pub fn create_note(&self, title: &str, content: &str) -> CoreResult<Note> {
        let now = Local::now().to_rfc3339();
        let clean_title = if title.trim().is_empty() {
            "Quick Note"
        } else {
            title.trim()
        };
        self.conn.execute(
            "INSERT INTO notes (title, content, updated_at) VALUES (?1, ?2, ?3)",
            params![clean_title, content, now],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Note {
            id,
            title: clean_title.to_owned(),
            content: content.to_owned(),
            updated_at: now,
        })
    }

    /// Update the title and `updated_at` timestamp of a note.
    pub fn rename_note(&self, id: i64, title: &str) -> CoreResult<()> {
        let now = Local::now().to_rfc3339();
        let clean_title = if title.trim().is_empty() {
            "Quick Note"
        } else {
            title.trim()
        };
        self.conn.execute(
            "UPDATE notes SET title = ?1, updated_at = ?2 WHERE id = ?3",
            params![clean_title, now, id],
        )?;
        Ok(())
    }

    /// Delete a note by ID. Returns `true` if a row was deleted.
    pub fn delete_note(&self, id: i64) -> CoreResult<bool> {
        let deleted = self
            .conn
            .execute("DELETE FROM notes WHERE id = ?1", params![id])?;
        Ok(deleted > 0)
    }

    // -----------------------------------------------------------------------
    // Reminders
    // -----------------------------------------------------------------------

    /// List all reminders ordered by `trigger_at ASC, id ASC`.
    pub fn list_reminders(&self) -> CoreResult<Vec<Reminder>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, kind, trigger_at, repeat_rule, enabled, last_fired_at
             FROM reminders
             ORDER BY trigger_at ASC, id ASC",
        )?;

        let rows = stmt.query_map([], map_reminder_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(CoreError::from)
    }

    /// Create a new enabled `general` reminder.
    pub fn add_reminder(
        &self,
        title: &str,
        trigger_at: &str,
        repeat_rule: Option<&str>,
    ) -> CoreResult<Reminder> {
        self.add_reminder_with_kind(title, trigger_at, repeat_rule, ReminderKind::General)
    }

    /// Create a new enabled reminder with a visual style.
    pub fn add_reminder_with_kind(
        &self,
        title: &str,
        trigger_at: &str,
        repeat_rule: Option<&str>,
        kind: ReminderKind,
    ) -> CoreResult<Reminder> {
        self.conn.execute(
            "INSERT INTO reminders (title, kind, trigger_at, repeat_rule, enabled, last_fired_at)
             VALUES (?1, ?2, ?3, ?4, 1, NULL)",
            params![title, kind.as_setting(), trigger_at, repeat_rule],
        )?;
        let id = self.conn.last_insert_rowid();

        Ok(Reminder {
            id,
            title: title.to_owned(),
            kind,
            trigger_at: trigger_at.to_owned(),
            repeat_rule: repeat_rule.map(str::to_owned),
            enabled: true,
            last_fired_at: None,
        })
    }

    /// Update an existing reminder's title, style, schedule, and repeat rule.
    /// Clears `last_fired_at` so the new schedule can fire cleanly.
    pub fn update_reminder(
        &self,
        id: i64,
        title: &str,
        trigger_at: &str,
        repeat_rule: Option<&str>,
        kind: ReminderKind,
    ) -> CoreResult<Option<Reminder>> {
        let updated = self.conn.execute(
            "UPDATE reminders
             SET title = ?1, kind = ?2, trigger_at = ?3, repeat_rule = ?4, last_fired_at = NULL
             WHERE id = ?5",
            params![title, kind.as_setting(), trigger_at, repeat_rule, id],
        )?;
        if updated == 0 {
            return Ok(None);
        }
        self.conn
            .query_row(
                "SELECT id, title, kind, trigger_at, repeat_rule, enabled, last_fired_at
                 FROM reminders
                 WHERE id = ?1",
                params![id],
                map_reminder_row,
            )
            .optional()
            .map_err(CoreError::from)
    }

    /// Toggle a reminder's enabled state.
    pub fn toggle_reminder(&self, id: i64) -> CoreResult<Option<Reminder>> {
        let current: Option<i64> = self
            .conn
            .query_row(
                "SELECT enabled FROM reminders WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .optional()?;

        let Some(enabled_int) = current else {
            return Ok(None);
        };

        let new_enabled = enabled_int == 0;
        self.conn.execute(
            "UPDATE reminders SET enabled = ?1 WHERE id = ?2",
            params![i64::from(new_enabled), id],
        )?;

        self.conn
            .query_row(
                "SELECT id, title, kind, trigger_at, repeat_rule, enabled, last_fired_at
                 FROM reminders
                 WHERE id = ?1",
                params![id],
                map_reminder_row,
            )
            .optional()
            .map_err(CoreError::from)
    }

    /// Delete a reminder by ID. Returns `true` if a row was deleted.
    pub fn delete_reminder(&self, id: i64) -> CoreResult<bool> {
        let deleted = self
            .conn
            .execute("DELETE FROM reminders WHERE id = ?1", params![id])?;
        Ok(deleted > 0)
    }

    /// Record that a reminder fired, optionally advancing `trigger_at` and updating `enabled`.
    pub fn mark_reminder_fired(
        &self,
        id: i64,
        fired_at: &str,
        next_trigger_at: Option<&str>,
        keep_enabled: bool,
    ) -> CoreResult<()> {
        if let Some(next_trigger) = next_trigger_at {
            self.conn.execute(
                "UPDATE reminders
                 SET last_fired_at = ?1, trigger_at = ?2, enabled = ?3
                 WHERE id = ?4",
                params![fired_at, next_trigger, i64::from(keep_enabled), id],
            )?;
        } else {
            self.conn.execute(
                "UPDATE reminders
                 SET last_fired_at = ?1, enabled = ?2
                 WHERE id = ?3",
                params![fired_at, i64::from(keep_enabled), id],
            )?;
        }
        Ok(())
    }
}

fn map_todo_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TodoItem> {
    let completed_int: i64 = row.get(2)?;
    Ok(TodoItem {
        id: row.get(0)?,
        title: row.get(1)?,
        completed: completed_int != 0,
        sort_order: row.get(3)?,
        created_at: row.get(4)?,
        completed_at: row.get(5)?,
    })
}

fn map_note_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Note> {
    Ok(Note {
        id: row.get(0)?,
        title: row.get(1)?,
        content: row.get(2)?,
        updated_at: row.get(3)?,
    })
}

fn map_reminder_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Reminder> {
    let kind_raw: String = row.get(2)?;
    let enabled_int: i64 = row.get(5)?;
    Ok(Reminder {
        id: row.get(0)?,
        title: row.get(1)?,
        kind: ReminderKind::from_setting(&kind_raw),
        trigger_at: row.get(3)?,
        repeat_rule: row.get(4)?,
        enabled: enabled_int != 0,
        last_fired_at: row.get(6)?,
    })
}

fn parse_u64(key: &str, value: &str) -> CoreResult<u64> {
    value
        .trim()
        .parse::<u64>()
        .map_err(|err| CoreError::InvalidSetting {
            key: key.to_owned(),
            reason: err.to_string(),
        })
}

fn parse_bool(key: &str, value: &str) -> CoreResult<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        other => Err(CoreError::InvalidSetting {
            key: key.to_owned(),
            reason: format!("expected boolean, got '{other}'"),
        }),
    }
}

fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db_path(label: &str) -> PathBuf {
        let nanos = Local::now().timestamp_nanos_opt().unwrap_or(0);
        std::env::temp_dir()
            .join(format!(
                "dexlet_test_{label}_{}_{nanos}",
                std::process::id()
            ))
            .join("dexlet.db")
    }

    fn cleanup_temp_db(path: &Path) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn file_db_enables_wal_and_foreign_keys() {
        let path = temp_db_path("wal");
        let storage = Storage::open(&path).unwrap();

        let journal_mode: String = storage
            .connection()
            .query_row("PRAGMA journal_mode;", [], |row| row.get(0))
            .unwrap();
        assert_eq!(journal_mode.to_ascii_lowercase(), "wal");

        let foreign_keys: i64 = storage
            .connection()
            .query_row("PRAGMA foreign_keys;", [], |row| row.get(0))
            .unwrap();
        assert_eq!(foreign_keys, 1);

        let user_version: i64 = storage
            .connection()
            .query_row("PRAGMA user_version;", [], |row| row.get(0))
            .unwrap();
        assert_eq!(user_version, SCHEMA_VERSION);

        drop(storage);
        cleanup_temp_db(&path);
    }

    #[test]
    fn migrations_are_idempotent() {
        let path = temp_db_path("idempotent");
        let mut storage = Storage::open(&path).unwrap();
        storage.upsert_pet_profile("Nova", 100, 200).unwrap();

        // Run migration explicitly a second time.
        storage.migrate().unwrap();

        // Reopen the same file database.
        drop(storage);
        let storage = Storage::open(&path).unwrap();
        let profile = storage.get_pet_profile().unwrap().unwrap();
        assert_eq!(profile.name, "Nova");
        assert_eq!(profile.anchor_x, 100);
        assert_eq!(profile.anchor_y, 200);

        drop(storage);
        cleanup_temp_db(&path);
    }

    #[test]
    fn pet_profile_sanitization_and_anchor_update() {
        let storage = Storage::open_in_memory().unwrap();
        assert!(storage.get_pet_profile().unwrap().is_none());

        // Empty/whitespace name defaults to "Dex".
        let default_pet = storage.upsert_pet_profile("   \t  ", 10, 20).unwrap();
        assert_eq!(default_pet.id, 1);
        assert_eq!(default_pet.name, "Dex");

        // Long name is trimmed and clamped to 24 characters.
        let long = "  ABCDEFGHIJKLMNOPQRSTUVWXYZ123456  ";
        let clamped = storage.upsert_pet_profile(long, 30, 40).unwrap();
        assert_eq!(clamped.name.chars().count(), 24);
        assert_eq!(clamped.name, "ABCDEFGHIJKLMNOPQRSTUVWX");

        // Anchor update persists without changing name.
        storage.update_pet_anchor(1920, 1020).unwrap();
        let loaded = storage.get_pet_profile().unwrap().unwrap();
        assert_eq!(loaded.name, "ABCDEFGHIJKLMNOPQRSTUVWX");
        assert_eq!(loaded.anchor_x, 1920);
        assert_eq!(loaded.anchor_y, 1020);
    }

    #[test]
    fn settings_roundtrip_and_invalid_value() {
        let mut storage = Storage::open_in_memory().unwrap();

        let defaults = storage.load_app_settings().unwrap();
        assert_eq!(defaults, AppSettings::default());

        let custom = AppSettings {
            idle_threshold_secs: 300,
            pomodoro_focus_secs: 50 * 60,
            pomodoro_short_break_secs: 10 * 60,
            pomodoro_long_break_secs: 20 * 60,
            hide_in_fullscreen: false,
            idle_roam_enabled: false,
            roam_interval_mins: 60,
            pet_personality: PetPersonality::Serious,
            sound_enabled: false,
            sound_volume: 80,
            coding_apps: vec!["Code.exe".to_owned(), "zed.exe".to_owned()],
            distraction_apps: vec!["discord.exe".to_owned()],
        };
        storage.save_app_settings(&custom).unwrap();
        assert_eq!(storage.load_app_settings().unwrap(), custom);

        storage
            .set_setting(KEY_IDLE_THRESHOLD_SECS, "nope")
            .unwrap();
        let err = storage.load_app_settings().unwrap_err();
        assert!(matches!(err, CoreError::InvalidSetting { .. }));
    }

    #[test]
    fn toggle_hotkey_setting_roundtrips_and_defaults() {
        let storage = Storage::open_in_memory().unwrap();
        assert_eq!(
            storage.load_toggle_hotkey().unwrap(),
            ToggleHotkey::CtrlAltD
        );

        for preset in ToggleHotkey::ALL {
            storage.save_toggle_hotkey(preset).unwrap();
            assert_eq!(storage.load_toggle_hotkey().unwrap(), preset);
        }

        // Unknown persisted values fall back to the default preset.
        storage.set_setting(KEY_TOGGLE_HOTKEY, "garbage").unwrap();
        assert_eq!(
            storage.load_toggle_hotkey().unwrap(),
            ToggleHotkey::CtrlAltD
        );
    }

    #[test]
    fn usage_session_extend_and_daily_summary() {
        let storage = Storage::open_in_memory().unwrap();

        let s1 = storage
            .insert_or_extend_usage_session(
                None,
                "Code.exe",
                "Visual Studio Code",
                "2026-12-15T09:00:00+05:30",
                "2026-12-15T09:10:00+05:30",
                600,
            )
            .unwrap();
        // Extend existing session.
        let s1_ext = storage
            .insert_or_extend_usage_session(
                Some(s1),
                "Code.exe",
                "Visual Studio Code",
                "2026-12-15T09:00:00+05:30",
                "2026-12-15T09:20:00+05:30",
                1200,
            )
            .unwrap();
        assert_eq!(s1, s1_ext);

        storage
            .insert_or_extend_usage_session(
                None,
                "Code.exe",
                "Visual Studio Code",
                "2026-12-15T10:00:00+05:30",
                "2026-12-15T10:05:00+05:30",
                300,
            )
            .unwrap();
        storage
            .insert_or_extend_usage_session(
                None,
                "WindowsTerminal.exe",
                "Windows Terminal",
                "2026-12-15T11:00:00+05:30",
                "2026-12-15T11:30:00+05:30",
                1800,
            )
            .unwrap();
        // Different day should be excluded from 2026-12-15 summary.
        storage
            .insert_or_extend_usage_session(
                None,
                "Code.exe",
                "Visual Studio Code",
                "2026-12-14T11:00:00+05:30",
                "2026-12-14T11:10:00+05:30",
                600,
            )
            .unwrap();

        let summary = storage.daily_usage_summary("2026-12-15").unwrap();
        assert_eq!(summary.len(), 2);
        assert_eq!(summary[0].app_exe, "WindowsTerminal.exe");
        assert_eq!(summary[0].total_secs, 1800);
        assert_eq!(summary[1].app_exe, "Code.exe");
        assert_eq!(summary[1].total_secs, 1500);
    }

    #[test]
    fn daily_usage_summary_hides_dexlet_self_rows_and_polishes_names() {
        let storage = Storage::open_in_memory().unwrap();
        let day = "2026-12-15T09:00:00+05:30";
        for (exe, name, secs) in [
            ("dexlet-overlay.exe", "Dexlet", 120),
            ("Dexlet-UI.EXE", "Dexlet UI", 90),
            ("Dexlet Overlay", "Dexlet Overlay", 30),
            ("legacy.exe", "dexlet ui", 20),
            ("SnippingTool.exe", "SnippingTool.exe", 60),
            ("WhatsApp.Root", "WhatsApp.Root", 300),
            ("Code.exe", "Visual Studio Code", 600),
        ] {
            storage
                .insert_or_extend_usage_session(None, exe, name, day, day, secs)
                .unwrap();
        }

        let summary = storage.daily_usage_summary("2026-12-15").unwrap();
        let names: Vec<&str> = summary
            .iter()
            .map(|r| r.app_display_name.as_str())
            .collect();
        assert_eq!(
            names,
            vec!["Visual Studio Code", "WhatsApp", "Snipping Tool"]
        );
        assert!(summary
            .iter()
            .all(|r| !r.app_exe.to_ascii_lowercase().contains("dexlet")));
    }

    #[test]
    fn pomodoro_sessions_crud() {
        let storage = Storage::open_in_memory().unwrap();

        let id1 = storage
            .insert_pomodoro_session("focus", 1500, "2026-12-15T09:00:00+05:30")
            .unwrap();
        storage
            .complete_pomodoro_session(id1, 1500, true, "2026-12-15T09:25:00+05:30")
            .unwrap();

        let id2 = storage
            .insert_pomodoro_session("short_break", 300, "2026-12-15T09:25:00+05:30")
            .unwrap();

        let recent = storage.recent_pomodoro_sessions(10).unwrap();
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].id, id2);
        assert!(!recent[0].completed);
        assert!(recent[0].ended_at.is_none());
        assert_eq!(recent[1].id, id1);
        assert!(recent[1].completed);
        assert_eq!(recent[1].actual_secs, 1500);

        let limited = storage.recent_pomodoro_sessions(1).unwrap();
        assert_eq!(limited.len(), 1);
    }

    #[test]
    fn todos_toggle_reorder_and_delete() {
        let mut storage = Storage::open_in_memory().unwrap();

        let a = storage.add_todo("Task A").unwrap();
        let b = storage.add_todo("Task B").unwrap();
        let c = storage.add_todo("Task C").unwrap();

        let toggled = storage.toggle_todo(b.id).unwrap().unwrap();
        assert!(toggled.completed);
        assert!(toggled.completed_at.is_some());

        let untoggled = storage.toggle_todo(b.id).unwrap().unwrap();
        assert!(!untoggled.completed);
        assert!(untoggled.completed_at.is_none());

        assert!(storage.toggle_todo(9999).unwrap().is_none());

        storage.reorder_todos(&[c.id, a.id, b.id]).unwrap();
        let ordered = storage.list_todos().unwrap();
        assert_eq!(
            ordered.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![c.id, a.id, b.id]
        );

        assert!(storage.delete_todo(a.id).unwrap());
        assert!(!storage.delete_todo(a.id).unwrap());
        assert_eq!(storage.list_todos().unwrap().len(), 2);
    }

    #[test]
    fn notes_default_save_and_delete() {
        let storage = Storage::open_in_memory().unwrap();

        let note = storage.get_or_create_default_note().unwrap();
        assert_eq!(note.title, "Quick Note");
        assert_eq!(note.content, "");

        storage.save_note(note.id, "hello dexlet").unwrap();
        let reloaded = storage.get_or_create_default_note().unwrap();
        assert_eq!(reloaded.id, note.id);
        assert_eq!(reloaded.content, "hello dexlet");
        assert_eq!(storage.list_notes().unwrap().len(), 1);

        assert!(storage.delete_note(note.id).unwrap());
        assert!(!storage.delete_note(note.id).unwrap());
        assert!(storage.list_notes().unwrap().is_empty());
    }

    #[test]
    fn reminders_crud_and_firing() {
        let storage = Storage::open_in_memory().unwrap();

        let one_time = storage
            .add_reminder("Stand up", "2026-12-15T12:00:00+05:30", None)
            .unwrap();
        let daily = storage
            .add_reminder("Hydrate", "2026-12-15T13:00:00+05:30", Some("daily"))
            .unwrap();

        let toggled = storage.toggle_reminder(one_time.id).unwrap().unwrap();
        assert!(!toggled.enabled);
        let toggled = storage.toggle_reminder(one_time.id).unwrap().unwrap();
        assert!(toggled.enabled);

        storage
            .mark_reminder_fired(one_time.id, "2026-12-15T12:00:05+05:30", None, false)
            .unwrap();
        storage
            .mark_reminder_fired(
                daily.id,
                "2026-12-15T13:00:05+05:30",
                Some("2026-12-16T13:00:00+05:30"),
                true,
            )
            .unwrap();

        let all = storage.list_reminders().unwrap();
        // Two seeded defaults plus the two reminders added by this test.
        assert_eq!(all.len(), 4);
        assert_eq!(all[0].id, one_time.id);
        assert!(!all[0].enabled);
        assert_eq!(
            all[0].last_fired_at.as_deref(),
            Some("2026-12-15T12:00:05+05:30")
        );

        assert_eq!(all[1].id, daily.id);
        assert!(all[1].enabled);
        assert_eq!(all[1].trigger_at, "2026-12-16T13:00:00+05:30");

        assert!(storage.delete_reminder(one_time.id).unwrap());
        assert!(!storage.delete_reminder(one_time.id).unwrap());
        assert_eq!(storage.list_reminders().unwrap().len(), 3);
    }

    #[test]
    fn default_reminders_seed_once_for_fresh_and_upgraded_dbs() {
        let mut storage = Storage::open_in_memory().unwrap();
        let all = storage.list_reminders().unwrap();
        assert_eq!(all.len(), 2);
        let water = all.iter().find(|r| r.kind == ReminderKind::Water).unwrap();
        let brk = all.iter().find(|r| r.kind == ReminderKind::Break).unwrap();
        assert_eq!(water.title, "Drink water");
        assert_eq!(water.repeat_rule.as_deref(), Some("hourly_interval:60"));
        assert!(water.enabled);
        assert_eq!(brk.title, "Take a break");
        assert_eq!(brk.repeat_rule.as_deref(), Some("hourly_interval:60"));
        assert!(brk.enabled);
        // Staggered so both do not fire on the same second.
        assert_ne!(water.trigger_at, brk.trigger_at);

        // Re-running migration/seed never duplicates.
        storage.migrate().unwrap();
        assert_eq!(storage.list_reminders().unwrap().len(), 2);
        assert!(!storage.seed_default_reminders().unwrap());

        // Deleting a default must not bring it back.
        assert!(storage.delete_reminder(water.id).unwrap());
        storage.migrate().unwrap();
        let after = storage.list_reminders().unwrap();
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].kind, ReminderKind::Break);
    }

    #[test]
    fn migration_adds_kind_column_to_v1_reminders_table() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE reminders (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                trigger_at TEXT NOT NULL,
                repeat_rule TEXT,
                enabled INTEGER NOT NULL DEFAULT 1,
                last_fired_at TEXT
            );
            INSERT INTO reminders (title, trigger_at) VALUES ('Legacy', '2026-12-15T12:00:00+05:30');
            PRAGMA user_version = 1;",
        )
        .unwrap();
        let mut storage = Storage { conn };
        storage.migrate().unwrap();

        let all = storage.list_reminders().unwrap();
        let legacy = all.iter().find(|r| r.title == "Legacy").unwrap();
        assert_eq!(legacy.kind, ReminderKind::General);
        // Upgraded DBs also receive the one-time defaults.
        assert_eq!(all.len(), 3);
        let version: i64 = storage
            .connection()
            .query_row("PRAGMA user_version;", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn update_reminder_roundtrips_kind_and_schedule() {
        let storage = Storage::open_in_memory().unwrap();
        let created = storage
            .add_reminder_with_kind(
                "H2O",
                "2026-12-15T12:00:00+05:30",
                None,
                ReminderKind::Water,
            )
            .unwrap();
        assert_eq!(created.kind, ReminderKind::Water);

        let updated = storage
            .update_reminder(
                created.id,
                "Drink more",
                "2026-12-15T13:00:00+05:30",
                Some("hourly_interval:1"),
                ReminderKind::Break,
            )
            .unwrap()
            .unwrap();
        assert_eq!(updated.title, "Drink more");
        assert_eq!(updated.kind, ReminderKind::Break);
        assert_eq!(updated.repeat_rule.as_deref(), Some("hourly_interval:1"));
        assert_eq!(updated.trigger_at, "2026-12-15T13:00:00+05:30");
        assert!(updated.last_fired_at.is_none());
        assert!(storage
            .update_reminder(
                9999,
                "x",
                "2026-12-15T13:00:00+05:30",
                None,
                ReminderKind::General
            )
            .unwrap()
            .is_none());
    }

    #[test]
    fn audio_personality_and_roam_settings_persist_with_safe_fallbacks() {
        let mut storage = Storage::open_in_memory().unwrap();
        let defaults = storage.load_app_settings().unwrap();
        assert!(defaults.sound_enabled);
        assert_eq!(defaults.sound_volume, 45);
        assert_eq!(defaults.roam_interval_mins, 30);
        assert_eq!(defaults.pet_personality, PetPersonality::Balanced);

        let updated = AppSettings {
            sound_enabled: false,
            sound_volume: 75,
            roam_interval_mins: 20,
            pet_personality: PetPersonality::Playful,
            ..defaults
        };
        storage.save_app_settings(&updated).unwrap();
        let loaded = storage.load_app_settings().unwrap();
        assert!(!loaded.sound_enabled);
        assert_eq!(loaded.sound_volume, 75);
        assert_eq!(loaded.roam_interval_mins, 20);
        assert_eq!(loaded.pet_personality, PetPersonality::Playful);

        // Corrupt values from older/manual edits fall back safely.
        storage.set_setting(KEY_ROAM_INTERVAL_MINS, "17").unwrap();
        storage.set_setting(KEY_PET_PERSONALITY, "chaotic").unwrap();
        storage.set_setting(KEY_SOUND_VOLUME, "250").unwrap();
        let safe = storage.load_app_settings().unwrap();
        assert_eq!(safe.roam_interval_mins, 30);
        assert_eq!(safe.pet_personality, PetPersonality::Balanced);
        assert_eq!(safe.sound_volume, 100);
    }
}
