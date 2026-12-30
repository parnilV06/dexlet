//! Core domain DTOs shared across `dexlet-core`, `dexlet-overlay`, and `dexlet-ui`.

use serde::{Deserialize, Serialize};

/// Persisted mascot identity and screen anchor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PetProfile {
    pub id: i64,
    pub name: String,
    pub anchor_x: i32,
    pub anchor_y: i32,
    pub created_at: String,
}

/// User-configurable application settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub idle_threshold_secs: u64,
    pub pomodoro_focus_secs: u64,
    pub pomodoro_short_break_secs: u64,
    pub pomodoro_long_break_secs: u64,
    pub hide_in_fullscreen: bool,
    pub coding_apps: Vec<String>,
    pub distraction_apps: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            idle_threshold_secs: 180,
            pomodoro_focus_secs: 25 * 60,
            pomodoro_short_break_secs: 5 * 60,
            pomodoro_long_break_secs: 15 * 60,
            hide_in_fullscreen: true,
            coding_apps: vec![
                "Code.exe".to_owned(),
                "devenv.exe".to_owned(),
                "WindowsTerminal.exe".to_owned(),
                "alacritty.exe".to_owned(),
                "wezterm-gui.exe".to_owned(),
                "idea64.exe".to_owned(),
                "rustrover64.exe".to_owned(),
                "antigravity.exe".to_owned(),
                "antigravityide.exe".to_owned(),
                "zed.exe".to_owned(),
                "sublime_text.exe".to_owned(),
            ],
            distraction_apps: Vec::new(),
        }
    }
}

/// Aggregated screen-time usage per application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppUsageSummary {
    pub app_exe: String,
    pub app_display_name: String,
    pub total_secs: u64,
}

/// Recorded Pomodoro focus or break session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PomodoroSessionRecord {
    pub id: i64,
    pub phase: String,
    pub planned_secs: u64,
    pub actual_secs: u64,
    pub completed: bool,
    pub started_at: String,
    pub ended_at: Option<String>,
}

/// Task item managed in the To-Do view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    pub sort_order: i64,
    pub created_at: String,
    pub completed_at: Option<String>,
}

/// Scratchpad note stored in SQLite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub updated_at: String,
}

/// One-time or recurring reminder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reminder {
    pub id: i64,
    pub title: String,
    pub trigger_at: String,
    pub repeat_rule: Option<String>,
    pub enabled: bool,
    pub last_fired_at: Option<String>,
}

/// Navigation tabs exposed by `dexlet-ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DashboardTab {
    ScreenTime,
    Pomodoro,
    Todos,
    Notepad,
    Reminders,
    Settings,
}

impl DashboardTab {
    /// Short CLI slug accepted by `dexlet-ui --tab <slug>`.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::ScreenTime => "stats",
            Self::Pomodoro => "focus",
            Self::Todos => "tasks",
            Self::Notepad => "notes",
            Self::Reminders => "reminders",
            Self::Settings => "settings",
        }
    }

    /// Parse a CLI slug (including legacy aliases) into a [`DashboardTab`].
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim().to_ascii_lowercase().as_str() {
            "stats" | "screen_time" => Some(Self::ScreenTime),
            "focus" | "pomodoro" => Some(Self::Pomodoro),
            "tasks" | "todos" => Some(Self::Todos),
            "notes" | "notepad" => Some(Self::Notepad),
            "reminders" => Some(Self::Reminders),
            "settings" => Some(Self::Settings),
            _ => None,
        }
    }
}

/// Focus timer commands sent from `dexlet-ui` to the resident overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroCommand {
    Start,
    Pause,
    Resume,
    Skip,
    Reset,
    Toggle,
}

/// Transient mascot reactions triggered from `dexlet-ui` or background schedulers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetReaction {
    TaskComplete,
    ReminderPing,
    SkepticalCheck,
    OverdueAlert,
}
