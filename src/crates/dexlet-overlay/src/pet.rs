//! Autonomous pet state machine, mood priority resolution, blink & micro-animations.

use std::time::{Duration, Instant};

use chrono::{DateTime, Local, Timelike};
use dexlet_core::{PetReaction, PomodoroPhase};

use crate::render::mascot::MascotPose;

/// High-level mascot mood rendered by `render::expressions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PetMood {
    #[default]
    NeutralIdle,
    Drowsy,
    Sleep,
    TaskComplete,
    PetClicked,
    ReminderPing,
    SkepticalCheck,
    OverdueAlert,
    PomodoroFocus,
    DeepFlow,
    BreakHydration,
    CodingMode,
    LateNightOwl,
}

/// Non-intrusive autonomous micro-animations fired every 2–4 minutes while active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicroAnim {
    SparkPulse,
    CuriousTilt,
    MicroHop,
    LeftRightScan,
    QuickYawn,
}

/// Runtime signals fed into [`PetStateMachine::tick`] on each update.
#[derive(Debug, Clone, Default)]
pub struct PetContext {
    pub is_idle: bool,
    pub is_deep_sleep: bool,
    pub is_coding_app: bool,
    pub is_distraction_app: bool,
    pub pomodoro_phase: PomodoroPhase,
    pub completed_focus_blocks: u32,
    pub continuous_active_secs: u64,
    pub break_nudge_active: bool,
    /// Raw cursor delta `(dx, dy)` in pixels relative to mascot center.
    pub cursor_delta: Option<(f32, f32)>,
}

const DEEP_FLOW_ACTIVE_SECS: u64 = 45 * 60;
const BLINK_DURATION_MS: u64 = 120;

/// Deterministic priority-ordered mascot state machine.
pub struct PetStateMachine {
    rng_state: u64,
    manual_sleep: bool,
    active_reaction: Option<(PetReaction, Instant)>,
    clicked_until: Option<Instant>,
    next_blink_at: Instant,
    blink_until: Option<Instant>,
    next_micro_at: Instant,
    active_micro: Option<(MicroAnim, Instant, Instant)>, // (kind, started, ends)
    last_distraction_check_active: bool,
}

impl PetStateMachine {
    /// Create a new [`PetStateMachine`] initialized at `now`.
    pub fn new(now: Instant) -> Self {
        let mut sm = Self {
            rng_state: 0xD3E1_E75A_C0DE_1001,
            manual_sleep: false,
            active_reaction: None,
            clicked_until: None,
            next_blink_at: now + Duration::from_secs(4),
            blink_until: None,
            next_micro_at: now + Duration::from_secs(150),
            active_micro: None,
            last_distraction_check_active: false,
        };
        sm.schedule_next_blink(now);
        sm.schedule_next_micro(now);
        sm
    }

    /// Trigger a transient reaction that overrides base mood until expiry.
    pub fn trigger_reaction(&mut self, reaction: PetReaction, now: Instant) {
        let duration_ms = match reaction {
            PetReaction::TaskComplete => 1800,
            PetReaction::ReminderPing => 3000,
            PetReaction::SkepticalCheck => 2000,
            PetReaction::OverdueAlert => 2000,
        };
        self.active_reaction = Some((reaction, now + Duration::from_millis(duration_ms)));
    }

    /// Trigger the `PetClicked` blissful reaction (double-click on Dexlet).
    pub fn trigger_pet_clicked(&mut self, now: Instant) {
        // Represented using a dedicated expiry slot so we don't alter `dexlet-core::PetReaction`.
        self.clicked_until = None;
        self.active_reaction = None;
        self.clicked_until = Some(now + Duration::from_millis(1200));
    }

    /// Toggle manual `Sleep / Hide` mode. Returns the new sleep state.
    pub fn toggle_manual_sleep(&mut self) -> bool {
        self.manual_sleep = !self.manual_sleep;
        self.manual_sleep
    }

    /// Clear manual sleep mode and any expired transient state.
    pub fn wake(&mut self) {
        self.manual_sleep = false;
    }

    /// Compute the soonest deadline when visual state might change.
    pub fn next_wakeup(&self, now: Instant) -> Instant {
        let mut next = now + Duration::from_secs(1);

        if let Some((_, expires)) = self.active_reaction {
            next = next.min(expires);
        }
        if let Some(until) = self.clicked_until {
            next = next.min(until);
        }
        if let Some(until) = self.blink_until {
            next = next.min(until);
        } else {
            next = next.min(self.next_blink_at);
        }
        if let Some((_, _, ends)) = self.active_micro {
            next = next.min(now + Duration::from_millis(50)).min(ends);
        } else {
            next = next.min(self.next_micro_at);
        }

        next.max(now + Duration::from_millis(16))
    }

    /// Evaluate priority-ordered mood, blink, cursor glance, and micro-animations.
    pub fn tick(
        &mut self,
        now: Instant,
        local_now: DateTime<Local>,
        ctx: &PetContext,
    ) -> MascotPose {
        // 1. Expire finished transient states.
        if let Some((_, expires)) = self.active_reaction {
            if now >= expires {
                self.active_reaction = None;
            }
        }
        if let Some(until) = self.clicked_until {
            if now >= until {
                self.clicked_until = None;
            }
        }

        // Trigger SkepticalCheck on edge transition into a distraction app during Focus.
        let distraction_now = ctx.is_distraction_app && ctx.pomodoro_phase == PomodoroPhase::Focus;
        if distraction_now && !self.last_distraction_check_active {
            self.trigger_reaction(PetReaction::SkepticalCheck, now);
        }
        self.last_distraction_check_active = distraction_now;

        // 2. Resolve highest-priority mood.
        let mood = self.resolve_mood(local_now, ctx);

        // 3. Natural blinking (only in active alert/baseline moods).
        let can_blink = matches!(
            mood,
            PetMood::NeutralIdle
                | PetMood::CodingMode
                | PetMood::LateNightOwl
                | PetMood::PomodoroFocus
                | PetMood::DeepFlow
        );
        let blink_scale = if can_blink {
            self.step_blink(now)
        } else {
            self.blink_until = None;
            1.0
        };

        // 4. Autonomous micro-animations (active non-idle/non-sleep only).
        let can_micro = matches!(
            mood,
            PetMood::NeutralIdle | PetMood::CodingMode | PetMood::LateNightOwl
        );
        let micro_offsets = if can_micro {
            self.step_micro_anim(now)
        } else {
            self.active_micro = None;
            MicroOffsets::default()
        };

        // 5. Clamped cursor glance offset (±3.5 px X, ±2.0 px Y).
        let (glance_x, glance_y) = if can_blink {
            if let Some((dx, dy)) = ctx.cursor_delta {
                (
                    (dx / 180.0).clamp(-1.0, 1.0) * 3.5,
                    (dy / 180.0).clamp(-1.0, 1.0) * 2.0,
                )
            } else {
                (0.0, 0.0)
            }
        } else {
            (0.0, 0.0)
        };

        // 6. Mood-derived baseline antenna tilt.
        let base_antenna_tilt = match mood {
            PetMood::Drowsy => 0.24,
            PetMood::Sleep => 0.42,
            PetMood::TaskComplete => -0.10,
            _ => (glance_x / 3.5) * 0.14,
        };

        MascotPose {
            mood,
            eye_offset_x: (glance_x + micro_offsets.eye_x).clamp(-3.5, 3.5),
            eye_offset_y: glance_y.clamp(-2.0, 2.0),
            blink_scale,
            body_offset_y: micro_offsets.body_y,
            body_tilt_deg: micro_offsets.body_tilt_deg,
            antenna_tilt_rad: base_antenna_tilt,
            spark_scale: micro_offsets.spark_scale,
            yawning: micro_offsets.yawning,
            show_reminder_ring: mood == PetMood::ReminderPing,
        }
    }

    fn resolve_mood(&self, local_now: DateTime<Local>, ctx: &PetContext) -> PetMood {
        if self.clicked_until.is_some() {
            return PetMood::PetClicked;
        }
        if let Some((reaction, _)) = self.active_reaction {
            return match reaction {
                PetReaction::TaskComplete => PetMood::TaskComplete,
                PetReaction::ReminderPing => PetMood::ReminderPing,
                PetReaction::SkepticalCheck => PetMood::SkepticalCheck,
                PetReaction::OverdueAlert => PetMood::OverdueAlert,
            };
        }
        if self.manual_sleep || ctx.is_deep_sleep {
            return PetMood::Sleep;
        }
        if ctx.is_idle {
            return PetMood::Drowsy;
        }
        match ctx.pomodoro_phase {
            PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak => return PetMood::BreakHydration,
            PomodoroPhase::Focus => {
                if ctx.completed_focus_blocks >= 2
                    || ctx.continuous_active_secs >= DEEP_FLOW_ACTIVE_SECS
                {
                    return PetMood::DeepFlow;
                }
                return PetMood::PomodoroFocus;
            }
            PomodoroPhase::Idle => {}
        }
        if ctx.break_nudge_active {
            return PetMood::BreakHydration;
        }
        if ctx.is_coding_app {
            return PetMood::CodingMode;
        }
        if is_late_night(local_now) {
            return PetMood::LateNightOwl;
        }
        PetMood::NeutralIdle
    }

    fn step_blink(&mut self, now: Instant) -> f32 {
        if let Some(until) = self.blink_until {
            if now < until {
                return 0.15;
            }
            self.blink_until = None;
            self.schedule_next_blink(now);
            return 1.0;
        }

        if now >= self.next_blink_at {
            self.blink_until = Some(now + Duration::from_millis(BLINK_DURATION_MS));
            return 0.15;
        }

        1.0
    }

    fn step_micro_anim(&mut self, now: Instant) -> MicroOffsets {
        if let Some((kind, started, ends)) = self.active_micro {
            if now >= ends {
                self.active_micro = None;
                self.schedule_next_micro(now);
                return MicroOffsets::default();
            }

            let total = ends
                .saturating_duration_since(started)
                .as_secs_f32()
                .max(0.001);
            let t = (now.saturating_duration_since(started).as_secs_f32() / total).clamp(0.0, 1.0);
            let wave = (t * std::f32::consts::PI).sin();

            return match kind {
                MicroAnim::SparkPulse => MicroOffsets {
                    spark_scale: 1.0 + 0.35 * wave,
                    ..Default::default()
                },
                MicroAnim::CuriousTilt => MicroOffsets {
                    body_tilt_deg: 7.0 * wave,
                    ..Default::default()
                },
                MicroAnim::MicroHop => MicroOffsets {
                    body_y: -5.0 * wave,
                    ..Default::default()
                },
                MicroAnim::LeftRightScan => MicroOffsets {
                    eye_x: (t * std::f32::consts::TAU).sin() * 2.5,
                    ..Default::default()
                },
                MicroAnim::QuickYawn => MicroOffsets {
                    yawning: true,
                    ..Default::default()
                },
            };
        }

        if now >= self.next_micro_at {
            let pick = self.next_rand() % 5;
            let (kind, dur_ms) = match pick {
                0 => (MicroAnim::SparkPulse, 550),
                1 => (MicroAnim::CuriousTilt, 650),
                2 => (MicroAnim::MicroHop, 420),
                3 => (MicroAnim::LeftRightScan, 800),
                _ => (MicroAnim::QuickYawn, 900),
            };
            self.active_micro = Some((kind, now, now + Duration::from_millis(dur_ms)));
        }

        MicroOffsets::default()
    }

    fn schedule_next_blink(&mut self, now: Instant) {
        let jitter = self.next_rand() % 2001; // 0..=2000 ms
        self.next_blink_at = now + Duration::from_millis(3000 + jitter);
    }

    fn schedule_next_micro(&mut self, now: Instant) {
        let jitter = self.next_rand() % 121; // 0..=120 s
        self.next_micro_at = now + Duration::from_secs(120 + jitter);
    }

    fn next_rand(&mut self) -> u64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.rng_state >> 32
    }
}

#[derive(Debug, Clone, Copy)]
struct MicroOffsets {
    eye_x: f32,
    body_y: f32,
    body_tilt_deg: f32,
    spark_scale: f32,
    yawning: bool,
}

impl Default for MicroOffsets {
    fn default() -> Self {
        Self {
            eye_x: 0.0,
            body_y: 0.0,
            body_tilt_deg: 0.0,
            spark_scale: 1.0,
            yawning: false,
        }
    }
}

/// Returns `true` between `23:30` and `03:59` local time.
fn is_late_night(local_now: DateTime<Local>) -> bool {
    let hour = local_now.hour();
    let min = local_now.minute();
    (hour == 23 && min >= 30) || hour < 4
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn wall(hour: u32, min: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, 15, hour, min, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn neutral_blink_cycle_and_revert() {
        let t0 = Instant::now();
        let mut sm = PetStateMachine::new(t0);
        let ctx = PetContext::default();

        let p0 = sm.tick(t0, wall(14, 0), &ctx);
        assert_eq!(p0.mood, PetMood::NeutralIdle);
        assert!((p0.blink_scale - 1.0).abs() < f32::EPSILON);

        let blink_start = sm.next_blink_at;
        let p_blink = sm.tick(blink_start, wall(14, 0), &ctx);
        assert!(p_blink.blink_scale < 0.5);

        let p_after = sm.tick(blink_start + Duration::from_millis(150), wall(14, 0), &ctx);
        assert!((p_after.blink_scale - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn mood_priority_covers_idle_sleep_focus_coding_late_night() {
        let t0 = Instant::now();
        let mut sm = PetStateMachine::new(t0);
        let day = wall(14, 0);

        let late_pose = sm.tick(t0, wall(23, 45), &PetContext::default());
        assert_eq!(late_pose.mood, PetMood::LateNightOwl);

        let coding_ctx = PetContext {
            is_coding_app: true,
            ..Default::default()
        };
        assert_eq!(sm.tick(t0, day, &coding_ctx).mood, PetMood::CodingMode);

        let focus_ctx = PetContext {
            is_coding_app: true,
            pomodoro_phase: PomodoroPhase::Focus,
            ..Default::default()
        };
        assert_eq!(sm.tick(t0, day, &focus_ctx).mood, PetMood::PomodoroFocus);

        let deep_flow_ctx = PetContext {
            pomodoro_phase: PomodoroPhase::Focus,
            completed_focus_blocks: 2,
            ..Default::default()
        };
        assert_eq!(sm.tick(t0, day, &deep_flow_ctx).mood, PetMood::DeepFlow);

        let drowsy_ctx = PetContext {
            is_idle: true,
            pomodoro_phase: PomodoroPhase::Focus,
            ..Default::default()
        };
        assert_eq!(sm.tick(t0, day, &drowsy_ctx).mood, PetMood::Drowsy);

        let sleep_ctx = PetContext {
            is_idle: true,
            is_deep_sleep: true,
            ..Default::default()
        };
        assert_eq!(sm.tick(t0, day, &sleep_ctx).mood, PetMood::Sleep);

        // Transient TaskComplete overrides even CodingMode and auto-reverts.
        sm.trigger_reaction(PetReaction::TaskComplete, t0);
        assert_eq!(sm.tick(t0, day, &coding_ctx).mood, PetMood::TaskComplete);
        assert_eq!(
            sm.tick(t0 + Duration::from_millis(1850), day, &coding_ctx)
                .mood,
            PetMood::CodingMode
        );

        // Double-click PetClicked lasts 1200 ms and auto-reverts.
        sm.trigger_pet_clicked(t0);
        assert_eq!(sm.tick(t0, day, &coding_ctx).mood, PetMood::PetClicked);
        assert_eq!(
            sm.tick(t0 + Duration::from_millis(1250), day, &coding_ctx)
                .mood,
            PetMood::CodingMode
        );
    }

    #[test]
    fn manual_sleep_toggle_and_wake() {
        let t0 = Instant::now();
        let mut sm = PetStateMachine::new(t0);
        assert!(sm.toggle_manual_sleep());
        assert_eq!(
            sm.tick(t0, wall(12, 0), &PetContext::default()).mood,
            PetMood::Sleep
        );
        sm.wake();
        assert_eq!(
            sm.tick(t0, wall(12, 0), &PetContext::default()).mood,
            PetMood::NeutralIdle
        );
    }
}
