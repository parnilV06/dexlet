//! Autonomous pet state machine, mood priority resolution, blink, reminder
//! reactions, and richer idle micro-actions.

use std::time::{Duration, Instant};

use chrono::{DateTime, Local, Timelike};
use dexlet_core::{PetReaction, PomodoroPhase, ReminderKind};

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
    WaterReminder,
    BreakReminder,
    SkepticalCheck,
    OverdueAlert,
    PomodoroFocus,
    DeepFlow,
    BreakHydration,
    CodingMode,
    LateNightOwl,
}

/// Autonomous idle micro-actions fired every `25–55 s` while awake and idle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MicroAnim {
    SparkPulse,
    CuriousGlance,
    Wink,
    MiniHop,
    VisorGlint,
    AntennaTwinkle,
    SleepyYawn,
    CheekBlush,
}

impl MicroAnim {
    /// All ambient micro-actions in selection order.
    pub const ALL: [Self; 8] = [
        Self::SparkPulse,
        Self::CuriousGlance,
        Self::Wink,
        Self::MiniHop,
        Self::VisorGlint,
        Self::AntennaTwinkle,
        Self::SleepyYawn,
        Self::CheekBlush,
    ];

    fn duration_ms(self, late_night: bool) -> u64 {
        match self {
            Self::SparkPulse => 550,
            Self::CuriousGlance => 900,
            Self::Wink => 420,
            Self::MiniHop => 520,
            Self::VisorGlint => 850,
            Self::AntennaTwinkle => 700,
            Self::SleepyYawn => {
                if late_night {
                    1500
                } else {
                    1000
                }
            }
            Self::CheekBlush => 950,
        }
    }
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
    /// Popover is open: keep ambient idle life quiet.
    pub popover_open: bool,
    /// A reminder toast is showing: keep ambient idle life quiet.
    pub toast_active: bool,
    /// Desktop Glide roam is active.
    pub roam_active: bool,
    pub roam_tilt_deg: f32,
    pub roam_trail: f32,
    pub roam_dir: f32,
}

const DEEP_FLOW_ACTIVE_SECS: u64 = 45 * 60;
const BLINK_DURATION_MS: u64 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReactionKind {
    TaskComplete,
    ReminderPing,
    SkepticalCheck,
    OverdueAlert,
    WaterReminder,
    BreakReminder,
}

impl ReactionKind {
    fn duration(self) -> Duration {
        let ms = match self {
            Self::TaskComplete => 1800,
            Self::ReminderPing => 3500,
            Self::SkepticalCheck => 2000,
            Self::OverdueAlert => 2000,
            Self::WaterReminder => 4200,
            Self::BreakReminder => 4600,
        };
        Duration::from_millis(ms)
    }

    fn mood(self) -> PetMood {
        match self {
            Self::TaskComplete => PetMood::TaskComplete,
            Self::ReminderPing => PetMood::ReminderPing,
            Self::SkepticalCheck => PetMood::SkepticalCheck,
            Self::OverdueAlert => PetMood::OverdueAlert,
            Self::WaterReminder => PetMood::WaterReminder,
            Self::BreakReminder => PetMood::BreakReminder,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ActiveReaction {
    kind: ReactionKind,
    started: Instant,
    expires: Instant,
}

/// Deterministic priority-ordered mascot state machine.
pub struct PetStateMachine {
    rng_state: u64,
    manual_sleep: bool,
    active_reaction: Option<ActiveReaction>,
    clicked_until: Option<Instant>,
    next_blink_at: Instant,
    blink_until: Option<Instant>,
    next_micro_at: Instant,
    active_micro: Option<(MicroAnim, Instant, Instant)>, // (kind, started, ends)
    last_micro: Option<MicroAnim>,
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
            next_micro_at: now + Duration::from_secs(35),
            active_micro: None,
            last_micro: None,
            last_distraction_check_active: false,
        };
        sm.schedule_next_blink(now);
        sm.schedule_next_micro(now);
        sm
    }

    /// Trigger a transient reaction that overrides base mood until expiry.
    pub fn trigger_reaction(&mut self, reaction: PetReaction, now: Instant) {
        let kind = match reaction {
            PetReaction::TaskComplete => ReactionKind::TaskComplete,
            PetReaction::ReminderPing => ReactionKind::ReminderPing,
            PetReaction::SkepticalCheck => ReactionKind::SkepticalCheck,
            PetReaction::OverdueAlert => ReactionKind::OverdueAlert,
        };
        self.start_reaction(kind, now);
    }

    /// Trigger the styled reminder reaction (`Water`, `Break`, or general bell).
    pub fn trigger_reminder_mood(&mut self, kind: ReminderKind, now: Instant) {
        let reaction = match kind {
            ReminderKind::Water => ReactionKind::WaterReminder,
            ReminderKind::Break => ReactionKind::BreakReminder,
            ReminderKind::General => ReactionKind::ReminderPing,
        };
        self.start_reaction(reaction, now);
    }

    fn start_reaction(&mut self, kind: ReactionKind, now: Instant) {
        self.clicked_until = None;
        self.active_reaction = Some(ActiveReaction {
            kind,
            started: now,
            expires: now + kind.duration(),
        });
    }

    /// Trigger the `PetClicked` blissful reaction (double-click on Dexlet).
    pub fn trigger_pet_clicked(&mut self, now: Instant) {
        self.active_reaction = None;
        self.clicked_until = Some(now + Duration::from_millis(1200));
    }

    /// Toggle manual `Sleep / Hide` mode. Returns the new sleep state.
    pub fn toggle_manual_sleep(&mut self) -> bool {
        self.manual_sleep = !self.manual_sleep;
        self.manual_sleep
    }

    /// Returns `true` while the pet is manually sleeping.
    pub fn is_manual_sleep(&self) -> bool {
        self.manual_sleep
    }

    /// Clear manual sleep mode and any expired transient state.
    pub fn wake(&mut self) {
        self.manual_sleep = false;
    }

    /// Active micro-action, if one is playing.
    #[cfg(test)]
    pub fn active_micro_kind(&self) -> Option<MicroAnim> {
        self.active_micro.map(|(kind, _, _)| kind)
    }

    /// Compute the soonest deadline when visual state might change.
    pub fn next_wakeup(&self, now: Instant) -> Instant {
        let mut next = now + Duration::from_secs(1);

        if let Some(reaction) = self.active_reaction {
            next = next
                .min(reaction.expires)
                .min(now + Duration::from_millis(33));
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

    /// Evaluate priority-ordered mood, blink, cursor glance, reactions and
    /// ambient idle micro-actions.
    pub fn tick(
        &mut self,
        now: Instant,
        local_now: DateTime<Local>,
        ctx: &PetContext,
    ) -> MascotPose {
        // 1. Expire finished transient states.
        if let Some(reaction) = self.active_reaction {
            if now >= reaction.expires {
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

        // 4. Ambient idle micro-actions only when awake, calm, and unobstructed.
        let can_micro = matches!(
            mood,
            PetMood::NeutralIdle | PetMood::CodingMode | PetMood::LateNightOwl
        ) && !ctx.is_idle
            && !ctx.popover_open
            && !ctx.toast_active
            && !ctx.roam_active;
        let micro_offsets = if can_micro {
            self.step_micro_anim(now, local_now)
        } else {
            self.active_micro = None;
            MicroOffsets::default()
        };

        // 5. Reaction animation progress + styled body motion.
        let reaction_t = self
            .active_reaction
            .map(|r| {
                let total = r.expires.saturating_duration_since(r.started).as_secs_f32();
                if total <= 0.0 {
                    1.0
                } else {
                    (now.saturating_duration_since(r.started).as_secs_f32() / total).clamp(0.0, 1.0)
                }
            })
            .unwrap_or(0.0);
        let mut body_y = micro_offsets.body_y;
        let mut body_tilt = micro_offsets.body_tilt_deg;
        match mood {
            PetMood::WaterReminder => {
                // Cheerful bouncy sip/gulp (three little hops).
                body_y -= 4.0 * (reaction_t * std::f32::consts::TAU * 3.0).sin().abs();
                body_tilt += 4.0 * (reaction_t * std::f32::consts::TAU * 2.0).sin();
            }
            PetMood::BreakReminder => {
                // Relaxed stretch-up and gentle sway.
                body_y -= 3.5 * (reaction_t * std::f32::consts::PI).sin();
                body_tilt += 5.0 * (reaction_t * std::f32::consts::TAU).sin();
            }
            PetMood::ReminderPing => {
                // Attentive perk-up bounce.
                body_y -= 3.0 * (reaction_t * std::f32::consts::PI * 2.0).sin().abs();
            }
            _ => {}
        }

        // 6. Clamped cursor glance offset (±3.5 px X, ±2.0 px Y).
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

        // 7. Mood-derived baseline antenna tilt.
        let base_antenna_tilt = match mood {
            PetMood::Drowsy => 0.24,
            PetMood::Sleep => 0.42,
            PetMood::TaskComplete => -0.10,
            _ => (glance_x / 3.5) * 0.14,
        };

        let roam_trail = if ctx.roam_active {
            ctx.roam_trail.clamp(0.0, 1.0)
        } else {
            0.0
        };

        MascotPose {
            mood,
            eye_offset_x: (glance_x + micro_offsets.eye_x).clamp(-3.5, 3.5),
            eye_offset_y: glance_y.clamp(-2.0, 2.0),
            blink_scale,
            body_offset_y: body_y,
            body_tilt_deg: body_tilt
                + if ctx.roam_active {
                    ctx.roam_tilt_deg
                } else {
                    0.0
                },
            antenna_tilt_rad: base_antenna_tilt,
            spark_scale: micro_offsets.spark_scale,
            yawning: micro_offsets.yawning,
            show_reminder_ring: mood == PetMood::ReminderPing,
            anim_t: reaction_t,
            visor_glint: micro_offsets.visor_glint,
            wink: micro_offsets.wink,
            blush: micro_offsets.blush,
            antenna_alt: micro_offsets.antenna_alt,
            roam_trail,
            roam_dir: if ctx.roam_active { ctx.roam_dir } else { 0.0 },
        }
    }

    fn resolve_mood(&self, local_now: DateTime<Local>, ctx: &PetContext) -> PetMood {
        if self.clicked_until.is_some() {
            return PetMood::PetClicked;
        }
        if let Some(reaction) = self.active_reaction {
            return reaction.kind.mood();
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

    fn step_micro_anim(&mut self, now: Instant, local_now: DateTime<Local>) -> MicroOffsets {
        let late = is_late_night(local_now);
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
                MicroAnim::CuriousGlance => MicroOffsets {
                    eye_x: (t * std::f32::consts::TAU).sin() * 2.8,
                    body_tilt_deg: 5.0 * wave,
                    ..Default::default()
                },
                MicroAnim::Wink => MicroOffsets {
                    wink: true,
                    ..Default::default()
                },
                MicroAnim::MiniHop => MicroOffsets {
                    body_y: -6.5 * wave,
                    ..Default::default()
                },
                MicroAnim::VisorGlint => MicroOffsets {
                    visor_glint: t,
                    ..Default::default()
                },
                MicroAnim::AntennaTwinkle => MicroOffsets {
                    antenna_alt: (t * std::f32::consts::TAU * 2.0).sin(),
                    spark_scale: 1.0 + 0.22 * wave,
                    ..Default::default()
                },
                MicroAnim::SleepyYawn => MicroOffsets {
                    yawning: true,
                    body_y: 2.0 * wave,
                    ..Default::default()
                },
                MicroAnim::CheekBlush => MicroOffsets {
                    blush: wave,
                    ..Default::default()
                },
            };
        }

        if now >= self.next_micro_at {
            let kind = self.pick_micro(late);
            let dur_ms = kind.duration_ms(late);
            self.active_micro = Some((kind, now, now + Duration::from_millis(dur_ms)));
            self.last_micro = Some(kind);
        }

        MicroOffsets::default()
    }

    fn pick_micro(&mut self, late_night: bool) -> MicroAnim {
        let mut chosen = MicroAnim::ALL[(self.next_rand() as usize) % MicroAnim::ALL.len()];
        for _ in 0..4 {
            if Some(chosen) != self.last_micro {
                break;
            }
            chosen = MicroAnim::ALL[(self.next_rand() as usize) % MicroAnim::ALL.len()];
        }
        if Some(chosen) == self.last_micro {
            let idx = MicroAnim::ALL
                .iter()
                .position(|k| Some(*k) == self.last_micro)
                .unwrap_or(0);
            chosen = MicroAnim::ALL[(idx + 1) % MicroAnim::ALL.len()];
        }
        // Late-night hours favor brief sleepy yawns.
        if late_night
            && matches!(chosen, MicroAnim::SparkPulse | MicroAnim::CuriousGlance)
            && self.next_rand() % 2 == 0
            && self.last_micro != Some(MicroAnim::SleepyYawn)
        {
            chosen = MicroAnim::SleepyYawn;
        }
        chosen
    }

    fn schedule_next_blink(&mut self, now: Instant) {
        let jitter = self.next_rand() % 2001; // 0..=2000 ms
        self.next_blink_at = now + Duration::from_millis(3000 + jitter);
    }

    fn schedule_next_micro(&mut self, now: Instant) {
        let jitter = self.next_rand() % 31; // 0..=30 s -> every 25-55 s
        self.next_micro_at = now + Duration::from_secs(25 + jitter);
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
    visor_glint: f32,
    wink: bool,
    blush: f32,
    antenna_alt: f32,
}

impl Default for MicroOffsets {
    fn default() -> Self {
        Self {
            eye_x: 0.0,
            body_y: 0.0,
            body_tilt_deg: 0.0,
            spark_scale: 1.0,
            yawning: false,
            visor_glint: 0.0,
            wink: false,
            blush: 0.0,
            antenna_alt: 0.0,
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

    #[test]
    fn styled_reminder_moods_animate_and_auto_revert() {
        let t0 = Instant::now();
        let day = wall(14, 0);
        let ctx = PetContext::default();

        for (kind, expected, duration_ms) in [
            (ReminderKind::Water, PetMood::WaterReminder, 4200),
            (ReminderKind::Break, PetMood::BreakReminder, 4600),
            (ReminderKind::General, PetMood::ReminderPing, 3500),
        ] {
            let mut sm = PetStateMachine::new(t0);
            sm.trigger_reminder_mood(kind, t0);
            let start = sm.tick(t0, day, &ctx);
            assert_eq!(start.mood, expected);
            assert!(start.anim_t.abs() < f32::EPSILON);
            let mid = sm.tick(t0 + Duration::from_millis(duration_ms / 2), day, &ctx);
            assert_eq!(mid.mood, expected);
            assert!((mid.anim_t - 0.5).abs() < 0.05);
            let after = sm.tick(t0 + Duration::from_millis(duration_ms + 50), day, &ctx);
            assert_eq!(after.mood, PetMood::NeutralIdle);
        }
    }

    #[test]
    fn idle_micro_actions_are_varied_non_repeating_and_bounded() {
        let t0 = Instant::now();
        let day = wall(14, 0);
        let ctx = PetContext::default();
        let mut sm = PetStateMachine::new(t0);
        assert!(sm.next_micro_at <= t0 + Duration::from_secs(55));
        assert!(sm.next_micro_at >= t0 + Duration::from_secs(25));

        let mut seen: Vec<MicroAnim> = Vec::new();
        for _ in 0..48 {
            // Jump to the scheduled micro-action start.
            let start = sm.next_micro_at;
            sm.active_micro = None;
            let _ = sm.tick(start, day, &ctx);
            let kind = sm.active_micro_kind().expect("micro action starts");
            if let Some(prev) = seen.last() {
                assert_ne!(*prev, kind, "micro action must not repeat back-to-back");
            }
            seen.push(kind);
            // Let it finish and check interval bounds again.
            let end = sm.active_micro.map(|(_, _, e)| e).unwrap();
            let _ = sm.tick(end + Duration::from_millis(1), day, &ctx);
            let gap = sm
                .next_micro_at
                .duration_since(end + Duration::from_millis(1));
            assert!((25..=55).contains(&gap.as_secs()));
        }
        let mut unique = seen.clone();
        unique.sort_by_key(|k| *k as u8);
        unique.dedup();
        assert!(
            unique.len() >= 6,
            "expected varied micro-actions, got {unique:?}"
        );
    }

    #[test]
    fn idle_micro_actions_stay_quiet_when_popover_or_toast_is_active() {
        let t0 = Instant::now();
        let day = wall(14, 0);
        for ctx in [
            PetContext {
                popover_open: true,
                ..Default::default()
            },
            PetContext {
                toast_active: true,
                ..Default::default()
            },
            PetContext {
                roam_active: true,
                ..Default::default()
            },
        ] {
            let mut sm = PetStateMachine::new(t0);
            sm.next_micro_at = t0;
            let pose = sm.tick(t0, day, &ctx);
            assert!(sm.active_micro_kind().is_none());
            assert!((pose.body_tilt_deg).abs() < f32::EPSILON);
        }
    }
}
