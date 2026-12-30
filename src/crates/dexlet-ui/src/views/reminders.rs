//! Reminders view: a clear 3-mode composer (`In` / `At time` / `Every`) with
//! a live plain-English preview and a clean list of scheduled reminders.

use chrono::{DateTime, Datelike, Days, Local, NaiveDateTime, TimeZone, Timelike};
use cpui::{IconName, Style, Ui};
use dexlet_core::{Reminder, ReminderKind};

use crate::theme::{DANGER, MINT, MUTED_SLATE, ROW_TINT, SLATE_TEXT};
use crate::views::{row_style, CONTENT_HEIGHT};

/// Quick trigger offset presets in minutes for the `In` mode.
pub const PRESET_MINUTES: [i64; 4] = [15, 30, 60, 180];

/// Quick interval presets for the `Every` mode: `(label, value, unit)`.
pub const INTERVAL_PRESETS: [(&str, &str, IntervalUnit); 5] = [
    ("1m", "1", IntervalUnit::Minutes),
    ("15m", "15", IntervalUnit::Minutes),
    ("30m", "30", IntervalUnit::Minutes),
    ("1h", "1", IntervalUnit::Hours),
    ("2h", "2", IntervalUnit::Hours),
];

/// Quick local clock-time chips for the `At time` mode.
pub const TIME_CHIPS: [&str; 3] = ["9:00 AM", "1:00 PM", "6:00 PM"];

/// Composer mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReminderMode {
    /// Relative one-shot or recurring offset from now (`+15m`, `+1h`, ...).
    #[default]
    In,
    /// Exact local clock time (`13:00`, `1:00 PM`), rolling over to tomorrow if past.
    AtTime,
    /// Simple interval loop stored as `hourly_interval:<mins>`.
    Every,
}

/// Unit for the custom interval value in `Every` mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IntervalUnit {
    Minutes,
    #[default]
    Hours,
}

impl IntervalUnit {
    /// Short label shown on the unit selector.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Minutes => "min",
            Self::Hours => "hr",
        }
    }

    /// Minutes represented by one unit.
    pub const fn minutes(self) -> u32 {
        match self {
            Self::Minutes => 1,
            Self::Hours => 60,
        }
    }
}

/// Mutable composer fields owned by the popover app.
pub struct ReminderDraft<'a> {
    pub title: &'a mut String,
    pub mode: &'a mut ReminderMode,
    pub preset_idx: &'a mut u8,
    pub repeat_idx: &'a mut u8,
    pub time_input: &'a mut String,
    pub interval_value: &'a mut String,
    pub interval_unit: &'a mut IntervalUnit,
    pub kind: &'a mut ReminderKind,
}

/// Actions emitted from the Reminders view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReminderAction {
    Add,
    Save,
    CancelEdit,
    Edit(i64),
    Toggle(i64),
    Delete(i64),
}

/// Repeat selector index for a stored repeat rule (`Once=0`, `Daily=1`, `Weekdays=2`).
pub fn repeat_index_for_rule(rule: Option<&str>) -> u8 {
    match rule.map(str::trim) {
        Some("daily") => 1,
        Some("weekdays") => 2,
        _ => 0,
    }
}

/// Custom `Every` fields `(value, unit)` for an interval in minutes.
pub fn interval_fields_for_minutes(mins: u32) -> (String, IntervalUnit) {
    if mins >= 60 && mins.is_multiple_of(60) {
        ((mins / 60).to_string(), IntervalUnit::Hours)
    } else {
        (mins.max(1).to_string(), IntervalUnit::Minutes)
    }
}

/// Repeat rule for the `Once | Daily | Weekdays` selector (index 0..=2).
pub fn repeat_rule_for_index(idx: u8) -> Option<&'static str> {
    match idx {
        1 => Some("daily"),
        2 => Some("weekdays"),
        _ => None,
    }
}

/// Offset in minutes for a quick `In` preset button index.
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

/// Format an hour/minute pair as 12-hour clock text (`1:00 PM`, `12:05 AM`).
pub fn format_clock_12h(hour: u32, minute: u32) -> String {
    let (h12, suffix) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    format!("{h12}:{minute:02} {suffix}")
}

/// Parse a typed local clock time. Supports 24-hour (`13:00`, `09:30`) and
/// 12-hour (`1:00 PM`, `1:00pm`, `9:30 AM`) formats.
pub fn parse_clock_time(input: &str) -> Option<(u32, u32)> {
    let raw = input.trim().to_ascii_lowercase();
    if raw.is_empty() {
        return None;
    }

    let (time_part, meridiem) = if let Some(rest) = raw.strip_suffix("am") {
        (rest.trim(), Some(false))
    } else if let Some(rest) = raw.strip_suffix("pm") {
        (rest.trim(), Some(true))
    } else {
        (raw.as_str(), None)
    };

    let (hour_str, minute_str) = time_part.split_once(':')?;
    if hour_str.is_empty() || hour_str.len() > 2 || minute_str.len() != 2 {
        return None;
    }
    if !hour_str.chars().all(|c| c.is_ascii_digit())
        || !minute_str.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let hour: u32 = hour_str.parse().ok()?;
    let minute: u32 = minute_str.parse().ok()?;
    if minute > 59 {
        return None;
    }

    match meridiem {
        Some(is_pm) => {
            if !(1..=12).contains(&hour) {
                return None;
            }
            let h24 = match (hour, is_pm) {
                (12, false) => 0,
                (12, true) => 12,
                (h, false) => h,
                (h, true) => h + 12,
            };
            Some((h24, minute))
        }
        None => {
            if hour > 23 {
                return None;
            }
            Some((hour, minute))
        }
    }
}

/// Next local occurrence of `hour:minute`: today if still ahead, otherwise tomorrow.
pub fn next_clock_trigger(now: DateTime<Local>, hour: u32, minute: u32) -> Option<DateTime<Local>> {
    let today = now.date_naive();
    let naive_today = today.and_hms_opt(hour, minute, 0)?;
    if let Some(candidate) = Local.from_local_datetime(&naive_today).earliest() {
        if candidate > now {
            return Some(candidate);
        }
    }
    let tomorrow = today.checked_add_days(Days::new(1))?;
    let naive_tomorrow = tomorrow.and_hms_opt(hour, minute, 0)?;
    Local.from_local_datetime(&naive_tomorrow).earliest()
}

/// Parse the custom `Every` interval into minutes (`1..=1440`, i.e. up to 24 hr).
pub fn parse_interval_minutes(value: &str, unit: IntervalUnit) -> Option<u32> {
    let trimmed = value.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let amount: u32 = trimmed.parse().ok()?;
    if amount == 0 {
        return None;
    }
    let mins = amount.checked_mul(unit.minutes())?;
    if (1..=1440).contains(&mins) {
        Some(mins)
    } else {
        None
    }
}

/// Serialize minutes into the scheduler's `hourly_interval:<mins>` repeat rule.
pub fn interval_repeat_rule(mins: u32) -> String {
    format!("hourly_interval:{mins}")
}

/// Human phrase for an interval in minutes: `30 min`, `1 hr`, `1 hr 30 min`.
pub fn interval_phrase(mins: u32) -> String {
    let hours = mins / 60;
    let rem = mins % 60;
    match (hours, rem) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} hr"),
        (h, m) => format!("{h} hr {m} min"),
    }
}

/// Humanized repeat badge for a stored `repeat_rule` value.
pub fn humanize_repeat_rule(rule: Option<&str>) -> String {
    match rule.map(str::trim) {
        None => "Once".to_owned(),
        Some("daily") => "Daily".to_owned(),
        Some("weekdays") => "Weekdays".to_owned(),
        Some(other) => {
            let mins = other
                .strip_prefix("hourly_interval:")
                .and_then(|raw| raw.trim().parse::<u32>().ok())
                .filter(|mins| *mins > 0);
            match mins {
                Some(mins) => format!("Every {}", interval_phrase(mins)),
                None => "Once".to_owned(),
            }
        }
    }
}

fn format_datetime_relative(dt: DateTime<Local>, now: DateTime<Local>) -> String {
    let time = format_clock_12h(dt.hour(), dt.minute());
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

/// Human-friendly local trigger label relative to `now` (12-hour clock):
/// `Today · 1:00 PM`, `Tomorrow · 9:30 AM`, `Dec 30 · 1:00 PM`, `Jan 4, 2027 · 8:05 AM`.
pub fn format_trigger_relative(trigger_at: &str, now: DateTime<Local>) -> String {
    let Some(dt) = parse_trigger_local(trigger_at) else {
        return trigger_at.to_owned();
    };
    format_datetime_relative(dt, now)
}

/// Planned reminder produced by the composer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReminderSchedule {
    pub trigger_at: DateTime<Local>,
    pub repeat_rule: Option<String>,
    /// Plain-English preview line shown live inside the composer.
    pub preview: String,
}

/// Resolve the composer state into a concrete trigger + repeat rule, or a
/// short validation message for the inline hint.
#[allow(clippy::too_many_arguments)]
pub fn build_reminder_schedule(
    mode: ReminderMode,
    now: DateTime<Local>,
    preset_idx: u8,
    repeat_idx: u8,
    time_input: &str,
    interval_value: &str,
    interval_unit: IntervalUnit,
) -> Result<ReminderSchedule, &'static str> {
    match mode {
        ReminderMode::In => {
            let mins = preset_minutes_for_index(preset_idx);
            let trigger_at = now + chrono::Duration::minutes(mins);
            let repeat_rule = repeat_rule_for_index(repeat_idx).map(str::to_owned);
            let preview = format!(
                "{} · {}",
                format_datetime_relative(trigger_at, now),
                humanize_repeat_rule(repeat_rule.as_deref())
            );
            Ok(ReminderSchedule {
                trigger_at,
                repeat_rule,
                preview,
            })
        }
        ReminderMode::AtTime => {
            let Some((hour, minute)) = parse_clock_time(time_input) else {
                return Err("Enter a time like 13:00 or 1:00 PM");
            };
            let Some(trigger_at) = next_clock_trigger(now, hour, minute) else {
                return Err("That time cannot be scheduled");
            };
            let repeat_rule = repeat_rule_for_index(repeat_idx).map(str::to_owned);
            let preview = format!(
                "{} · {}",
                format_datetime_relative(trigger_at, now),
                humanize_repeat_rule(repeat_rule.as_deref())
            );
            Ok(ReminderSchedule {
                trigger_at,
                repeat_rule,
                preview,
            })
        }
        ReminderMode::Every => {
            let Some(mins) = parse_interval_minutes(interval_value, interval_unit) else {
                return Err("Enter 1–1440 minutes or hours, like 45 min or 2 hr");
            };
            let trigger_at = now + chrono::Duration::minutes(i64::from(mins));
            let repeat_rule = Some(interval_repeat_rule(mins));
            let preview = format!(
                "Every {} · Next at {}",
                interval_phrase(mins),
                format_clock_12h(trigger_at.hour(), trigger_at.minute())
            );
            Ok(ReminderSchedule {
                trigger_at,
                repeat_rule,
                preview,
            })
        }
    }
}

/// Render the Reminders view.
pub fn show_reminders(
    ui: &mut Ui<'_>,
    items: &[Reminder],
    now: DateTime<Local>,
    draft: ReminderDraft<'_>,
    editing: bool,
) -> Option<ReminderAction> {
    let ReminderDraft {
        title,
        mode,
        preset_idx,
        repeat_idx,
        time_input,
        interval_value,
        interval_unit,
        kind,
    } = draft;
    let mut action = None;

    let schedule = build_reminder_schedule(
        *mode,
        now,
        *preset_idx,
        *repeat_idx,
        time_input,
        interval_value,
        *interval_unit,
    );
    let can_add = !title.trim().is_empty() && schedule.is_ok();

    ui.column()
        .w_fill()
        .h(CONTENT_HEIGHT)
        .gap(8)
        .children(|ui| {
            // Title input + add button (neutral slate when disabled).
            ui.row().w_fill().gap(6).items_center().children(|ui| {
                let submitted = ui
                    .text_input(&mut *title)
                    .placeholder("Remind me to...")
                    .max_length(100)
                    .w_fill()
                    .submitted();
                if submitted && can_add {
                    action = Some(if editing {
                        ReminderAction::Save
                    } else {
                        ReminderAction::Add
                    });
                }
                let add = ui
                    .button(if editing {
                        "Save reminder"
                    } else {
                        "Add reminder"
                    })
                    .icon_only()
                    .icon(if editing {
                        IconName::Check
                    } else {
                        IconName::Plus
                    })
                    .tooltip(if editing { "Save" } else { "Add reminder" });
                let add = if can_add { add.primary() } else { add };
                if add.disabled(!can_add).clicked() {
                    action = Some(if editing {
                        ReminderAction::Save
                    } else {
                        ReminderAction::Add
                    });
                }
                if editing
                    && ui
                        .button("Cancel")
                        .ghost()
                        .small()
                        .tooltip("Cancel edit")
                        .clicked()
                {
                    action = Some(ReminderAction::CancelEdit);
                }
            });

            // 3-mode composer card with live preview.
            ui.container(
                Style::column()
                    .w_fill()
                    .p(10)
                    .gap(8)
                    .rounded(12)
                    .bg(ROW_TINT),
            )
            .children(|ui| {
                ui.segmented(mode)
                    .small()
                    .w_fill()
                    .aria_label("When")
                    .children(|group| {
                        group.item(ReminderMode::In, "In");
                        group.item(ReminderMode::AtTime, "At time");
                        group.item(ReminderMode::Every, "Every");
                    });

                match *mode {
                    ReminderMode::In => {
                        ui.flow().w_fill().gap(6).items_center().children(|ui| {
                            ui.segmented(preset_idx)
                                .small()
                                .aria_label("Offset")
                                .children(|group| {
                                    group.item(0u8, "+15m");
                                    group.item(1u8, "+30m");
                                    group.item(2u8, "+1h");
                                    group.item(3u8, "+3h");
                                });
                            repeat_selector(ui, repeat_idx);
                        });
                    }
                    ReminderMode::AtTime => {
                        ui.flow().w_fill().gap(6).items_center().children(|ui| {
                            let typed = ui
                                .text_input(&mut *time_input)
                                .placeholder("1:00 PM")
                                .max_length(10)
                                .w(94)
                                .aria_label("Time")
                                .submitted();
                            if typed && can_add {
                                action = Some(if editing {
                                    ReminderAction::Save
                                } else {
                                    ReminderAction::Add
                                });
                            }
                            let current = parse_clock_time(time_input);
                            for chip in TIME_CHIPS {
                                let active = current.is_some() && current == parse_clock_time(chip);
                                let button = ui.button(chip).small();
                                let button = if active {
                                    button.outline()
                                } else {
                                    button.ghost()
                                };
                                if button.clicked() {
                                    *time_input = chip.to_owned();
                                }
                            }
                        });
                        repeat_selector(ui, repeat_idx);
                    }
                    ReminderMode::Every => {
                        ui.row().w_fill().gap(6).items_center().children(|ui| {
                            ui.text_input(&mut *interval_value)
                                .placeholder("1")
                                .max_length(4)
                                .w(64)
                                .aria_label("Interval value");
                            ui.segmented(interval_unit)
                                .small()
                                .aria_label("Interval unit")
                                .children(|group| {
                                    group
                                        .item(IntervalUnit::Minutes, IntervalUnit::Minutes.label());
                                    group.item(IntervalUnit::Hours, IntervalUnit::Hours.label());
                                });
                            ui.text("Starts after the first interval")
                                .text_sm()
                                .text_color(SLATE_TEXT);
                        });
                        ui.flow().w_fill().gap(6).items_center().children(|ui| {
                            let current = parse_interval_minutes(interval_value, *interval_unit);
                            for (label, value, unit) in INTERVAL_PRESETS {
                                let active = current.is_some()
                                    && current == parse_interval_minutes(value, unit);
                                let button = ui.button(label).small();
                                let button = if active {
                                    button.outline()
                                } else {
                                    button.ghost()
                                };
                                if button.clicked() {
                                    *interval_value = value.to_owned();
                                    *interval_unit = unit;
                                }
                            }
                        });
                    }
                }

                // Animation style selector: General / Water / Break.
                ui.flow().w_fill().gap(6).items_center().children(|ui| {
                    ui.text("Style").text_sm().text_color(SLATE_TEXT);
                    ui.segmented(kind)
                        .small()
                        .aria_label("Reminder style")
                        .children(|group| {
                            for k in ReminderKind::ALL {
                                group.item(k, k.label());
                            }
                        });
                });

                // Live preview line, or a subtle inline validation hint.
                match &schedule {
                    Ok(planned) => {
                        ui.text(&planned.preview)
                            .text_sm()
                            .text_color(SLATE_TEXT)
                            .tabular_nums(true);
                    }
                    Err(message) => {
                        ui.text(*message).text_sm().text_color(DANGER);
                    }
                }
            });

            // Scheduled reminders list.
            if items.is_empty() {
                ui.column()
                    .w_fill()
                    .fill()
                    .gap(6)
                    .items_center()
                    .justify_center()
                    .children(|ui| {
                        ui.icon(IconName::Bell).size(26).text_color(MUTED_SLATE);
                        ui.text("No reminders yet").muted();
                        ui.text("Give Dexlet a nudge for later.").text_sm().muted();
                    });
            } else {
                ui.scroll().w_fill().fill().gap(6).pr(2).children(|ui| {
                    for item in items {
                        let id = item.id;
                        let when = format_trigger_relative(&item.trigger_at, now);
                        let badge = humanize_repeat_rule(item.repeat_rule.as_deref());

                        ui.key(id, |ui| {
                            ui.container(row_style()).children(|ui| {
                                style_badge(ui, item.kind, item.enabled);
                                ui.column().w_fill().gap(2).children(|ui| {
                                    ui.text(&item.title).font_medium().truncate();
                                    ui.row().gap(6).items_center().children(|ui| {
                                        ui.text(&when).text_sm().muted().tabular_nums(true);
                                        ui.text(&badge).text_sm().muted();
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
                                    .button("Edit reminder")
                                    .ghost()
                                    .small()
                                    .icon_only()
                                    .icon(IconName::Edit)
                                    .tooltip("Edit")
                                    .clicked()
                                {
                                    action = Some(ReminderAction::Edit(id));
                                }
                                if ui
                                    .button("Delete reminder")
                                    .ghost()
                                    .small()
                                    .icon_only()
                                    .icon(IconName::Trash)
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

fn style_badge(ui: &mut Ui<'_>, kind: ReminderKind, enabled: bool) {
    let icon = match kind {
        ReminderKind::General => IconName::Bell,
        ReminderKind::Water => IconName::Droplet,
        ReminderKind::Break => IconName::Coffee,
    };
    ui.icon(icon)
        .size(15)
        .text_color(if enabled { MINT } else { MUTED_SLATE });
}

fn repeat_selector(ui: &mut Ui<'_>, repeat_idx: &mut u8) {
    ui.segmented(repeat_idx)
        .small()
        .aria_label("Repeat")
        .children(|group| {
            group.item(0u8, "Once");
            group.item(1u8, "Daily");
            group.item(2u8, "Weekdays");
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixed_now() -> DateTime<Local> {
        match Local.with_ymd_and_hms(2026, 12, 30, 10, 0, 0).single() {
            Some(now) => now,
            None => panic!("fixed local time must exist"),
        }
    }

    #[test]
    fn clock_time_parser_accepts_24h_and_12h_formats() {
        assert_eq!(parse_clock_time("13:00"), Some((13, 0)));
        assert_eq!(parse_clock_time("09:30"), Some((9, 30)));
        assert_eq!(parse_clock_time("1:00 PM"), Some((13, 0)));
        assert_eq!(parse_clock_time("1:30pm"), Some((13, 30)));
        assert_eq!(parse_clock_time("9:05 am"), Some((9, 5)));
        assert_eq!(parse_clock_time("12:00 AM"), Some((0, 0)));
        assert_eq!(parse_clock_time("12:00 PM"), Some((12, 0)));
        assert_eq!(parse_clock_time("0:00"), Some((0, 0)));
        assert_eq!(parse_clock_time("23:59"), Some((23, 59)));

        for invalid in [
            "", "   ", "abc", "25:00", "13:00 PM", "0:30 AM", "1:5 PM", "12:60", "1:00XM", "1",
        ] {
            assert_eq!(
                parse_clock_time(invalid),
                None,
                "`{invalid}` must be invalid"
            );
        }
    }

    #[test]
    fn past_time_rolls_over_to_tomorrow() {
        let now = fixed_now(); // 10:00 local

        let lunch = next_clock_trigger(now, 13, 0).unwrap();
        assert_eq!(lunch.date_naive(), now.date_naive());
        assert_eq!(lunch.hour(), 13);
        assert_eq!(lunch.minute(), 0);

        // 09:30 has already passed today, so schedule tomorrow.
        let morning = next_clock_trigger(now, 9, 30).unwrap();
        assert_eq!(
            morning.date_naive(),
            now.date_naive() + chrono::Duration::days(1)
        );
        assert_eq!(morning.hour(), 9);
        assert_eq!(morning.minute(), 30);

        // The exact current minute counts as already passed.
        let exact = next_clock_trigger(now, 10, 0).unwrap();
        assert_eq!(
            exact.date_naive(),
            now.date_naive() + chrono::Duration::days(1)
        );
    }

    #[test]
    fn every_interval_serializes_and_validates() {
        assert_eq!(parse_interval_minutes("1", IntervalUnit::Hours), Some(60));
        assert_eq!(parse_interval_minutes("2", IntervalUnit::Hours), Some(120));
        assert_eq!(
            parse_interval_minutes("45", IntervalUnit::Minutes),
            Some(45)
        );
        assert_eq!(interval_repeat_rule(60), "hourly_interval:60");
        assert_eq!(interval_repeat_rule(120), "hourly_interval:120");
        // 1-minute trial intervals are valid and serialize cleanly.
        assert_eq!(parse_interval_minutes("1", IntervalUnit::Minutes), Some(1));
        assert_eq!(interval_repeat_rule(1), "hourly_interval:1");
        assert_eq!(interval_phrase(1), "1 min");
        assert_eq!(
            humanize_repeat_rule(Some("hourly_interval:1")),
            "Every 1 min"
        );
        assert!(INTERVAL_PRESETS
            .iter()
            .any(|(_, v, u)| *v == "1" && *u == IntervalUnit::Minutes));

        let now = fixed_now();
        let trial = build_reminder_schedule(
            ReminderMode::Every,
            now,
            0,
            0,
            "1:00 PM",
            "1",
            IntervalUnit::Minutes,
        )
        .unwrap();
        assert_eq!(trial.repeat_rule.as_deref(), Some("hourly_interval:1"));
        assert_eq!(trial.trigger_at, now + chrono::Duration::minutes(1));
        assert_eq!(trial.preview, "Every 1 min · Next at 10:01 AM");

        assert_eq!(parse_interval_minutes("0", IntervalUnit::Minutes), None);
        assert_eq!(parse_interval_minutes("", IntervalUnit::Minutes), None);
        assert_eq!(parse_interval_minutes("abc", IntervalUnit::Minutes), None);
        assert_eq!(parse_interval_minutes("1441", IntervalUnit::Minutes), None);
        assert_eq!(parse_interval_minutes("25", IntervalUnit::Hours), None);

        assert_eq!(interval_phrase(30), "30 min");
        assert_eq!(interval_phrase(60), "1 hr");
        assert_eq!(interval_phrase(120), "2 hr");
        assert_eq!(interval_phrase(90), "1 hr 30 min");
        assert_eq!(
            humanize_repeat_rule(Some("hourly_interval:60")),
            "Every 1 hr"
        );
        assert_eq!(
            humanize_repeat_rule(Some("hourly_interval:120")),
            "Every 2 hr"
        );
        assert_eq!(
            humanize_repeat_rule(Some("hourly_interval:30")),
            "Every 30 min"
        );
        assert_eq!(humanize_repeat_rule(Some("daily")), "Daily");
        assert_eq!(humanize_repeat_rule(Some("weekdays")), "Weekdays");
        assert_eq!(humanize_repeat_rule(None), "Once");
        assert_eq!(humanize_repeat_rule(Some("unknown")), "Once");
    }

    #[test]
    fn composer_previews_match_plain_english_examples() {
        let now = fixed_now(); // 10:00 local

        let at_lunch = build_reminder_schedule(
            ReminderMode::AtTime,
            now,
            0,
            0,
            "13:00",
            "1",
            IntervalUnit::Hours,
        )
        .unwrap();
        assert_eq!(at_lunch.preview, "Today · 1:00 PM · Once");
        assert_eq!(at_lunch.repeat_rule, None);

        let morning_daily = build_reminder_schedule(
            ReminderMode::AtTime,
            now,
            0,
            1,
            "9:30 am",
            "1",
            IntervalUnit::Hours,
        )
        .unwrap();
        assert_eq!(morning_daily.preview, "Tomorrow · 9:30 AM · Daily");
        assert_eq!(morning_daily.repeat_rule.as_deref(), Some("daily"));

        let every_hour = build_reminder_schedule(
            ReminderMode::Every,
            now,
            0,
            0,
            "1:00 PM",
            "1",
            IntervalUnit::Hours,
        )
        .unwrap();
        assert_eq!(every_hour.preview, "Every 1 hr · Next at 11:00 AM");
        assert_eq!(
            every_hour.repeat_rule.as_deref(),
            Some("hourly_interval:60")
        );
        assert_eq!(every_hour.trigger_at, now + chrono::Duration::minutes(60));

        let in_15 =
            build_reminder_schedule(ReminderMode::In, now, 0, 0, "", "", IntervalUnit::Hours)
                .unwrap();
        assert_eq!(in_15.preview, "Today · 10:15 AM · Once");

        let bad_time = build_reminder_schedule(
            ReminderMode::AtTime,
            now,
            0,
            0,
            "25:99",
            "1",
            IntervalUnit::Hours,
        )
        .unwrap_err();
        assert!(bad_time.contains("13:00"));

        let bad_interval = build_reminder_schedule(
            ReminderMode::Every,
            now,
            0,
            0,
            "1:00 PM",
            "0",
            IntervalUnit::Minutes,
        )
        .unwrap_err();
        assert!(bad_interval.contains("1–1440"));
    }

    #[test]
    fn trigger_labels_are_human_readable_in_12h() {
        let now = fixed_now();
        assert_eq!(
            format_trigger_relative("2026-12-30T15:00", now),
            "Today · 3:00 PM"
        );
        assert_eq!(
            format_trigger_relative("2026-12-31T09:30", now),
            "Tomorrow · 9:30 AM"
        );
        assert_eq!(
            format_trigger_relative("2027-01-04T08:05", now),
            "Jan 4, 2027 · 8:05 AM"
        );
        assert_eq!(
            format_trigger_relative("2026-12-20T21:15", now),
            "Dec 20 · 9:15 PM"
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
        assert_eq!(repeat_rule_for_index(3), None);

        assert_eq!(repeat_index_for_rule(None), 0);
        assert_eq!(repeat_index_for_rule(Some("daily")), 1);
        assert_eq!(repeat_index_for_rule(Some("weekdays")), 2);
        assert_eq!(repeat_index_for_rule(Some("hourly_interval:1")), 0);
        assert_eq!(
            interval_fields_for_minutes(60),
            ("1".to_owned(), IntervalUnit::Hours)
        );
        assert_eq!(
            interval_fields_for_minutes(120),
            ("2".to_owned(), IntervalUnit::Hours)
        );
        assert_eq!(
            interval_fields_for_minutes(1),
            ("1".to_owned(), IntervalUnit::Minutes)
        );
        assert_eq!(
            interval_fields_for_minutes(45),
            ("45".to_owned(), IntervalUnit::Minutes)
        );
    }
}
