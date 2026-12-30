//! Screen-time usage tracker with idle cutoff and short-switch coalescing.

use std::time::{Duration, Instant};

use chrono::{DateTime, Local};

use crate::db::Storage;
use crate::error::CoreResult;
use crate::models::AppSettings;
use crate::platform::{ActiveWindowInfo, PlatformTracker};

/// Minimum duration (in seconds) required before a foreground session is persisted.
/// Rapid Alt-Tab switches shorter than this threshold are discarded.
pub const MIN_SESSION_SECS: u64 = 3;

/// Idle duration threshold (in seconds) that triggers deep `Sleep` mood.
pub const DEEP_SLEEP_IDLE_SECS: u64 = 600;

/// Executable filenames excluded from screen-time tracking so Dexlet never
/// counts its own overlay or dashboard windows in Screen Time analytics.
pub const EXCLUDED_SELF_EXES: [&str; 2] = ["dexlet-overlay.exe", "dexlet-ui.exe"];

/// Snapshot returned by [`UsageTracker::tick`] on each 1 Hz polling cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackerStatus {
    pub active_window: Option<ActiveWindowInfo>,
    pub idle_duration: Duration,
    pub is_idle: bool,
    pub is_deep_sleep: bool,
    pub is_coding_app: bool,
    pub is_fullscreen: bool,
    pub current_session_secs: u64,
}

#[derive(Debug)]
struct PendingSession {
    app_exe: String,
    app_display_name: String,
    started_at: DateTime<Local>,
    started_mono: Instant,
    ended_at: DateTime<Local>,
    duration_secs: u64,
    db_row_id: Option<i64>,
}

/// Tracks active foreground application sessions, enforces idle cutoffs, and
/// coalesces transient window switches before persisting to SQLite.
#[derive(Debug, Default)]
pub struct UsageTracker {
    current: Option<PendingSession>,
}

impl UsageTracker {
    /// Create a new [`UsageTracker`] with no active session.
    pub fn new() -> Self {
        Self { current: None }
    }

    /// Execute one tracking tick using the current monotonic and wall clocks.
    pub fn tick(
        &mut self,
        tracker: &dyn PlatformTracker,
        storage: &Storage,
        settings: &AppSettings,
    ) -> CoreResult<TrackerStatus> {
        self.tick_at(Instant::now(), Local::now(), tracker, storage, settings)
    }

    /// Execute one tracking tick with explicit monotonic and wall-clock timestamps.
    pub fn tick_at(
        &mut self,
        now_mono: Instant,
        now_wall: DateTime<Local>,
        tracker: &dyn PlatformTracker,
        storage: &Storage,
        settings: &AppSettings,
    ) -> CoreResult<TrackerStatus> {
        let idle_duration = tracker.idle_duration();
        let is_fullscreen = tracker.is_foreground_fullscreen();
        let idle_threshold = Duration::from_secs(settings.idle_threshold_secs);

        if idle_duration >= idle_threshold {
            self.flush(storage)?;
            return Ok(TrackerStatus {
                active_window: None,
                idle_duration,
                is_idle: true,
                is_deep_sleep: idle_duration >= Duration::from_secs(DEEP_SLEEP_IDLE_SECS),
                is_coding_app: false,
                is_fullscreen,
                current_session_secs: 0,
            });
        }

        let Some(active) = tracker.active_window() else {
            self.flush(storage)?;
            return Ok(TrackerStatus {
                active_window: None,
                idle_duration,
                is_idle: false,
                is_deep_sleep: false,
                is_coding_app: false,
                is_fullscreen,
                current_session_secs: 0,
            });
        };

        if is_excluded_self_executable(&active.exe_name) {
            self.flush(storage)?;
            return Ok(TrackerStatus {
                active_window: None,
                idle_duration,
                is_idle: false,
                is_deep_sleep: false,
                is_coding_app: false,
                is_fullscreen,
                current_session_secs: 0,
            });
        }

        let is_coding_app = is_coding_executable(&active.exe_name, &settings.coding_apps);

        let same_app = self
            .current
            .as_ref()
            .is_some_and(|session| session.app_exe == active.exe_name);

        let current_session_secs = if same_app {
            if let Some(session) = self.current.as_mut() {
                session.ended_at = now_wall;
                session.duration_secs = now_mono
                    .saturating_duration_since(session.started_mono)
                    .as_secs();

                if session.duration_secs >= MIN_SESSION_SECS {
                    let row_id = storage.insert_or_extend_usage_session(
                        session.db_row_id,
                        &session.app_exe,
                        &session.app_display_name,
                        &session.started_at.to_rfc3339(),
                        &session.ended_at.to_rfc3339(),
                        session.duration_secs,
                    )?;
                    session.db_row_id = Some(row_id);
                }

                session.duration_secs
            } else {
                0
            }
        } else {
            self.flush(storage)?;
            self.current = Some(PendingSession {
                app_exe: active.exe_name.clone(),
                app_display_name: active.display_name.clone(),
                started_at: now_wall,
                started_mono: now_mono,
                ended_at: now_wall,
                duration_secs: 0,
                db_row_id: None,
            });
            0
        };

        Ok(TrackerStatus {
            active_window: Some(active),
            idle_duration,
            is_idle: false,
            is_deep_sleep: false,
            is_coding_app,
            is_fullscreen,
            current_session_secs,
        })
    }

    /// Flush the current open session to SQLite if its duration meets
    /// [`MIN_SESSION_SECS`], discarding shorter transient switches.
    pub fn flush(&mut self, storage: &Storage) -> CoreResult<()> {
        let Some(session) = self.current.take() else {
            return Ok(());
        };

        if session.duration_secs >= MIN_SESSION_SECS {
            storage.insert_or_extend_usage_session(
                session.db_row_id,
                &session.app_exe,
                &session.app_display_name,
                &session.started_at.to_rfc3339(),
                &session.ended_at.to_rfc3339(),
                session.duration_secs,
            )?;
        }

        Ok(())
    }
}

/// Returns `true` if `exe_name` matches any configured developer tool
/// (case-insensitive). Names are compared without the `.exe` suffix and with
/// separators removed, so `Antigravity IDE.exe`, `antigravity.exe`, and
/// `AntigravityIDE` all match each other.
pub fn is_coding_executable(exe_name: &str, coding_apps: &[String]) -> bool {
    let target = normalize_executable_key(exe_name);
    if target.is_empty() {
        return false;
    }
    coding_apps.iter().any(|candidate| {
        let key = normalize_executable_key(candidate);
        !key.is_empty() && key == target
    })
}

/// Normalize an executable name for tolerant matching: lowercase, drop `.exe`,
/// and strip spaces, hyphens, underscores, and dots.
pub fn normalize_executable_key(exe_name: &str) -> String {
    let lower = exe_name.trim().to_ascii_lowercase();
    let trimmed = lower.strip_suffix(".exe").unwrap_or(&lower);
    trimmed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Returns `true` if `exe_name` is one of Dexlet's own executables
/// (`dexlet-overlay.exe` or `dexlet-ui.exe`, case-insensitive).
pub fn is_excluded_self_executable(exe_name: &str) -> bool {
    EXCLUDED_SELF_EXES
        .iter()
        .any(|excluded| excluded.eq_ignore_ascii_case(exe_name))
}

/// Returns `true` if a persisted usage row belongs to Dexlet itself, by
/// executable filename or by display name (`dexlet overlay`, `dexlet ui`).
pub fn is_excluded_self_identity(exe_name: &str, display_name: &str) -> bool {
    if is_excluded_self_executable(exe_name.trim()) {
        return true;
    }
    let exe_key = normalize_executable_key(exe_name);
    if exe_key == "dexletoverlay" || exe_key == "dexletui" {
        return true;
    }
    let display = display_name.trim().to_ascii_lowercase();
    matches!(
        display.as_str(),
        "dexlet" | "dexlet overlay" | "dexlet ui" | "dexlet-overlay" | "dexlet-ui"
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use chrono::TimeZone;

    use super::*;

    struct MockState {
        window: Option<ActiveWindowInfo>,
        idle: Duration,
        fullscreen: bool,
    }

    struct MockTracker {
        state: Mutex<MockState>,
    }

    impl MockTracker {
        fn new(window: Option<(&str, &str)>, idle_secs: u64) -> Self {
            Self {
                state: Mutex::new(MockState {
                    window: window.map(|(exe, name)| ActiveWindowInfo {
                        exe_name: exe.to_owned(),
                        display_name: name.to_owned(),
                    }),
                    idle: Duration::from_secs(idle_secs),
                    fullscreen: false,
                }),
            }
        }

        fn set_window(&self, window: Option<(&str, &str)>) {
            self.state.lock().unwrap().window = window.map(|(exe, name)| ActiveWindowInfo {
                exe_name: exe.to_owned(),
                display_name: name.to_owned(),
            });
        }

        fn set_idle_secs(&self, secs: u64) {
            self.state.lock().unwrap().idle = Duration::from_secs(secs);
        }
    }

    impl PlatformTracker for MockTracker {
        fn active_window(&self) -> Option<ActiveWindowInfo> {
            self.state.lock().unwrap().window.clone()
        }

        fn idle_duration(&self) -> Duration {
            self.state.lock().unwrap().idle
        }

        fn cursor_position(&self) -> Option<(i32, i32)> {
            Some((100, 100))
        }

        fn is_foreground_fullscreen(&self) -> bool {
            self.state.lock().unwrap().fullscreen
        }
    }

    fn fixed_wall(hour: u32, min: u32, sec: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, 15, hour, min, sec)
            .single()
            .unwrap()
    }

    fn row_count(storage: &Storage) -> i64 {
        storage
            .connection()
            .query_row("SELECT COUNT(*) FROM app_usage_sessions", [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    #[test]
    fn active_window_extends_single_session_row() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default();
        let mock = MockTracker::new(Some(("Code.exe", "Visual Studio Code")), 0);
        let mut tracker = UsageTracker::new();
        let t0 = Instant::now();

        let s0 = tracker
            .tick_at(t0, fixed_wall(9, 0, 0), &mock, &storage, &settings)
            .unwrap();
        assert_eq!(s0.current_session_secs, 0);
        assert_eq!(row_count(&storage), 0);

        let s4 = tracker
            .tick_at(
                t0 + Duration::from_secs(4),
                fixed_wall(9, 0, 4),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert_eq!(s4.current_session_secs, 4);
        assert_eq!(row_count(&storage), 1);

        let s10 = tracker
            .tick_at(
                t0 + Duration::from_secs(10),
                fixed_wall(9, 0, 10),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert_eq!(s10.current_session_secs, 10);
        assert_eq!(row_count(&storage), 1);

        let summary = storage.daily_usage_summary("2026-12-15").unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].app_exe, "Code.exe");
        assert_eq!(summary[0].total_secs, 10);
    }

    #[test]
    fn rapid_switches_under_three_seconds_are_discarded() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default();
        let mock = MockTracker::new(Some(("firefox.exe", "Firefox")), 0);
        let mut tracker = UsageTracker::new();
        let t0 = Instant::now();

        tracker
            .tick_at(t0, fixed_wall(10, 0, 0), &mock, &storage, &settings)
            .unwrap();
        tracker
            .tick_at(
                t0 + Duration::from_secs(2),
                fixed_wall(10, 0, 2),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();

        // Switch away after only 2 seconds.
        mock.set_window(Some(("Code.exe", "Visual Studio Code")));
        tracker
            .tick_at(
                t0 + Duration::from_secs(2),
                fixed_wall(10, 0, 2),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert_eq!(row_count(&storage), 0);

        // Stay on Code.exe for 5 seconds.
        tracker
            .tick_at(
                t0 + Duration::from_secs(7),
                fixed_wall(10, 0, 7),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        tracker.flush(&storage).unwrap();

        let summary = storage.daily_usage_summary("2026-12-15").unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].app_exe, "Code.exe");
        assert_eq!(summary[0].total_secs, 5);
    }

    #[test]
    fn idle_threshold_closes_session_and_detects_deep_sleep() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default(); // 180s idle threshold
        let mock = MockTracker::new(Some(("Code.exe", "Visual Studio Code")), 0);
        let mut tracker = UsageTracker::new();
        let t0 = Instant::now();

        tracker
            .tick_at(t0, fixed_wall(11, 0, 0), &mock, &storage, &settings)
            .unwrap();
        tracker
            .tick_at(
                t0 + Duration::from_secs(12),
                fixed_wall(11, 0, 12),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();

        // Cross the 180s idle threshold.
        mock.set_idle_secs(180);
        let idle_status = tracker
            .tick_at(
                t0 + Duration::from_secs(192),
                fixed_wall(11, 3, 12),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert!(idle_status.is_idle);
        assert!(!idle_status.is_deep_sleep);
        assert_eq!(idle_status.current_session_secs, 0);

        // Cross the 600s deep sleep threshold.
        mock.set_idle_secs(600);
        let sleep_status = tracker
            .tick_at(
                t0 + Duration::from_secs(612),
                fixed_wall(11, 10, 12),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert!(sleep_status.is_idle);
        assert!(sleep_status.is_deep_sleep);

        // Verify screen time stopped accruing at 12 seconds.
        let summary = storage.daily_usage_summary("2026-12-15").unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].total_secs, 12);

        // Input resumes -> starts a fresh session.
        mock.set_idle_secs(0);
        let resumed = tracker
            .tick_at(
                t0 + Duration::from_secs(620),
                fixed_wall(11, 10, 20),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert!(!resumed.is_idle);
        assert!(!resumed.is_deep_sleep);
        assert_eq!(resumed.current_session_secs, 0);

        tracker
            .tick_at(
                t0 + Duration::from_secs(625),
                fixed_wall(11, 10, 25),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert_eq!(row_count(&storage), 2);
        let summary = storage.daily_usage_summary("2026-12-15").unwrap();
        assert_eq!(summary[0].total_secs, 17);
    }

    #[test]
    fn coding_executable_detection_is_case_insensitive() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default();
        let mock = MockTracker::new(Some(("Code.exe", "Visual Studio Code")), 0);
        let mut tracker = UsageTracker::new();
        let t0 = Instant::now();

        let code = tracker
            .tick_at(t0, fixed_wall(12, 0, 0), &mock, &storage, &settings)
            .unwrap();
        assert!(code.is_coding_app);

        mock.set_window(Some(("windowsterminal.exe", "Windows Terminal")));
        let term = tracker
            .tick_at(
                t0 + Duration::from_secs(1),
                fixed_wall(12, 0, 1),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert!(term.is_coding_app);

        mock.set_window(Some(("chrome.exe", "Google Chrome")));
        let browser = tracker
            .tick_at(
                t0 + Duration::from_secs(2),
                fixed_wall(12, 0, 2),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert!(!browser.is_coding_app);
    }

    #[test]
    fn antigravity_ide_variants_are_detected_as_coding_apps() {
        let settings = AppSettings::default();
        assert!(is_coding_executable(
            "antigravity.exe",
            &settings.coding_apps
        ));
        assert!(is_coding_executable(
            "AntigravityIDE.exe",
            &settings.coding_apps
        ));
        assert!(is_coding_executable(
            "ANTIGRAVITY.exe",
            &settings.coding_apps
        ));
        assert!(is_coding_executable(
            "Antigravity IDE",
            &settings.coding_apps
        ));
        assert!(is_coding_executable("code", &settings.coding_apps));
        assert!(!is_coding_executable("chrome.exe", &settings.coding_apps));
        assert!(!is_coding_executable("", &settings.coding_apps));

        assert!(is_excluded_self_identity("dexlet-overlay.exe", ""));
        assert!(is_excluded_self_identity("whatever.exe", "Dexlet Overlay"));
        assert!(is_excluded_self_identity("any.exe", "DEXLET UI"));
        assert!(!is_excluded_self_identity("Code.exe", "Visual Studio Code"));
    }

    #[test]
    fn self_executables_are_excluded_from_tracking() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default();
        let mock = MockTracker::new(Some(("Code.exe", "Visual Studio Code")), 0);
        let mut tracker = UsageTracker::new();
        let t0 = Instant::now();

        // Track 5 seconds of a real app first.
        tracker
            .tick_at(t0, fixed_wall(13, 0, 0), &mock, &storage, &settings)
            .unwrap();
        tracker
            .tick_at(
                t0 + Duration::from_secs(5),
                fixed_wall(13, 0, 5),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();

        // Switch to dexlet-overlay.exe (mixed case) for 30 seconds -> flushes Code.exe, logs nothing for overlay.
        mock.set_window(Some(("Dexlet-Overlay.EXE", "Dexlet")));
        let s_overlay = tracker
            .tick_at(
                t0 + Duration::from_secs(6),
                fixed_wall(13, 0, 6),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert!(s_overlay.active_window.is_none());
        assert_eq!(s_overlay.current_session_secs, 0);
        let _ = tracker
            .tick_at(
                t0 + Duration::from_secs(36),
                fixed_wall(13, 0, 36),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();

        // Switch to dexlet-ui.exe for 20 seconds -> still logs nothing.
        mock.set_window(Some(("DEXLET-UI.exe", "Dexlet UI")));
        let s_ui = tracker
            .tick_at(
                t0 + Duration::from_secs(37),
                fixed_wall(13, 0, 37),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        assert!(s_ui.active_window.is_none());
        assert_eq!(s_ui.current_session_secs, 0);
        let _ = tracker
            .tick_at(
                t0 + Duration::from_secs(57),
                fixed_wall(13, 0, 57),
                &mock,
                &storage,
                &settings,
            )
            .unwrap();
        tracker.flush(&storage).unwrap();

        let summary = storage.daily_usage_summary("2026-12-15").unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].app_exe, "Code.exe");
        assert_eq!(summary[0].total_secs, 5);
        assert!(is_excluded_self_executable("dexlet-overlay.exe"));
        assert!(is_excluded_self_executable("dexlet-ui.exe"));
        assert!(!is_excluded_self_executable("Code.exe"));
    }
}
