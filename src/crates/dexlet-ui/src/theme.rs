//! Locked Aurora visual theme tokens, layout constants, and formatting helpers.

use dexlet_core::palette::{AURORA_MINT, ICE_MINT_MIST, MIDNIGHT_ABYSS, OCEANIC_SLATE};

/// Primary dashboard canvas (`#061826`).
pub const BG_CANVAS: [u8; 4] = MIDNIGHT_ABYSS;

/// Elevated cards and sidebar surface (`#173247`).
pub const BG_CARD: [u8; 4] = OCEANIC_SLATE;

/// Primary interactive accent, active tabs, CTA buttons, and progress bars (`#2AEAB9`).
pub const ACCENT: [u8; 4] = AURORA_MINT;

/// Primary typography color (`#CBEFEB`).
pub const TEXT_PRIMARY: [u8; 4] = ICE_MINT_MIST;

/// Muted secondary typography (Ice Mint Mist at reduced opacity).
pub const TEXT_MUTED: [u8; 4] = [203, 239, 235, 165];

/// Subtle hairline card border.
pub const BORDER_SUBTLE: [u8; 4] = [42, 234, 185, 64];

/// Default dashboard window width in logical pixels.
pub const DEFAULT_WIDTH: f64 = 860.0;

/// Default dashboard window height in logical pixels.
pub const DEFAULT_HEIGHT: f64 = 580.0;

/// Minimum dashboard window width in logical pixels.
pub const MIN_WIDTH: f64 = 720.0;

/// Minimum dashboard window height in logical pixels.
pub const MIN_HEIGHT: f64 = 480.0;

/// Left navigation sidebar width in logical pixels.
pub const SIDEBAR_WIDTH: f32 = 192.0;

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
pub fn percentage_ratio(part: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (part as f32 / total as f32).clamp(0.0, 1.0)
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
}
