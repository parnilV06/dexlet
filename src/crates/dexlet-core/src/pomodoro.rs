//! Monotonic `Instant`-driven Pomodoro focus & break state machine.

use std::time::{Duration, Instant};

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::db::Storage;
use crate::error::CoreResult;
use crate::models::AppSettings;

/// Active phase of the Pomodoro cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PomodoroPhase {
    #[default]
    Idle,
    Focus,
    ShortBreak,
    LongBreak,
}

impl PomodoroPhase {
    /// Returns the SQLite `phase` column value for non-idle phases.
    fn as_db_str(self) -> Option<&'static str> {
        match self {
            Self::Idle => None,
            Self::Focus => Some("focus"),
            Self::ShortBreak => Some("short_break"),
            Self::LongBreak => Some("long_break"),
        }
    }
}

/// Event emitted when a Pomodoro phase finishes or is skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PomodoroEvent {
    pub completed_phase: PomodoroPhase,
    pub next_phase: PomodoroPhase,
}

/// Drift-free Pomodoro engine backed by monotonic `std::time::Instant` clocks.
#[derive(Debug)]
pub struct PomodoroEngine {
    phase: PomodoroPhase,
    total: Duration,
    remaining: Duration,
    is_running: bool,
    last_resumed_at: Option<Instant>,
    completed_focus_blocks: u32,
    current_session_id: Option<i64>,
}

impl Default for PomodoroEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PomodoroEngine {
    /// Create a new idle [`PomodoroEngine`].
    pub fn new() -> Self {
        Self {
            phase: PomodoroPhase::Idle,
            total: Duration::ZERO,
            remaining: Duration::ZERO,
            is_running: false,
            last_resumed_at: None,
            completed_focus_blocks: 0,
            current_session_id: None,
        }
    }

    /// Current Pomodoro phase.
    pub fn phase(&self) -> PomodoroPhase {
        self.phase
    }

    /// Whether the timer is actively counting down.
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    /// Remaining duration in the current phase.
    pub fn remaining(&self) -> Duration {
        self.remaining
    }

    /// Normalized completion progress in `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        if self.total.is_zero() {
            return 0.0;
        }
        let elapsed = self.total.saturating_sub(self.remaining);
        (elapsed.as_secs_f32() / self.total.as_secs_f32()).clamp(0.0, 1.0)
    }

    /// Total completed focus blocks since engine creation.
    pub fn completed_focus_blocks(&self) -> u32 {
        self.completed_focus_blocks
    }

    /// Start a new `Focus` phase at `now`, persisting a row in `pomodoro_sessions`.
    pub fn start_focus(
        &mut self,
        now: Instant,
        storage: &Storage,
        settings: &AppSettings,
    ) -> CoreResult<()> {
        self.close_open_session(storage, false)?;
        let planned = Duration::from_secs(settings.pomodoro_focus_secs.max(1));
        self.begin_phase(PomodoroPhase::Focus, planned, now, storage)
    }

    /// Pause the running countdown, preserving remaining duration accurately.
    pub fn pause(&mut self, now: Instant) {
        if !self.is_running {
            return;
        }
        if let Some(resumed_at) = self.last_resumed_at.take() {
            let elapsed = now.saturating_duration_since(resumed_at);
            self.remaining = self.remaining.saturating_sub(elapsed);
        }
        self.is_running = false;
    }

    /// Resume a paused non-idle phase.
    pub fn resume(&mut self, now: Instant) {
        if self.phase == PomodoroPhase::Idle || self.is_running || self.remaining.is_zero() {
            return;
        }
        self.is_running = true;
        self.last_resumed_at = Some(now);
    }

    /// Abort any active phase and return to `Idle`.
    pub fn reset(&mut self, storage: &Storage) -> CoreResult<()> {
        self.close_open_session(storage, false)?;
        self.phase = PomodoroPhase::Idle;
        self.total = Duration::ZERO;
        self.remaining = Duration::ZERO;
        self.is_running = false;
        self.last_resumed_at = None;
        Ok(())
    }

    /// Advance the timer using the current monotonic clock.
    pub fn tick(
        &mut self,
        storage: &Storage,
        settings: &AppSettings,
    ) -> CoreResult<Option<PomodoroEvent>> {
        self.tick_at(Instant::now(), storage, settings)
    }

    /// Advance the timer to explicit monotonic timestamp `now`.
    pub fn tick_at(
        &mut self,
        now: Instant,
        storage: &Storage,
        settings: &AppSettings,
    ) -> CoreResult<Option<PomodoroEvent>> {
        if !self.is_running || self.phase == PomodoroPhase::Idle {
            return Ok(None);
        }

        if let Some(resumed_at) = self.last_resumed_at {
            let elapsed = now.saturating_duration_since(resumed_at);
            self.remaining = self.remaining.saturating_sub(elapsed);
            self.last_resumed_at = Some(now);
        }

        if self.remaining.is_zero() {
            let event = self.complete_current_phase(now, storage, settings)?;
            Ok(Some(event))
        } else {
            Ok(None)
        }
    }

    /// Immediately skip the current active phase and transition to the next one.
    pub fn skip_phase(
        &mut self,
        now: Instant,
        storage: &Storage,
        settings: &AppSettings,
    ) -> CoreResult<Option<PomodoroEvent>> {
        if self.phase == PomodoroPhase::Idle {
            return Ok(None);
        }
        let event = self.complete_current_phase(now, storage, settings)?;
        Ok(Some(event))
    }

    fn begin_phase(
        &mut self,
        phase: PomodoroPhase,
        planned: Duration,
        now: Instant,
        storage: &Storage,
    ) -> CoreResult<()> {
        let session_id = if let Some(db_phase) = phase.as_db_str() {
            let started_at = Local::now().to_rfc3339();
            Some(storage.insert_pomodoro_session(db_phase, planned.as_secs(), &started_at)?)
        } else {
            None
        };

        self.phase = phase;
        self.total = planned;
        self.remaining = planned;
        self.is_running = phase != PomodoroPhase::Idle;
        self.last_resumed_at = if self.is_running { Some(now) } else { None };
        self.current_session_id = session_id;
        Ok(())
    }

    fn complete_current_phase(
        &mut self,
        now: Instant,
        storage: &Storage,
        settings: &AppSettings,
    ) -> CoreResult<PomodoroEvent> {
        let completed_phase = self.phase;
        self.close_open_session(storage, true)?;

        let next_phase = match completed_phase {
            PomodoroPhase::Focus => {
                self.completed_focus_blocks = self.completed_focus_blocks.saturating_add(1);
                if self.completed_focus_blocks.is_multiple_of(4) {
                    let planned = Duration::from_secs(settings.pomodoro_long_break_secs.max(1));
                    self.begin_phase(PomodoroPhase::LongBreak, planned, now, storage)?;
                    PomodoroPhase::LongBreak
                } else {
                    let planned = Duration::from_secs(settings.pomodoro_short_break_secs.max(1));
                    self.begin_phase(PomodoroPhase::ShortBreak, planned, now, storage)?;
                    PomodoroPhase::ShortBreak
                }
            }
            PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak | PomodoroPhase::Idle => {
                self.phase = PomodoroPhase::Idle;
                self.total = Duration::ZERO;
                self.remaining = Duration::ZERO;
                self.is_running = false;
                self.last_resumed_at = None;
                PomodoroPhase::Idle
            }
        };

        Ok(PomodoroEvent {
            completed_phase,
            next_phase,
        })
    }

    fn close_open_session(&mut self, storage: &Storage, completed: bool) -> CoreResult<()> {
        if let Some(id) = self.current_session_id.take() {
            let actual_secs = self.total.saturating_sub(self.remaining).as_secs();
            let ended_at = Local::now().to_rfc3339();
            storage.complete_pomodoro_session(id, actual_secs, completed, &ended_at)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_short_break_and_fourth_block_long_break() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default(); // 25m focus, 5m short, 15m long
        let mut engine = PomodoroEngine::new();
        let mut now = Instant::now();

        for block in 1..=4u32 {
            engine.start_focus(now, &storage, &settings).unwrap();
            assert_eq!(engine.phase(), PomodoroPhase::Focus);
            assert!(engine.is_running());

            now += Duration::from_secs(settings.pomodoro_focus_secs);
            let event = engine.tick_at(now, &storage, &settings).unwrap().unwrap();
            assert_eq!(event.completed_phase, PomodoroPhase::Focus);
            assert_eq!(engine.completed_focus_blocks(), block);

            let expected_break = if block == 4 {
                PomodoroPhase::LongBreak
            } else {
                PomodoroPhase::ShortBreak
            };
            assert_eq!(event.next_phase, expected_break);
            assert_eq!(engine.phase(), expected_break);

            let break_secs = if block == 4 {
                settings.pomodoro_long_break_secs
            } else {
                settings.pomodoro_short_break_secs
            };
            now += Duration::from_secs(break_secs);
            let break_event = engine.tick_at(now, &storage, &settings).unwrap().unwrap();
            assert_eq!(break_event.completed_phase, expected_break);
            assert_eq!(break_event.next_phase, PomodoroPhase::Idle);
            assert_eq!(engine.phase(), PomodoroPhase::Idle);
            assert!(!engine.is_running());
        }

        // 4 focus + 4 break sessions persisted and marked completed.
        let sessions = storage.recent_pomodoro_sessions(20).unwrap();
        assert_eq!(sessions.len(), 8);
        assert!(sessions.iter().all(|s| s.completed));
        assert_eq!(sessions[0].phase, "long_break");
        assert_eq!(sessions[0].actual_secs, settings.pomodoro_long_break_secs);
    }

    #[test]
    fn pause_and_resume_preserve_elapsed_accuracy() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default();
        let mut engine = PomodoroEngine::new();
        let t0 = Instant::now();

        engine.start_focus(t0, &storage, &settings).unwrap();
        assert!((engine.progress() - 0.0).abs() < f32::EPSILON);

        // Run for 500s, pause for 300s, then resume.
        engine
            .tick_at(t0 + Duration::from_secs(500), &storage, &settings)
            .unwrap();
        assert_eq!(engine.remaining(), Duration::from_secs(1000));
        engine.pause(t0 + Duration::from_secs(500));
        assert!(!engine.is_running());

        // Ticking while paused does not advance remaining time.
        let ev = engine
            .tick_at(t0 + Duration::from_secs(800), &storage, &settings)
            .unwrap();
        assert!(ev.is_none());
        assert_eq!(engine.remaining(), Duration::from_secs(1000));

        // Resume and complete remaining 1000s.
        engine.resume(t0 + Duration::from_secs(800));
        assert!(engine.is_running());
        let ev = engine
            .tick_at(t0 + Duration::from_secs(1800), &storage, &settings)
            .unwrap()
            .unwrap();
        assert_eq!(ev.completed_phase, PomodoroPhase::Focus);
        assert_eq!(ev.next_phase, PomodoroPhase::ShortBreak);
    }

    #[test]
    fn reset_marks_open_session_incomplete() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = AppSettings::default();
        let mut engine = PomodoroEngine::new();
        let t0 = Instant::now();

        engine.start_focus(t0, &storage, &settings).unwrap();
        engine
            .tick_at(t0 + Duration::from_secs(120), &storage, &settings)
            .unwrap();
        engine.reset(&storage).unwrap();

        assert_eq!(engine.phase(), PomodoroPhase::Idle);
        assert!(!engine.is_running());
        let sessions = storage.recent_pomodoro_sessions(5).unwrap();
        assert_eq!(sessions.len(), 1);
        assert!(!sessions[0].completed);
        assert_eq!(sessions[0].actual_secs, 120);
        assert!(sessions[0].ended_at.is_some());
    }
}
