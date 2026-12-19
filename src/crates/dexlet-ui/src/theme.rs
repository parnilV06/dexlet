//! Locked Aurora theme mapped onto `cpui::Theme`, plus formatting & filter helpers.

use cpui::{Color, Theme};
use dexlet_core::palette::{AURORA_MINT, ICE_MINT_MIST, MIDNIGHT_ABYSS, OCEANIC_SLATE};
use dexlet_core::PomodoroSessionRecord;

/// Convert a locked `[r, g, b, a]` palette token to `cpui::Color`.
pub const fn rgba_color(c: [u8; 4]) -> Color {
    Color {
        r: c[0] as f32 / 255.0,
        g: c[1] as f32 / 255.0,
        b: c[2] as f32 / 255.0,
        a: c[3] as f32 / 255.0,
    }
}

/// Midnight Abyss (`#061826`) primary canvas.
pub const MIDNIGHT: Color = rgba_color(MIDNIGHT_ABYSS);

/// Deep elevated card/sidebar surface (`#0C2131`) paired with Oceanic Slate (`#173247`).
pub const SURFACE_ELEVATED: Color = Color::hex(0x0C2131);

/// Oceanic Slate (`#173247`) raised controls & sidebar fill.
pub const SLATE: Color = rgba_color(OCEANIC_SLATE);

/// Aurora Mint (`#2AEAB9`) primary accent.
pub const MINT: Color = rgba_color(AURORA_MINT);

/// Ice Mint Mist (`#CBEFEB`) primary text.
pub const MIST: Color = rgba_color(ICE_MINT_MIST);

/// Soft desaturated slate-teal secondary text.
pub const MUTED_TEXT: Color = Color::hex(0x89ABA8);

/// Subtle hairline border color.
pub const HAIRLINE: Color = MINT.alpha(0.14);

/// Build Dexlet's locked Aurora dark [`Theme`] for `cpui`.
pub fn aurora_theme() -> Theme {
    Theme {
        background: MIDNIGHT,
        foreground: MIST,
        surface: SURFACE_ELEVATED,
        muted: SLATE,
        muted_foreground: MUTED_TEXT,
        border: HAIRLINE,
        border_strong: MINT.alpha(0.35),
        accent: MINT,
        accent_hover: Color::hex(0x52F0C8),
        accent_active: Color::hex(0x1EC89E),
        accent_foreground: MIDNIGHT,
        switch_thumb_off: MIST,
        secondary: SLATE,
        secondary_foreground: MIST,
        danger: Color::hex(0xEF6464),
        danger_hover: Color::hex(0xF48181),
        danger_active: Color::hex(0xD94B4B),
        danger_foreground: MIDNIGHT,
        success: MINT,
        success_foreground: MIDNIGHT,
        warning: Color::hex(0xE8C266),
        warning_foreground: MIDNIGHT,
        ring: MINT.alpha(0.38),
        shadow: Color::hex(0x000000).alpha(0.38),
        scrim: MIDNIGHT.alpha(0.70),
        tooltip: SLATE,
        tooltip_foreground: MIST,
        selection: MINT.alpha(0.28),
        font_size: 14.0,
        font_size_sm: 12.0,
        font_size_heading: 17.0,
        font_size_title: 22.0,
        radius_sm: 6.0,
        radius: 8.0,
        radius_lg: 12.0,
        control_height_sm: 28.0,
        control_height: 34.0,
        control_height_lg: 40.0,
        row_height: 34.0,
        spacing: 8.0,
        ..Theme::dark()
    }
}

/// Format a duration in seconds as `Xh Ym`, `Ym`, or `Ys`.
pub fn format_duration_hm(secs: u64) -> String {
    if secs == 0 {
        return "0m".to_owned();
    }
    if secs < 60 {
        return format!("{secs}s");
    }
    let total_mins = secs / 60;
    let hours = total_mins / 60;
    let mins = total_mins % 60;
    if hours == 0 {
        format!("{mins}m")
    } else {
        format!("{hours}h {mins}m")
    }
}

/// Format a countdown duration in seconds as tabular `MM:SS`.
pub fn format_mm_ss(secs: u64) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins:02}:{rem:02}")
}

/// Compute a clamped `0.0..=1.0` ratio for `part / total`.
pub fn percentage_ratio(part: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (part as f64 / total as f64).clamp(0.0, 1.0)
    }
}

/// Format `part / total` as a rounded integer percentage string (e.g., `"42%"`).
pub fn format_percentage(part: u64, total: u64) -> String {
    if total == 0 {
        return "0%".to_owned();
    }
    let pct = (percentage_ratio(part, total) * 100.0).round() as u64;
    format!("{pct}%")
}

/// Filter out noisy aborted micro-runs (`!completed && actual_secs < 10`) from
/// the Focus Timer's Recent Sessions UI list without altering database rows.
pub fn filter_recent_sessions(records: &[PomodoroSessionRecord]) -> Vec<PomodoroSessionRecord> {
    records
        .iter()
        .filter(|r| r.completed || r.actual_secs >= 10)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_formatting_handles_zero_subminute_and_hours() {
        assert_eq!(format_duration_hm(0), "0m");
        assert_eq!(format_duration_hm(45), "45s");
        assert_eq!(format_duration_hm(60), "1m");
        assert_eq!(format_duration_hm(125), "2m");
        assert_eq!(format_duration_hm(3600), "1h 0m");
        assert_eq!(format_duration_hm(3600 + 27 * 60), "1h 27m");
        assert_eq!(format_duration_hm(5 * 3600 + 5 * 60), "5h 5m");
    }

    #[test]
    fn mm_ss_and_percentage_formatting() {
        assert_eq!(format_mm_ss(0), "00:00");
        assert_eq!(format_mm_ss(59), "00:59");
        assert_eq!(format_mm_ss(1500), "25:00");
        assert_eq!(format_mm_ss(3661), "61:01");

        assert_eq!(format_percentage(0, 0), "0%");
        assert_eq!(format_percentage(0, 100), "0%");
        assert_eq!(format_percentage(1, 3), "33%");
        assert_eq!(format_percentage(2, 3), "67%");
        assert_eq!(format_percentage(150, 100), "100%");
    }

    #[test]
    fn filter_recent_sessions_hides_aborted_micro_runs() {
        let rec = |id: i64, completed: bool, actual_secs: u64| PomodoroSessionRecord {
            id,
            phase: "focus".to_owned(),
            planned_secs: 1500,
            actual_secs,
            completed,
            started_at: "2026-12-19T10:00:00+05:30".to_owned(),
            ended_at: Some("2026-12-19T10:00:05+05:30".to_owned()),
        };

        let input = vec![
            rec(1, false, 0),   // filtered
            rec(2, false, 9),   // filtered
            rec(3, false, 10),  // kept (>= 10s)
            rec(4, true, 5),    // kept (completed)
            rec(5, true, 1500), // kept
        ];
        let out = filter_recent_sessions(&input);
        assert_eq!(out.iter().map(|r| r.id).collect::<Vec<_>>(), vec![3, 4, 5]);
    }
}
