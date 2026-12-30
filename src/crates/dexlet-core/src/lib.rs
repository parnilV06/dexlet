//! Shared domain logic, visual tokens, persistence, activity tracking, timers,
//! reminders, local IPC, and error types for Dexlet.

pub mod db;
pub mod error;
pub mod ipc;
pub mod models;
pub mod palette;
pub mod platform;
pub mod pomodoro;
pub mod reminders;
pub mod tracker;

pub use db::Storage;
pub use error::{CoreError, CoreResult};
pub use ipc::{
    decode_message, encode_message, send_ipc_message, IpcMessage, IpcServer, DEFAULT_PIPE_NAME,
    UI_PIPE_NAME,
};
pub use models::{
    normalize_roam_interval_mins, AppSettings, AppUsageSummary, DashboardTab, Note, PetPersonality,
    PetProfile, PetReaction, PomodoroCommand, PomodoroSessionRecord, PreviewKind, Reminder,
    ReminderKind, SoundCue, TodoItem, ToggleHotkey, ROAM_INTERVAL_PRESETS,
};
pub use platform::{default_platform_tracker, ActiveWindowInfo, PlatformTracker};
pub use pomodoro::{PomodoroEngine, PomodoroEvent, PomodoroPhase};
pub use reminders::ReminderScheduler;
pub use tracker::{TrackerStatus, UsageTracker};
