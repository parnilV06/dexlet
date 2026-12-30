//! Reminders view: compact quick-add, offset & repeat chips, clean list rows.

use chrono::{DateTime, Datelike, Days, Local, NaiveDateTime, TimeZone};
use cpui::{IconName, Ui};
use dexlet_core::Reminder;

use crate::theme::MINT;
use crate::views::{row_style, CONTENT_HEIGHT};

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

/// Parse a stored trigger (RFC-3339, or legacy local `YYYY-MM-DDTHH:MM`).
pub fn parse_trigger_local(trigger_at: &str) -> Option<DateTime<Local>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(trigger_at) {
        return Some(dt.with_timezone(&Local));
    }
    let naive = NaiveDateTime::parse_from_str(trigger_at, "%Y-%m-%dT%H:%M").ok()?;
    Local.from_local_datetime(&naive).single()
}

/// Human-friendly local trigger label relative to `now`:
/// `Today · 15:00`, `Tomorrow · 09:30`, `Dec 30 · 15:00`, or `Dec 30, 2027 · 15:00`.
pub fn format_trigger_relative(trigger_at: &str, now: DateTime<Local>) -> String {
    let Some(dt) = parse_trigger_local(trigger_at) else {
        return trigger_at.to_owned();
    };
    let time = dt.format("%H:%M");
    let day = dt.date_naive();
    let today = now.date_naive();
    if day == today {
        format!("Today · {time}")
    } else if Some(day) == today.checked_add_days(Days::new(1)) {
        format!("Tomorrow · {time}")
    } else if day.year() == today.year() {
        format!("{} · {time}", dt.format("%b %-d"))
    } else {
        format!("{} · {time}", dt.format("%b %-d, %Y"))
    }
}

/// Format a timestamp in the user's local timezone.
pub fn format_trigger_local(trigger_at: &str) -> String {
    format_trigger_relative(trigger_at, Local::now())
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

    ui.column()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(10)
        .children(|ui| {
            ui.row().w_fill().gap(6).items_center().children(|ui| {
                if ui
                    .text_input(title)
                    .placeholder("Remind me to...")
                    .max_length(100)
                    .w_fill()
                    .submitted()
                {
                    action = Some(ReminderAction::Add);
                }
                if ui
                    .button("Add reminder")
                    .primary()
                    .icon_only()
                    .icon(IconName::Plus)
                    .disabled(title.trim().is_empty())
                    .tooltip("Add reminder")
                    .clicked()
                {
                    action = Some(ReminderAction::Add);
                }
            });

            ui.flow().w_fill().gap(6).items_center().children(|ui| {
                ui.segmented(preset_idx)
                    .small()
                    .aria_label("When")
                    .children(|group| {
                        group.item(0, "+15m");
                        group.item(1, "+30m");
                        group.item(2, "+1h");
                        group.item(3, "+3h");
                    });
                ui.segmented(repeat_idx)
                    .small()
                    .aria_label("Repeat")
                    .children(|group| {
                        group.item(0, "Once");
                        group.item(1, "Daily");
                        group.item(2, "Weekdays");
                        group.item(3, "Every 30m");
                    });
            });

            if items.is_empty() {
                ui.column()
                    .w_fill()
                    .fill()
                    .gap(6)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        ui.icon(IconName::Bell)
                            .size(26)
                            .text_color(crate::theme::MUTED_SLATE);
                        ui.text("No reminders yet").muted();
                        ui.text("Give Dexlet a nudge for later.").text_sm().muted();
                    });
            } else {
                ui.scroll().w_fill().fill().gap(6).pr(2).children(|ui| {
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
                            ui.container(row_style()).children(|ui| {
                                ui.icon(IconName::AlarmClock).size(15).text_color(
                                    if item.enabled {
                                        MINT
                                    } else {
                                        crate::theme::MUTED_SLATE
                                    },
                                );
                                ui.column().w_fill().gap(2).children(|ui| {
                                    ui.text(&item.title).font_medium().truncate();
                                    ui.row().gap(6).items_center().children(|ui| {
                                        ui.text(when).text_sm().muted().tabular_nums(true);
                                        ui.text(rule_badge).text_sm().muted();
                                    });
                                });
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
                    }
                });
            }
        });

    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trigger_labels_are_human_readable() {
        let now = match Local.with_ymd_and_hms(2026, 12, 30, 10, 0, 0).single() {
            Some(n) => n,
            None => return,
        };
        assert_eq!(
            format_trigger_relative("2026-12-30T15:00", now),
            "Today · 15:00"
        );
        assert_eq!(
            format_trigger_relative("2026-12-31T09:30", now),
            "Tomorrow · 09:30"
        );
        assert_eq!(
            format_trigger_relative("2027-01-04T08:05", now),
            "Jan 4, 2027 · 08:05"
        );
        assert_eq!(
            format_trigger_relative("2026-12-20T21:15", now),
            "Dec 20 · 21:15"
        );
        assert_eq!(format_trigger_relative("not a date", now), "not a date");
    }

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
