//! One-time & recurring reminders manager view (`DashboardTab::Reminders`).

use chrono::{DateTime, Local};
use dexlet_core::Reminder;

use crate::render::{UiAction, UiCanvas};
use crate::theme::{ACCENT, BG_CANVAS, BG_CARD, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY};

/// Quick trigger offset presets shown in the creation bar.
pub const PRESET_MINUTES: [i64; 4] = [15, 30, 60, 180];

/// Labels matching [`PRESET_MINUTES`].
pub const PRESET_LABELS: [&str; 4] = ["+15M", "+30M", "+1H", "+3H"];

/// Repeat rule selector options compatible with `dexlet_core::ReminderScheduler`.
pub fn repeat_rule_for_index(idx: u8) -> Option<&'static str> {
    match idx {
        1 => Some("daily"),
        2 => Some("weekdays"),
        3 => Some("hourly_interval:30"),
        _ => None,
    }
}

/// Display label for a repeat-rule index.
pub fn repeat_label_for_index(idx: u8) -> &'static str {
    match idx {
        1 => "DAILY",
        2 => "WEEKDAYS",
        3 => "EVERY 30M",
        _ => "ONCE",
    }
}

/// Offset in minutes for a quick preset button index.
pub fn preset_minutes_for_index(idx: u8) -> i64 {
    PRESET_MINUTES
        .get(idx as usize)
        .copied()
        .unwrap_or(PRESET_MINUTES[0])
}

/// Format an RFC-3339 timestamp as local `YYYY-MM-DD HH:MM`.
pub fn format_trigger_local(trigger_at: &str) -> String {
    DateTime::parse_from_rfc3339(trigger_at)
        .map(|dt| {
            dt.with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_else(|_| trigger_at.to_owned())
}

/// Snapshot rendered by [`draw_reminders`].
pub struct RemindersViewData<'a> {
    pub items: &'a [Reminder],
    pub title_text: &'a str,
    pub title_focused: bool,
    pub preset_idx: u8,
    pub repeat_idx: u8,
}

/// Render the Reminders management view inside `(x, y, w, h)`.
pub fn draw_reminders(
    canvas: &mut UiCanvas<'_>,
    data: &RemindersViewData<'_>,
    x: f32,
    y: f32,
    w: f32,
    _h: f32,
) {
    canvas.draw_text("REMINDERS", x, y + 4.0, 16.0, 2.0, TEXT_PRIMARY);

    // Creation bar card.
    let form_y = y + 38.0;
    let form_h = 114.0;
    canvas.draw_card(x, form_y, w, form_h, BG_CARD, BORDER_SUBTLE);

    canvas.draw_input_box(
        UiAction::ReminderFocusTitle,
        data.title_text,
        "REMINDER TITLE...",
        data.title_focused,
        x + 14.0,
        form_y + 14.0,
        w - 156.0,
        32.0,
        BG_CANVAS,
        TEXT_PRIMARY,
        TEXT_MUTED,
        BORDER_SUBTLE,
        ACCENT,
    );
    canvas.draw_button(
        UiAction::ReminderAdd,
        "ADD REMINDER",
        x + w - 134.0,
        form_y + 14.0,
        120.0,
        32.0,
        ACCENT,
        BG_CANVAS,
        ACCENT,
    );

    // Preset offset chips.
    let mut px = x + 14.0;
    let py = form_y + 58.0;
    for (i, label) in PRESET_LABELS.iter().enumerate() {
        let active = data.preset_idx == i as u8;
        canvas.draw_button(
            UiAction::ReminderPreset(i as u8),
            label,
            px,
            py,
            60.0,
            26.0,
            if active { ACCENT } else { BG_CANVAS },
            if active { BG_CANVAS } else { TEXT_PRIMARY },
            if active { ACCENT } else { BORDER_SUBTLE },
        );
        px += 66.0;
    }

    // Repeat rule chips.
    let mut rx = px + 14.0;
    for idx in 0..4u8 {
        let label = repeat_label_for_index(idx);
        let rw = match idx {
            0 => 56.0,
            1 => 62.0,
            2 => 84.0,
            _ => 86.0,
        };
        if rx + rw > x + w - 12.0 {
            break;
        }
        let active = data.repeat_idx == idx;
        canvas.draw_button(
            UiAction::ReminderRepeat(idx),
            label,
            rx,
            py,
            rw,
            26.0,
            if active { ACCENT } else { BG_CANVAS },
            if active { BG_CANVAS } else { TEXT_PRIMARY },
            if active { ACCENT } else { BORDER_SUBTLE },
        );
        rx += rw + 6.0;
    }

    // Scheduled reminders list.
    let list_y = form_y + form_h + 18.0;
    if data.items.is_empty() {
        canvas.draw_card(x, list_y, w, 96.0, BG_CARD, BORDER_SUBTLE);
        canvas.draw_text_centered(
            "NO REMINDERS SCHEDULED",
            x + w * 0.5,
            list_y + 42.0,
            9.5,
            1.35,
            TEXT_MUTED,
        );
        return;
    }

    let max_rows = data.items.len().min(6);
    let row_h = 52.0;
    for (i, item) in data.items.iter().take(max_rows).enumerate() {
        let ry = list_y + i as f32 * (row_h + 8.0);
        canvas.draw_card(x, ry, w, row_h, BG_CARD, BORDER_SUBTLE);

        let title_short: String = item.title.chars().take(28).collect();
        canvas.draw_text(&title_short, x + 16.0, ry + 11.0, 9.0, 1.3, TEXT_PRIMARY);

        let when = format_trigger_local(&item.trigger_at);
        let rule_badge = match item.repeat_rule.as_deref() {
            Some("daily") => "DAILY",
            Some("weekdays") => "WEEKDAYS",
            Some(r) if r.starts_with("hourly_interval:") => "EVERY 30M",
            _ => "ONCE",
        };
        let meta = format!("{when}   {rule_badge}");
        canvas.draw_text(&meta, x + 16.0, ry + 30.0, 7.6, 1.15, TEXT_MUTED);

        canvas.draw_button(
            UiAction::ReminderToggle(item.id),
            if item.enabled { "ON" } else { "OFF" },
            x + w - 118.0,
            ry + 13.0,
            50.0,
            26.0,
            if item.enabled { ACCENT } else { BG_CANVAS },
            if item.enabled { BG_CANVAS } else { TEXT_MUTED },
            if item.enabled { ACCENT } else { BORDER_SUBTLE },
        );
        canvas.draw_button(
            UiAction::ReminderDelete(item.id),
            "DEL",
            x + w - 62.0,
            ry + 13.0,
            48.0,
            26.0,
            BG_CANVAS,
            TEXT_MUTED,
            BORDER_SUBTLE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_offsets_and_repeat_rules_match_scheduler() {
        assert_eq!(preset_minutes_for_index(0), 15);
        assert_eq!(preset_minutes_for_index(1), 30);
        assert_eq!(preset_minutes_for_index(2), 60);
        assert_eq!(preset_minutes_for_index(3), 180);

        assert_eq!(repeat_rule_for_index(0), None);
        assert_eq!(repeat_rule_for_index(1), Some("daily"));
        assert_eq!(repeat_rule_for_index(2), Some("weekdays"));
        assert_eq!(repeat_rule_for_index(3), Some("hourly_interval:30"));
    }
}
