//! Local wall-clock reminder evaluation and hydration/stretch break nudges.

use chrono::{DateTime, Datelike, Duration as ChronoDuration, Local, Weekday};

use crate::db::Storage;
use crate::error::CoreResult;
use crate::models::{AppSettings, Reminder};

/// Evaluates persisted one-time and recurring reminders against `chrono::Local`.
#[derive(Debug, Default)]
pub struct ReminderScheduler {
    last_break_nudge_at_secs: Option<u64>,
}

impl ReminderScheduler {
    /// Create a new [`ReminderScheduler`].
    pub fn new() -> Self {
        Self {
            last_break_nudge_at_secs: None,
        }
    }

    /// Evaluate all enabled reminders in SQLite that are due at or before `now`.
    ///
    /// - One-time reminders (`repeat_rule == None`) fire once and are disabled.
    /// - Recurring reminders (`daily`, `weekdays`, `hourly_interval:<mins>`)
    ///   record `last_fired_at` and advance `trigger_at` to the next occurrence.
    pub fn evaluate_due(
        &self,
        now: DateTime<Local>,
        storage: &Storage,
    ) -> CoreResult<Vec<Reminder>> {
        let reminders = storage.list_reminders()?;
        let now_rfc = now.to_rfc3339();
        let mut due = Vec::new();

        for reminder in reminders {
            if !reminder.enabled {
                continue;
            }

            let Ok(parsed_trigger) = DateTime::parse_from_rfc3339(&reminder.trigger_at) else {
                continue;
            };
            let trigger_at = parsed_trigger.with_timezone(&Local);

            if now < trigger_at {
                continue;
            }

            if let Some(last_fired_str) = reminder.last_fired_at.as_deref() {
                if let Ok(parsed_last) = DateTime::parse_from_rfc3339(last_fired_str) {
                    let last_fired = parsed_last.with_timezone(&Local);
                    if last_fired >= trigger_at {
                        continue;
                    }
                }
            }

            match reminder.repeat_rule.as_deref() {
                None => {
                    if reminder.last_fired_at.is_some() {
                        continue;
                    }
                    storage.mark_reminder_fired(reminder.id, &now_rfc, None, false)?;
                    let mut fired = reminder;
                    fired.enabled = false;
                    fired.last_fired_at = Some(now_rfc.clone());
                    due.push(fired);
                }
                Some(rule) => {
                    if let Some(next_trigger) = compute_next_trigger(trigger_at, now, rule) {
                        let next_rfc = next_trigger.to_rfc3339();
                        storage.mark_reminder_fired(
                            reminder.id,
                            &now_rfc,
                            Some(&next_rfc),
                            true,
                        )?;
                        let mut fired = reminder;
                        fired.trigger_at = next_rfc;
                        fired.last_fired_at = Some(now_rfc.clone());
                        due.push(fired);
                    } else {
                        // Unknown or invalid repeat rule: disable to prevent spin-firing.
                        storage.mark_reminder_fired(reminder.id, &now_rfc, None, false)?;
                        let mut fired = reminder;
                        fired.enabled = false;
                        fired.last_fired_at = Some(now_rfc.clone());
                        due.push(fired);
                    }
                }
            }
        }

        Ok(due)
    }

    /// Returns `true` when the user has worked continuously long enough to
    /// deserve a hydration/stretch nudge based on `settings.pomodoro_focus_secs`.
    pub fn should_trigger_break_nudge(
        &mut self,
        continuous_active_secs: u64,
        settings: &AppSettings,
    ) -> bool {
        let interval_mins = (settings.pomodoro_focus_secs / 60).max(1);
        self.should_trigger_break_nudge_mins(continuous_active_secs, interval_mins)
    }

    /// Continuous-work nudge with an explicit interval in minutes. Used by the
    /// overlay only when no enabled `break` reminder exists (the default
    /// "Take a break" reminder supersedes this legacy nudge).
    pub fn should_trigger_break_nudge_mins(
        &mut self,
        continuous_active_secs: u64,
        interval_mins: u64,
    ) -> bool {
        if continuous_active_secs == 0 || interval_mins == 0 {
            self.last_break_nudge_at_secs = None;
            return false;
        }

        let interval = interval_mins.saturating_mul(60).max(60);
        if continuous_active_secs < interval {
            return false;
        }

        let should_fire = match self.last_break_nudge_at_secs {
            None => true,
            Some(prev) if continuous_active_secs < prev => true,
            Some(prev) => continuous_active_secs.saturating_sub(prev) >= interval,
        };

        if should_fire {
            self.last_break_nudge_at_secs = Some(continuous_active_secs);
        }
        should_fire
    }
}

fn compute_next_trigger(
    trigger_at: DateTime<Local>,
    now: DateTime<Local>,
    rule: &str,
) -> Option<DateTime<Local>> {
    match rule.trim() {
        "daily" => {
            let mut next = trigger_at + ChronoDuration::days(1);
            while next <= now {
                next += ChronoDuration::days(1);
            }
            Some(next)
        }
        "weekdays" => {
            let mut next = trigger_at + ChronoDuration::days(1);
            while next <= now || matches!(next.weekday(), Weekday::Sat | Weekday::Sun) {
                next += ChronoDuration::days(1);
            }
            Some(next)
        }
        other => {
            let mins_str = other.strip_prefix("hourly_interval:")?;
            let mins: i64 = mins_str.trim().parse().ok()?;
            if mins <= 0 {
                return None;
            }
            Some(now + ChronoDuration::minutes(mins))
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn dt(year: i32, month: u32, day: u32, hour: u32, min: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(year, month, day, hour, min, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn one_time_reminder_fires_once_and_disables() {
        let storage = Storage::open_in_memory().unwrap();
        let scheduler = ReminderScheduler::new();

        // 2026-12-15 is a Tuesday.
        let trigger = dt(2026, 12, 15, 10, 0);
        storage
            .add_reminder("Check oven", &trigger.to_rfc3339(), None)
            .unwrap();

        let early = scheduler
            .evaluate_due(dt(2026, 12, 15, 9, 59), &storage)
            .unwrap();
        assert!(early.is_empty());

        let fired = scheduler
            .evaluate_due(dt(2026, 12, 15, 10, 0), &storage)
            .unwrap();
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].title, "Check oven");
        assert!(!fired[0].enabled);

        let again = scheduler
            .evaluate_due(dt(2026, 12, 15, 10, 5), &storage)
            .unwrap();
        assert!(again.is_empty());
    }

    #[test]
    fn recurring_rules_advance_trigger_and_prevent_double_fire() {
        let storage = Storage::open_in_memory().unwrap();
        let scheduler = ReminderScheduler::new();

        // 2026-12-18 is a Friday.
        let fri = dt(2026, 12, 18, 9, 0);
        let daily = storage
            .add_reminder("Daily standup", &fri.to_rfc3339(), Some("daily"))
            .unwrap();
        let weekdays = storage
            .add_reminder("Weekday sync", &fri.to_rfc3339(), Some("weekdays"))
            .unwrap();
        let interval = storage
            .add_reminder("Stretch", &fri.to_rfc3339(), Some("hourly_interval:30"))
            .unwrap();

        let fired = scheduler.evaluate_due(fri, &storage).unwrap();
        assert_eq!(fired.len(), 3);

        // Immediately re-evaluating must not double-fire any of them.
        assert!(scheduler.evaluate_due(fri, &storage).unwrap().is_empty());

        let all = storage.list_reminders().unwrap();
        let find = |id: i64| all.iter().find(|r| r.id == id).unwrap().clone();

        let daily_next = DateTime::parse_from_rfc3339(&find(daily.id).trigger_at)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(daily_next, dt(2026, 12, 19, 9, 0));

        // Friday -> next weekday is Monday 2026-12-21.
        let weekday_next = DateTime::parse_from_rfc3339(&find(weekdays.id).trigger_at)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(weekday_next, dt(2026, 12, 21, 9, 0));

        let interval_next = DateTime::parse_from_rfc3339(&find(interval.id).trigger_at)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(interval_next, dt(2026, 12, 18, 9, 30));
    }

    #[test]
    fn hourly_interval_rules_fire_every_60_and_120_minutes() {
        let storage = Storage::open_in_memory().unwrap();
        let scheduler = ReminderScheduler::new();

        let start = dt(2026, 12, 18, 9, 0);
        let hourly = storage
            .add_reminder(
                "Drink water",
                &(start + ChronoDuration::minutes(60)).to_rfc3339(),
                Some("hourly_interval:60"),
            )
            .unwrap();
        let two_hourly = storage
            .add_reminder(
                "Stretch",
                &(start + ChronoDuration::minutes(120)).to_rfc3339(),
                Some("hourly_interval:120"),
            )
            .unwrap();

        // Nothing fires before the first interval elapses ("start after" behaviour).
        assert!(scheduler.evaluate_due(start, &storage).unwrap().is_empty());
        assert!(scheduler
            .evaluate_due(start + ChronoDuration::minutes(59), &storage)
            .unwrap()
            .is_empty());

        // At +60 min only the hourly reminder fires and advances by 60 minutes.
        let fired_hour = scheduler
            .evaluate_due(start + ChronoDuration::minutes(60), &storage)
            .unwrap();
        assert_eq!(fired_hour.len(), 1);
        assert_eq!(fired_hour[0].id, hourly.id);
        let all = storage.list_reminders().unwrap();
        let next_hour = all.iter().find(|r| r.id == hourly.id).unwrap();
        let next_hour_at = DateTime::parse_from_rfc3339(&next_hour.trigger_at)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(next_hour_at, start + ChronoDuration::minutes(120));

        // At +120 min both the hourly reminder and the 120-minute reminder fire.
        let fired = scheduler
            .evaluate_due(start + ChronoDuration::minutes(120), &storage)
            .unwrap();
        let fired_ids: Vec<i64> = fired.iter().map(|r| r.id).collect();
        assert!(fired_ids.contains(&hourly.id));
        assert!(fired_ids.contains(&two_hourly.id));
        let all = storage.list_reminders().unwrap();
        let next_two_hourly = all.iter().find(|r| r.id == two_hourly.id).unwrap();
        let next_two_hourly_at = DateTime::parse_from_rfc3339(&next_two_hourly.trigger_at)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(next_two_hourly_at, start + ChronoDuration::minutes(240));

        // No double-fire on the same instant.
        assert!(scheduler
            .evaluate_due(start + ChronoDuration::minutes(120), &storage)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn one_minute_interval_fires_after_sixty_seconds_and_advances() {
        let storage = Storage::open_in_memory().unwrap();
        let scheduler = ReminderScheduler::new();
        let start = dt(2026, 12, 18, 9, 0);
        let trial = storage
            .add_reminder(
                "Trial 1m",
                &(start + ChronoDuration::minutes(1)).to_rfc3339(),
                Some("hourly_interval:1"),
            )
            .unwrap();

        assert!(scheduler.evaluate_due(start, &storage).unwrap().is_empty());
        let fired = scheduler
            .evaluate_due(start + ChronoDuration::minutes(1), &storage)
            .unwrap();
        assert!(fired.iter().any(|r| r.id == trial.id));
        let all = storage.list_reminders().unwrap();
        let next = all.iter().find(|r| r.id == trial.id).unwrap();
        let next_at = DateTime::parse_from_rfc3339(&next.trigger_at)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(next_at, start + ChronoDuration::minutes(2));
    }

    #[test]
    fn break_nudge_respects_interval_and_reset() {
        let mut scheduler = ReminderScheduler::new();
        let settings = AppSettings::default(); // 1500s focus interval

        assert!(!scheduler.should_trigger_break_nudge(0, &settings));
        assert!(!scheduler.should_trigger_break_nudge(1499, &settings));
        assert!(scheduler.should_trigger_break_nudge(1500, &settings));
        assert!(!scheduler.should_trigger_break_nudge(2000, &settings));
        assert!(scheduler.should_trigger_break_nudge(3000, &settings));

        // Reset streak after break.
        assert!(!scheduler.should_trigger_break_nudge(0, &settings));
        assert!(scheduler.should_trigger_break_nudge(1500, &settings));
    }
}
