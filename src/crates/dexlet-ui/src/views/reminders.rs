//! One-time & recurring reminders manager view (`DashboardTab::Reminders`).

use chrono::{DateTime, Local};
use cpui::{IconName, Style, Ui};
use dexlet_core::Reminder;

use crate::theme::{MINT, SLATE};
use crate::views::{card_style, page_header};

/// Quick trigger offset presets in minutes.
pub const PRESET_MINUTES: [i64; 4] = [15, 30, 60, 180];

/// Repeat rule selector options compatible with `dexlet_core::ReminderScheduler`.
pub fn repeat_rule_for_index(idx: u8) -> Option<&'static str> {
    match idx {
        1 => Some("daily"),
        2 => Some("weekdays"),
        3 => Some("hourly_interval:30"),
        _ => None,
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

/// Actions emitted from the Reminders view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReminderAction {
    Add,
    Toggle(i64),
    Delete(i64),
}

/// Render the Reminders view.
pub fn show_reminders(
    ui: &mut Ui<'_>,
    items: &[Reminder],
    title: &mut String,
    preset_idx: &mut u8,
    repeat_idx: &mut u8,
) -> Option<ReminderAction> {
    let mut action = None;

    ui.column().fill().p(24).gap(18).children(|ui| {
        page_header(
            ui,
            "Reminders",
            "Gentle alerts evaluated every 5s without stealing focus",
        );

        // Creation bar card.
        ui.container(card_style()).children(|ui| {
            ui.row().w_fill().gap(8).items_center().children(|ui| {
                if ui
                    .text_input(title)
                    .placeholder("Reminder title...")
                    .max_length(100)
                    .w_fill()
                    .submitted()
                {
                    action = Some(ReminderAction::Add);
                }
                if ui
                    .button("Add Reminder")
                    .primary()
                    .icon(IconName::Plus)
                    .disabled(title.trim().is_empty())
                    .clicked()
                {
                    action = Some(ReminderAction::Add);
                }
            });

            ui.flow().w_fill().gap(10).items_center().children(|ui| {
                ui.segmented(preset_idx)
                    .small()
                    .aria_label("Quick trigger offset")
                    .children(|group| {
                        group.item(0, "+15m");
                        group.item(1, "+30m");
                        group.item(2, "+1h");
                        group.item(3, "+3h");
                    });
                ui.segmented(repeat_idx)
                    .small()
                    .aria_label("Recurrence rule")
                    .children(|group| {
                        group.item(0, "Once");
                        group.item(1, "Daily");
                        group.item(2, "Weekdays");
                        group.item(3, "Every 30m");
                    });
            });
        });

        // Scheduled list.
        ui.container(card_style().h_fill()).children(|ui| {
            if items.is_empty() {
                ui.empty("No reminders scheduled")
                    .icon(IconName::Bell)
                    .description(
                        "Pick a quick time offset above to schedule a one-time or recurring ping.",
                    );
            } else {
                ui.scroll().fill().gap(8).pr(4).children(|ui| {
                    for item in items {
                        let id = item.id;
                        let when = format_trigger_local(&item.trigger_at);
                        let rule_badge = match item.repeat_rule.as_deref() {
                            Some("daily") => "Daily",
                            Some("weekdays") => "Weekdays",
                            Some(r) if r.starts_with("hourly_interval:") => "Every 30m",
                            _ => "Once",
                        };

                        ui.key(id, |ui| {
                            let row_style = Style::row()
                                .w_fill()
                                .px(12)
                                .py(10)
                                .gap(10)
                                .items_center()
                                .justify_between()
                                .bg(SLATE)
                                .rounded(8);
                            ui.container(row_style).children(|ui| {
                                ui.column().w_fill().gap(3).children(|ui| {
                                    ui.text(&item.title).font_medium().truncate();
                                    ui.row().gap(8).items_center().children(|ui| {
                                        ui.icon(IconName::AlarmClock).size(13).text_color(MINT);
                                        ui.text(when).text_sm().muted().tabular_nums(true);
                                        ui.badge(rule_badge);
                                    });
                                });
                                ui.row().gap(8).items_center().children(|ui| {
                                    let mut enabled = item.enabled;
                                    if ui
                                        .switch(&mut enabled, "")
                                        .aria_label("Enable reminder")
                                        .changed()
                                    {
                                        action = Some(ReminderAction::Toggle(id));
                                    }
                                    if ui
                                        .button("Delete reminder")
                                        .ghost()
                                        .small()
                                        .icon(IconName::Trash)
                                        .icon_only()
                                        .tooltip("Delete")
                                        .clicked()
                                    {
                                        action = Some(ReminderAction::Delete(id));
                                    }
                                });
                            });
                        });
                    }
                });
            }
        });
    });

    action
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
