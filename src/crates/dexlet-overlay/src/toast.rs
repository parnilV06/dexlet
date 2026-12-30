//! Reminder toast queue: 25 s dwell, hover pause, `+5m` snooze, and clean
//! Done / dismiss transitions. Pure state, no Windows calls.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use dexlet_core::ReminderKind;

/// How long the active toast stays visible without hover.
pub const TOAST_DURATION: Duration = Duration::from_secs(25);
/// Snooze delay for the `+5m` action.
pub const SNOOZE_DURATION: Duration = Duration::from_secs(5 * 60);

/// One reminder toast to display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastItem {
    pub title: String,
    pub subtitle: String,
    pub kind: ReminderKind,
}

/// Button actions on the active toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastAction {
    Done,
    Snooze,
    Dismiss,
}

struct ActiveToast {
    item: ToastItem,
    remaining: Duration,
}

struct SnoozedToast {
    due: Instant,
    item: ToastItem,
}

/// Ordered toast queue with hover pause and snooze scheduling.
pub struct ToastState {
    active: Option<ActiveToast>,
    queue: VecDeque<ToastItem>,
    snoozed: Vec<SnoozedToast>,
    last_tick: Instant,
}

impl ToastState {
    /// Create an empty toast queue.
    pub fn new(now: Instant) -> Self {
        Self {
            active: None,
            queue: VecDeque::new(),
            snoozed: Vec::new(),
            last_tick: now,
        }
    }

    /// Add a toast. When nothing is active it becomes active immediately with
    /// a fresh 25 s dwell; otherwise it waits in FIFO order.
    pub fn enqueue(&mut self, item: ToastItem, now: Instant) {
        self.advance_snoozes(now);
        if self.active.is_none() {
            self.active = Some(ActiveToast {
                item,
                remaining: TOAST_DURATION,
            });
            self.last_tick = now;
        } else {
            self.queue.push_back(item);
        }
    }

    /// The currently visible toast, if any.
    pub fn active(&self) -> Option<&ToastItem> {
        self.active.as_ref().map(|a| &a.item)
    }

    /// Number of queued toasts waiting behind the active one (`+N` badge).
    pub fn queued_count(&self) -> usize {
        self.queue.len()
    }

    /// Returns `true` when a toast is active.
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// Remaining dwell time of the active toast.
    #[cfg(test)]
    pub fn remaining(&self) -> Duration {
        self.active.as_ref().map_or(Duration::ZERO, |a| a.remaining)
    }

    /// Advance timers. `hovered` pauses the dwell; `display_allowed` is `false`
    /// while Dexlet is hidden (hotkey) or fullscreen-suppressed, which also
    /// pauses so the toast never expires unseen. Returns `true` if the active
    /// toast changed.
    pub fn tick(&mut self, now: Instant, hovered: bool, display_allowed: bool) -> bool {
        let before = self.active.as_ref().map(|a| a.item.clone());
        let elapsed = now.saturating_duration_since(self.last_tick);
        self.last_tick = now;

        if display_allowed && !hovered {
            if let Some(active) = self.active.as_mut() {
                active.remaining = active.remaining.saturating_sub(elapsed);
            }
        }
        if self.active.as_ref().is_some_and(|a| a.remaining.is_zero()) {
            self.advance_active();
        }
        self.advance_snoozes(now);
        self.active.as_ref().map(|a| a.item.clone()) != before
    }

    /// Apply an action from the active toast. Returns the affected item.
    pub fn apply(&mut self, action: ToastAction, now: Instant) -> Option<ToastItem> {
        let item = self.active.take().map(|a| a.item);
        if let Some(item) = item.as_ref() {
            if action == ToastAction::Snooze {
                self.snoozed.push(SnoozedToast {
                    due: now + SNOOZE_DURATION,
                    item: item.clone(),
                });
            }
        }
        self.advance_active();
        self.last_tick = now;
        item
    }

    /// Earliest instant the overlay should wake for a toast transition.
    pub fn next_deadline(&self, now: Instant) -> Option<Instant> {
        let active_due = self
            .active
            .as_ref()
            .map(|a| now + a.remaining.min(Duration::from_millis(250)));
        let snooze_due = self.snoozed.iter().map(|s| s.due).min();
        match (active_due, snooze_due) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    fn advance_active(&mut self) {
        self.active = self.queue.pop_front().map(|item| ActiveToast {
            item,
            remaining: TOAST_DURATION,
        });
    }

    fn advance_snoozes(&mut self, now: Instant) {
        let mut ready: Vec<ToastItem> = Vec::new();
        let mut keep: Vec<SnoozedToast> = Vec::new();
        for s in self.snoozed.drain(..) {
            if s.due <= now {
                ready.push(s.item);
            } else {
                keep.push(s);
            }
        }
        self.snoozed = keep;
        for item in ready {
            if self.active.is_none() {
                self.active = Some(ActiveToast {
                    item,
                    remaining: TOAST_DURATION,
                });
            } else {
                self.queue.push_back(item);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(title: &str) -> ToastItem {
        ToastItem {
            title: title.to_owned(),
            subtitle: "Every 1 hr".to_owned(),
            kind: ReminderKind::General,
        }
    }

    #[test]
    fn queue_preserves_fifo_order_and_reports_queued_count() {
        let t0 = Instant::now();
        let mut state = ToastState::new(t0);
        state.enqueue(item("First"), t0);
        state.enqueue(item("Second"), t0);
        state.enqueue(item("Third"), t0);
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("First"));
        assert_eq!(state.queued_count(), 2);

        let popped = state.apply(ToastAction::Dismiss, t0 + Duration::from_secs(1));
        assert_eq!(popped.map(|t| t.title), Some("First".to_owned()));
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Second"));
        assert_eq!(state.queued_count(), 1);

        state.apply(ToastAction::Done, t0 + Duration::from_secs(2));
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Third"));
        state.apply(ToastAction::Dismiss, t0 + Duration::from_secs(3));
        assert!(!state.is_active());
        assert_eq!(state.queued_count(), 0);
    }

    #[test]
    fn toast_expires_after_25s_and_hover_pauses_dwell() {
        let t0 = Instant::now();
        let mut state = ToastState::new(t0);
        state.enqueue(item("Ping"), t0);
        state.enqueue(item("Next"), t0);

        // Hovering pauses the timer.
        assert!(!state.tick(t0 + Duration::from_secs(30), true, true));
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Ping"));
        assert_eq!(state.remaining(), TOAST_DURATION);

        // Hidden / fullscreen-suppressed also pauses so it is not missed.
        assert!(!state.tick(t0 + Duration::from_secs(60), false, false));
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Ping"));

        // 24 s without hover keeps it visible; the next second advances.
        assert!(!state.tick(t0 + Duration::from_secs(84), false, true));
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Ping"));
        assert!(state.tick(t0 + Duration::from_secs(85), false, true));
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Next"));
    }

    #[test]
    fn snooze_reschedules_same_toast_five_minutes_later() {
        let t0 = Instant::now();
        let mut state = ToastState::new(t0);
        state.enqueue(item("Drink water"), t0);
        let snoozed = state.apply(ToastAction::Snooze, t0);
        assert_eq!(snoozed.map(|t| t.title), Some("Drink water".to_owned()));
        assert!(!state.is_active());
        assert_eq!(state.next_deadline(t0), Some(t0 + SNOOZE_DURATION));

        // Still waiting just before 5 minutes.
        state.tick(t0 + SNOOZE_DURATION - Duration::from_secs(1), false, true);
        assert!(!state.is_active());

        // Reappears at exactly +5m with a fresh full dwell.
        state.tick(t0 + SNOOZE_DURATION, false, true);
        assert_eq!(
            state.active().map(|t| t.title.as_str()),
            Some("Drink water")
        );
        assert_eq!(state.remaining(), TOAST_DURATION);
    }

    #[test]
    fn snoozed_toast_queues_behind_an_active_one() {
        let t0 = Instant::now();
        let mut state = ToastState::new(t0);
        state.enqueue(item("Snooze me"), t0);
        state.apply(ToastAction::Snooze, t0);
        state.enqueue(item("Fresh"), t0 + Duration::from_secs(1));
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Fresh"));
        // Hovering keeps the active toast from expiring while the snooze lands.
        state.tick(t0 + SNOOZE_DURATION, true, true);
        assert_eq!(state.queued_count(), 1);
        state.apply(ToastAction::Dismiss, t0 + SNOOZE_DURATION);
        assert_eq!(state.active().map(|t| t.title.as_str()), Some("Snooze me"));
    }
}
