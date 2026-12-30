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

/// Preset intervals (minutes) for autonomous glides and tricks.
pub const ROAM_INTERVAL_PRESETS: [u32; 4] = [10, 20, 30, 60];

/// Personality / activity level controlling idle expression cadence, amplitude,
/// trick variety, roam cadence multiplier, and passive SFX behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PetPersonality {
    Serious,
    #[default]
    Balanced,
    Playful,
}

impl PetPersonality {
    /// Every selectable personality, in display order.
    pub const ALL: [Self; 3] = [Self::Serious, Self::Balanced, Self::Playful];

    /// Stable string stored in the SQLite `settings` table.
    pub const fn as_setting(self) -> &'static str {
        match self {
            Self::Serious => "serious",
            Self::Balanced => "balanced",
            Self::Playful => "playful",
        }
    }

    /// Parse a stored personality; unknown values fall back to `Balanced`.
    pub fn from_setting(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "serious" => Self::Serious,
            "playful" => Self::Playful,
            _ => Self::Balanced,
        }
    }

    /// Human-readable label shown in Settings.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Serious => "Serious",
            Self::Balanced => "Balanced",
            Self::Playful => "Playful",
        }
    }

    /// Concise 1-line summary shown beneath the personality picker.
    pub const fn summary(self) -> &'static str {
        match self {
            Self::Serious => "Subtle glances · Quiet during focus",
            Self::Balanced => "Warm idle expressions · All tricks",
            Self::Playful => "Frequent lively expressions · More tricks",
        }
    }

    /// Idle micro-expression scheduling interval `(min_secs, max_secs)`.
    pub const fn idle_interval_secs_range(self) -> (u64, u64) {
        match self {
            Self::Serious => (90, 150),
            Self::Balanced => (18, 35),
            Self::Playful => (8, 18),
        }
    }

    /// Multiplier applied to expression motion amplitudes.
    pub const fn amplitude_scale(self) -> f32 {
        match self {
            Self::Serious => 0.75,
            Self::Balanced => 1.0,
            Self::Playful => 1.25,
        }
    }

    /// Multiplier applied to the configured roam/trick interval.
    pub const fn roam_interval_mult(self) -> f32 {
        match self {
            Self::Serious => 2.0,
            Self::Balanced => 1.0,
            Self::Playful => 0.55,
        }
    }

    /// Returns `false` for passive chirp/takeoff sounds in `Serious` mode.
    pub const fn allows_passive_sfx(self) -> bool {
        !matches!(self, Self::Serious)
    }

    /// Returns `true` when playful tricks (`PeekABoo`, `SkyLoop`) are allowed.
    pub const fn allows_playful_tricks(self) -> bool {
        !matches!(self, Self::Serious)
    }
}

/// Procedural micro-sound cues synthesized in `dexlet-overlay`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoundCue {
    TaskComplete,
    NoteAdded,
    ReminderGeneral,
    ReminderWater,
    ReminderBreak,
    Glide,
    FocusComplete,
    PetPlayful,
}

impl SoundCue {
    /// Passive cues obey Focus, sleep, hidden, fullscreen, and `Serious` mutes.
    pub const fn is_passive(self) -> bool {
        matches!(self, Self::Glide | Self::PetPlayful)
    }

    /// User-priority cues bypass the short cooldown debounce.
    pub const fn bypasses_cooldown(self) -> bool {
        matches!(
            self,
            Self::TaskComplete
                | Self::FocusComplete
                | Self::ReminderGeneral
                | Self::ReminderWater
                | Self::ReminderBreak
                | Self::NoteAdded
        )
    }
}

fn default_true() -> bool {
    true
}

fn default_sound_volume() -> u8 {
    45
}

fn default_roam_interval_mins() -> u32 {
    30
}

/// Normalize a user-supplied roam cadence to one of the supported presets.
pub fn normalize_roam_interval_mins(raw: u32) -> u32 {
    match raw {
        10 | 20 | 30 | 60 => raw,
        _ => default_roam_interval_mins(),
    }
}

/// User-configurable application settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub idle_threshold_secs: u64,
    pub pomodoro_focus_secs: u64,
    pub pomodoro_short_break_secs: u64,
    pub pomodoro_long_break_secs: u64,
    pub hide_in_fullscreen: bool,
    /// Periodic autonomous desktop glide/trick while idle (skipped in Calm mode).
    pub idle_roam_enabled: bool,
    /// Target minutes between autonomous glides/tricks (`10`, `20`, `30`, `60`).
    #[serde(default = "default_roam_interval_mins")]
    pub roam_interval_mins: u32,
    /// Personality / activity level controlling cadence, amplitude, and tricks.
    #[serde(default)]
    pub pet_personality: PetPersonality,
    /// Master toggle for procedural micro sound effects.
    #[serde(default = "default_true")]
    pub sound_enabled: bool,
    /// Micro sound volume (`0..=100`).
    #[serde(default = "default_sound_volume")]
    pub sound_volume: u8,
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
            idle_roam_enabled: true,
            roam_interval_mins: default_roam_interval_mins(),
            pet_personality: PetPersonality::default(),
            sound_enabled: true,
            sound_volume: default_sound_volume(),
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

/// Visual style and animation used when a reminder fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReminderKind {
    #[default]
    General,
    Water,
    Break,
}

impl ReminderKind {
    /// Every selectable style, in display order.
    pub const ALL: [Self; 3] = [Self::General, Self::Water, Self::Break];

    /// Stable string stored in the SQLite `reminders.kind` column.
    pub const fn as_setting(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Water => "water",
            Self::Break => "break",
        }
    }

    /// Parse a stored kind; unknown values fall back to `general`.
    pub fn from_setting(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "water" => Self::Water,
            "break" => Self::Break,
            _ => Self::General,
        }
    }

    /// Human-readable label shown in the reminder composer and list rows.
    pub const fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Water => "Water",
            Self::Break => "Break",
        }
    }
}

/// One-time or recurring reminder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reminder {
    pub id: i64,
    pub title: String,
    pub kind: ReminderKind,
    pub trigger_at: String,
    pub repeat_rule: Option<String>,
    pub enabled: bool,
    pub last_fired_at: Option<String>,
}

/// Global show/hide shortcut presets for the resident overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToggleHotkey {
    #[default]
    CtrlAltD,
    CtrlAltSpace,
    AltShiftD,
    CtrlShiftX,
    Off,
}

impl ToggleHotkey {
    /// Every selectable preset, in display order.
    pub const ALL: [Self; 5] = [
        Self::CtrlAltD,
        Self::CtrlAltSpace,
        Self::AltShiftD,
        Self::CtrlShiftX,
        Self::Off,
    ];

    /// Stable string stored in the SQLite `settings` table.
    pub const fn as_setting(self) -> &'static str {
        match self {
            Self::CtrlAltD => "ctrl+alt+d",
            Self::CtrlAltSpace => "ctrl+alt+space",
            Self::AltShiftD => "alt+shift+d",
            Self::CtrlShiftX => "ctrl+shift+x",
            Self::Off => "off",
        }
    }

    /// Parse a stored setting value; unknown or empty values fall back to `Ctrl+Alt+D`.
    pub fn from_setting(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "ctrl+alt+space" => Self::CtrlAltSpace,
            "alt+shift+d" => Self::AltShiftD,
            "ctrl+shift+x" => Self::CtrlShiftX,
            "off" => Self::Off,
            _ => Self::CtrlAltD,
        }
    }

    /// Human-readable label shown in Settings and the tray menu.
    pub const fn label(self) -> &'static str {
        match self {
            Self::CtrlAltD => "Ctrl+Alt+D",
            Self::CtrlAltSpace => "Ctrl+Alt+Space",
            Self::AltShiftD => "Alt+Shift+D",
            Self::CtrlShiftX => "Ctrl+Shift+X",
            Self::Off => "Off",
        }
    }

    /// Returns `true` when the shortcut is disabled.
    pub const fn is_off(self) -> bool {
        matches!(self, Self::Off)
    }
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

/// Live Preview buttons in Settings that exercise animations on the pet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviewKind {
    Water,
    Break,
    Glide,
    Peek,
    Loop,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_hotkey_settings_roundtrip() {
        assert_eq!(ToggleHotkey::default(), ToggleHotkey::CtrlAltD);
        for preset in ToggleHotkey::ALL {
            assert_eq!(ToggleHotkey::from_setting(preset.as_setting()), preset);
            assert_eq!(preset.is_off(), preset == ToggleHotkey::Off);
            assert!(!preset.label().is_empty());
        }
        // Unknown or empty values fall back to the default shortcut.
        assert_eq!(ToggleHotkey::from_setting(""), ToggleHotkey::CtrlAltD);
        assert_eq!(ToggleHotkey::from_setting("bogus"), ToggleHotkey::CtrlAltD);
        assert_eq!(
            ToggleHotkey::from_setting("  Ctrl+Alt+Space "),
            ToggleHotkey::CtrlAltSpace
        );
        assert_eq!(ToggleHotkey::Off.label(), "Off");
        assert_eq!(ToggleHotkey::CtrlShiftX.label(), "Ctrl+Shift+X");
    }

    #[test]
    fn pet_personality_roundtrip_and_scaling() {
        assert_eq!(PetPersonality::default(), PetPersonality::Balanced);
        for p in PetPersonality::ALL {
            assert_eq!(PetPersonality::from_setting(p.as_setting()), p);
            assert!(!p.label().is_empty());
            assert!(!p.summary().is_empty());
            let (lo, hi) = p.idle_interval_secs_range();
            assert!(lo < hi);
        }
        assert_eq!(
            PetPersonality::from_setting("unknown"),
            PetPersonality::Balanced
        );
        assert!(!PetPersonality::Serious.allows_passive_sfx());
        assert!(!PetPersonality::Serious.allows_playful_tricks());
        assert!(PetPersonality::Balanced.allows_passive_sfx());
        assert!(PetPersonality::Playful.allows_playful_tricks());
        assert_eq!(normalize_roam_interval_mins(10), 10);
        assert_eq!(normalize_roam_interval_mins(999), 30);
    }
}
