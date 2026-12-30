//! "Quiet Dark Glass" Aurora theme mapped onto `cpui::Theme`, plus formatting
//! helpers shared by the popover views.

use cpui::{Color, Theme};
use dexlet_core::palette::{AURORA_MINT, MIDNIGHT_ABYSS};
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

/// Midnight Abyss (`#061826`) core token.
pub const MIDNIGHT: Color = rgba_color(MIDNIGHT_ABYSS);

/// Deep glass panel fill (`#08131E` at 95 %): softly tinted but opaque enough
/// that text-heavy apps behind the popover never bleed through.
pub const GLASS: Color = Color::hex(0x08131E).alpha(0.95);

/// Lighter top layer inside the glass panel for subtle depth.
pub const GLASS_SOFT: Color = Color::hex(0x0E2130).alpha(0.55);

/// Single hairline specular rim (`#CBEFEB` at 10 %).
pub const RIM: Color = Color::hex(0xCBEFEB).alpha(0.10);

/// Soft tonal row fill on glass.
pub const ROW_TINT: Color = Color::hex(0xFFFFFF).alpha(0.045);

/// Slightly brighter tonal row fill while hovered.
pub const ROW_TINT_HOVER: Color = Color::hex(0xFFFFFF).alpha(0.085);

/// Aurora Mint (`#2AEAB9`) — reserved for progress, primary CTA, checks, pet.
pub const MINT: Color = rgba_color(AURORA_MINT);

/// Primary off-white / ice-mint text (`#E6F4F1`).
pub const MIST: Color = Color::hex(0xE6F4F1);

/// Calm desaturated slate for secondary labels (`#8EA3B0`).
pub const SLATE_TEXT: Color = Color::hex(0x8EA3B0);

/// Muted slate for disabled text and inactive tracks (`#5F7483`).
pub const MUTED_SLATE: Color = Color::hex(0x5F7483);

/// Progress track behind arcs and bars.
pub const TRACK: Color = Color::hex(0xFFFFFF).alpha(0.08);

/// Danger accent used only for destructive hover.
pub const DANGER: Color = Color::hex(0xEF6464);

/// Build Dexlet's quiet dark glass [`Theme`] for `cpui`.
pub fn aurora_theme() -> Theme {
    Theme {
        background: Color::hex(0x08131E),
        foreground: MIST,
        surface: Color::hex(0x102838).alpha(0.92),
        muted: Color::hex(0xFFFFFF).alpha(0.05),
        muted_foreground: SLATE_TEXT,
        border: Color::hex(0xFFFFFF).alpha(0.09),
        border_strong: MINT.alpha(0.42),
        accent: MINT,
        accent_hover: Color::hex(0x52F0C8),
        accent_active: Color::hex(0x1EC89E),
        accent_foreground: MIDNIGHT,
        switch_thumb_off: Color::hex(0xC3D5DC),
        secondary: Color::hex(0xFFFFFF).alpha(0.07),
        secondary_foreground: MIST,
        danger: DANGER,
        danger_hover: Color::hex(0xF48181),
        danger_active: Color::hex(0xD94B4B),
        danger_foreground: MIDNIGHT,
        success: MINT,
        success_foreground: MIDNIGHT,
        warning: Color::hex(0xE8C266),
        warning_foreground: MIDNIGHT,
        ring: MINT.alpha(0.35),
        shadow: Color::hex(0x000000).alpha(0.45),
        scrim: Color::hex(0x040B12).alpha(0.70),
        tooltip: Color::hex(0x102838),
        tooltip_foreground: MIST,
        selection: MINT.alpha(0.26),
        font_size: 13.5,
        font_size_sm: 11.5,
        font_size_heading: 15.0,
        font_size_title: 18.0,
        radius_sm: 8.0,
        radius: 10.0,
        radius_lg: 14.0,
        control_height_sm: 28.0,
        control_height: 34.0,
        control_height_lg: 38.0,
        row_height: 32.0,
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

/// Count words in free-form note text (runs of non-whitespace characters).
pub fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Filter out noisy micro-runs (`actual_secs < 10`) from the Focus Timer's
/// Recent Sessions UI list, whether completed or aborted, without altering
/// database rows.
pub fn filter_recent_sessions(records: &[PomodoroSessionRecord]) -> Vec<PomodoroSessionRecord> {
    records
        .iter()
        .filter(|r| r.actual_secs >= 10)
        .cloned()
        .collect()
}

/// Friendly phase label for session rows.
pub fn phase_label(phase: &str) -> &str {
    match phase {
        "focus" => "Focus",
        "short_break" => "Short Break",
        "long_break" => "Long Break",
        other => other,
    }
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
        assert_eq!(count_words("  hello   dexlet world "), 3);
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn filter_recent_sessions_hides_all_micro_runs_under_ten_seconds() {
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
            rec(4, true, 5),    // filtered (completed but under 10s)
            rec(5, true, 1500), // kept
        ];
        let out = filter_recent_sessions(&input);
        assert_eq!(out.iter().map(|r| r.id).collect::<Vec<_>>(), vec![3, 5]);
        assert_eq!(phase_label("focus"), "Focus");
        assert_eq!(phase_label("short_break"), "Short Break");
        assert_eq!(phase_label("long_break"), "Long Break");
    }
}
