//! Autonomous pet state machine, mood priority resolution, personality scaling,
//! blink, reminder reactions, and unmistakable idle micro-expressions.

use std::time::{Duration, Instant};

use chrono::{DateTime, Local, Timelike};
use dexlet_core::{PetPersonality, PetReaction, PomodoroPhase, ReminderKind};

use crate::render::mascot::{MascotPose, MicroGlyph};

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

/// Autonomous idle micro-expressions scaled by [`PetPersonality`].
///
/// Durations (`2.4–3.4 s`) and amplitudes are tuned so every expression reads
/// clearly in peripheral vision inside the `240 × 240` logical canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MicroAnim {
    /// Rhythmic side-to-side bob + rising eighth-note music icons.
    SparkPulse,
    /// Distinct ±11° head tilt, corner eyes, floating `?` mark.
    CuriousGlance,
    /// Unmistakable wink + rosy-mint blush + tiny floating heart pop.
    Wink,
    /// Squash anticipation + joyful double-hop + `^ ^` eyes + sparkles.
    MiniHop,
    /// Bright diagonal visor glint sweep + alternating antenna star flare.
    VisorGlint,
    /// Perk-up hop + crisp snap look left/right/center with wide eyes.
    AntennaTwinkle,
    /// Tall vertical stretch + cute `"O"` yawn + soft settle.
    SleepyYawn,
    /// Half-lidded drooping nod + quick catch-itself bounce + tiny `z`.
    CheekBlush,
}

impl MicroAnim {
    /// All 8 expressive idle actions.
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

    /// Subtle subset used in [`PetPersonality::Serious`] mode (no hops or music).
    pub const SERIOUS_POOL: [Self; 3] = [Self::VisorGlint, Self::CuriousGlance, Self::CheekBlush];

    /// Energetic-weighted pool for [`PetPersonality::Playful`] mode.
    pub const PLAYFUL_POOL: [Self; 12] = [
        Self::MiniHop,
        Self::MiniHop,
        Self::Wink,
        Self::Wink,
        Self::SparkPulse,
        Self::SparkPulse,
        Self::SleepyYawn,
        Self::AntennaTwinkle,
        Self::AntennaTwinkle,
        Self::CuriousGlance,
        Self::VisorGlint,
        Self::CheekBlush,
    ];

    /// Readable hold duration in milliseconds.
    pub fn duration_ms(self, late_night: bool) -> u64 {
        match self {
            Self::SparkPulse => 3400,
            Self::CuriousGlance => 2800,
            Self::Wink => 2500,
            Self::MiniHop => 2400,
            Self::VisorGlint => 2400,
            Self::AntennaTwinkle => 2800,
            Self::SleepyYawn => {
                if late_night {
                    3400
                } else {
                    3000
                }
            }
            Self::CheekBlush => {
                if late_night {
                    3600
                } else {
                    3200
                }
            }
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
    /// Desktop Glide / Peek-a-Boo / Sky Loop roam is active.
    pub roam_active: bool,
    pub roam_tilt_deg: f32,
    pub roam_trail: f32,
    pub roam_dir: f32,
    pub roam_body_y: f32,
    pub roam_happy: bool,
    pub roam_clip_bottom_y: Option<f32>,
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
    personality: PetPersonality,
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
    #[cfg(test)]
    pub fn new(now: Instant) -> Self {
        Self::with_personality(now, PetPersonality::default())
    }

    /// Create a new [`PetStateMachine`] with an explicit [`PetPersonality`].
    pub fn with_personality(now: Instant, personality: PetPersonality) -> Self {
        let mut sm = Self {
            rng_state: 0xD3E1_E75A_C0DE_1001,
            personality,
            manual_sleep: false,
            active_reaction: None,
            clicked_until: None,
            next_blink_at: now + Duration::from_secs(4),
            blink_until: None,
            next_micro_at: now + Duration::from_secs(18),
            active_micro: None,
            last_micro: None,
            last_distraction_check_active: false,
        };
        sm.schedule_next_blink(now);
        sm.schedule_next_micro(now);
        sm
    }

    /// Update personality live and reschedule the next idle expression cleanly.
    pub fn set_personality(&mut self, personality: PetPersonality, now: Instant) {
        if self.personality != personality {
            self.personality = personality;
            self.active_micro = None;
            self.schedule_next_micro(now);
        }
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
                .min(now + Duration::from_millis(24));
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
            next = next.min(now + Duration::from_millis(24)).min(ends);
        } else {
            next = next.min(self.next_micro_at);
        }

        next.max(now + Duration::from_millis(16))
    }

    /// Evaluate priority-ordered mood, blink, cursor glance, reactions and
    /// personality-scaled idle micro-expressions.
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

        // 4. Ambient idle micro-expressions run during normal desktop work
        // whenever Dexlet is awake, not in Focus headphones, popover closed,
        // no toast showing, and not roaming. Mouse/typing does NOT block them.
        let can_micro = matches!(
            mood,
            PetMood::NeutralIdle | PetMood::CodingMode | PetMood::LateNightOwl
        ) && !ctx.popover_open
            && !ctx.toast_active
            && !ctx.roam_active
            && !self.manual_sleep
            && !ctx.is_deep_sleep;
        let micro = if can_micro {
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
        let mut body_y = micro.body_y;
        let mut body_tilt = micro.body_tilt_deg;
        match mood {
            PetMood::WaterReminder => {
                body_y -= 5.0 * (reaction_t * std::f32::consts::TAU * 3.0).sin().abs();
                body_tilt += 5.0 * (reaction_t * std::f32::consts::TAU * 2.0).sin();
            }
            PetMood::BreakReminder => {
                body_y -= 4.0 * (reaction_t * std::f32::consts::PI).sin();
                body_tilt += 6.0 * (reaction_t * std::f32::consts::TAU).sin();
            }
            PetMood::ReminderPing => {
                body_y -= 3.5 * (reaction_t * std::f32::consts::PI * 2.0).sin().abs();
            }
            _ => {}
        }

        if ctx.roam_active {
            body_y += ctx.roam_body_y;
            body_tilt += ctx.roam_tilt_deg;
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
            eye_offset_x: (glance_x + micro.eye_x).clamp(-5.0, 5.0),
            eye_offset_y: (glance_y + micro.eye_y).clamp(-3.5, 3.5),
            blink_scale,
            body_offset_y: body_y,
            body_tilt_deg: body_tilt,
            scale_x: micro.scale_x,
            scale_y: micro.scale_y,
            antenna_tilt_rad: base_antenna_tilt,
            spark_scale: micro.spark_scale,
            yawning: micro.yawning,
            show_reminder_ring: mood == PetMood::ReminderPing,
            anim_t: reaction_t,
            micro_t: micro.micro_t,
            visor_glint: micro.visor_glint,
            wink: micro.wink,
            happy_eyes: micro.happy_eyes || (ctx.roam_active && ctx.roam_happy),
            wide_eyes: micro.wide_eyes,
            droopy_eyes: micro.droopy_eyes,
            blush: micro.blush,
            antenna_alt: micro.antenna_alt,
            roam_trail,
            roam_dir: if ctx.roam_active { ctx.roam_dir } else { 0.0 },
            micro_glyph: micro.glyph,
            clip_bottom_y: if ctx.roam_active {
                ctx.roam_clip_bottom_y
            } else {
                None
            },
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
        let amp = self.personality.amplitude_scale();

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
                // 1. Happy Vibe / Mini-Hum: rhythmic ±5° bob + happy eyes + rising eighth notes.
                MicroAnim::SparkPulse => MicroOffsets {
                    body_tilt_deg: ((t * std::f32::consts::TAU * 3.0).sin() * 5.2 * amp)
                        .clamp(-8.0, 8.0),
                    body_y: -2.6 * (t * std::f32::consts::TAU * 3.0).sin().abs() * amp,
                    happy_eyes: true,
                    spark_scale: 1.0 + 0.18 * wave,
                    micro_t: t,
                    glyph: MicroGlyph::MusicNotes,
                    ..Default::default()
                },
                // 2. Curious Tilt & Peek: ±11° tilt, corner eyes, floating `?`.
                MicroAnim::CuriousGlance => {
                    let env = (t * std::f32::consts::PI).sin();
                    let dir = if t < 0.5 { 1.0 } else { -0.35 };
                    MicroOffsets {
                        eye_x: (dir * 3.8 * env * amp).clamp(-4.8, 4.8),
                        eye_y: (-1.4 * env * amp).clamp(-2.5, 2.5),
                        body_tilt_deg: (11.0 * env * amp).clamp(-14.0, 14.0),
                        wide_eyes: true,
                        micro_t: t,
                        glyph: MicroGlyph::Question,
                        ..Default::default()
                    }
                }
                // 3. Playful Wink & Blush: winking arc, rosy-mint blush, lean + heart pop.
                MicroAnim::Wink => MicroOffsets {
                    wink: true,
                    blush: wave,
                    body_tilt_deg: (4.5 * wave * amp).clamp(-7.5, 7.5),
                    body_y: -2.0 * wave * amp,
                    micro_t: t,
                    glyph: MicroGlyph::Heart,
                    ..Default::default()
                },
                // 4. Joyful Double-Hop: squash -> 2 bouncy hops -> `^ ^` + sparkles.
                MicroAnim::MiniHop => {
                    if t < 0.16 {
                        let s = (t / 0.16 * std::f32::consts::PI).sin();
                        MicroOffsets {
                            scale_x: 1.0 + 0.12 * s * amp.min(1.1),
                            scale_y: 1.0 - 0.12 * s * amp.min(1.1),
                            happy_eyes: true,
                            micro_t: t,
                            glyph: MicroGlyph::Sparkles,
                            ..Default::default()
                        }
                    } else {
                        let ht = (t - 0.16) / 0.84;
                        let hop = (ht * std::f32::consts::PI * 2.0).sin().abs();
                        MicroOffsets {
                            body_y: (-12.0 * hop * amp).clamp(-16.0, 0.0),
                            happy_eyes: true,
                            spark_scale: 1.0 + 0.25 * wave,
                            micro_t: t,
                            glyph: MicroGlyph::Sparkles,
                            ..Default::default()
                        }
                    }
                }
                // 5. Spark Charge & Visor Sweep: bright glint + alternating antenna flare.
                MicroAnim::VisorGlint => MicroOffsets {
                    visor_glint: t,
                    antenna_alt: (t * std::f32::consts::TAU * 2.5).sin(),
                    spark_scale: 1.0 + 0.36 * wave * amp.min(1.15),
                    micro_t: t,
                    ..Default::default()
                },
                // 6. Alert Look-Around: perk hop, snap left -> right -> center, wide eyes.
                MicroAnim::AntennaTwinkle => {
                    let eye_x = if t < 0.32 {
                        -4.0
                    } else if t < 0.66 {
                        4.0
                    } else {
                        0.0
                    };
                    let perk = if t < 0.22 {
                        (t / 0.22 * std::f32::consts::PI).sin()
                    } else {
                        0.0
                    };
                    MicroOffsets {
                        body_y: (-6.0 * perk * amp).clamp(-9.0, 0.0),
                        eye_x: (eye_x * amp).clamp(-4.8, 4.8),
                        wide_eyes: t < 0.82,
                        body_tilt_deg: (eye_x * 0.9 * amp).clamp(-6.0, 6.0),
                        spark_scale: 1.0 + 0.2 * perk,
                        micro_t: t,
                        ..Default::default()
                    }
                }
                // 7. Big Stretch & Yawn: tall stretch (1.16x / 0.88x) + `"O"` mouth.
                MicroAnim::SleepyYawn => MicroOffsets {
                    yawning: t > 0.14 && t < 0.82,
                    scale_x: (1.0 - 0.12 * wave * amp.min(1.1)).clamp(0.84, 1.0),
                    scale_y: (1.0 + 0.16 * wave * amp.min(1.1)).clamp(1.0, 1.2),
                    body_y: -2.0 * wave,
                    droopy_eyes: t > 0.18 && t < 0.78,
                    micro_t: t,
                    ..Default::default()
                },
                // 8. Sleepy Nod: drooping half-lids, dip + catch-itself bounce + tiny `z`.
                MicroAnim::CheekBlush => {
                    let dip = if t < 0.58 {
                        (t / 0.58 * std::f32::consts::PI * 0.5).sin()
                    } else if t < 0.76 {
                        let r = (t - 0.58) / 0.18;
                        1.0 - r * 1.15
                    } else {
                        0.0
                    };
                    MicroOffsets {
                        droopy_eyes: t < 0.70,
                        body_y: (4.5 * dip * amp).clamp(-4.0, 6.5),
                        body_tilt_deg: (6.0 * dip * amp).clamp(-4.0, 9.0),
                        micro_t: t,
                        glyph: MicroGlyph::SleepZ,
                        ..Default::default()
                    }
                }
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
        let pool: &[MicroAnim] = match self.personality {
            PetPersonality::Serious => &MicroAnim::SERIOUS_POOL,
            PetPersonality::Balanced => &MicroAnim::ALL,
            PetPersonality::Playful => &MicroAnim::PLAYFUL_POOL,
        };
        let mut chosen = pool[(self.next_rand() as usize) % pool.len()];
        for _ in 0..4 {
            if Some(chosen) != self.last_micro {
                break;
            }
            chosen = pool[(self.next_rand() as usize) % pool.len()];
        }
        if Some(chosen) == self.last_micro {
            let idx = pool
                .iter()
                .position(|k| Some(*k) == self.last_micro)
                .unwrap_or(0);
            chosen = pool[(idx + 1) % pool.len()];
        }
        if late_night
            && self.personality != PetPersonality::Serious
            && matches!(chosen, MicroAnim::SparkPulse | MicroAnim::CuriousGlance)
            && self.next_rand().is_multiple_of(2)
            && self.last_micro != Some(MicroAnim::CheekBlush)
        {
            chosen = MicroAnim::CheekBlush;
        }
        chosen
    }

    fn schedule_next_blink(&mut self, now: Instant) {
        let jitter = self.next_rand() % 2001; // 0..=2000 ms
        self.next_blink_at = now + Duration::from_millis(3000 + jitter);
    }

    fn schedule_next_micro(&mut self, now: Instant) {
        let (min_s, max_s) = self.personality.idle_interval_secs_range();
        let span = max_s.saturating_sub(min_s).saturating_add(1);
        let delay = min_s + (self.next_rand() % span);
        self.next_micro_at = now + Duration::from_secs(delay);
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
    eye_y: f32,
    body_y: f32,
    body_tilt_deg: f32,
    scale_x: f32,
    scale_y: f32,
    spark_scale: f32,
    yawning: bool,
    visor_glint: f32,
    wink: bool,
    happy_eyes: bool,
    wide_eyes: bool,
    droopy_eyes: bool,
    blush: f32,
    antenna_alt: f32,
    micro_t: f32,
    glyph: MicroGlyph,
}

impl Default for MicroOffsets {
    fn default() -> Self {
        Self {
            eye_x: 0.0,
            eye_y: 0.0,
            body_y: 0.0,
            body_tilt_deg: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            spark_scale: 1.0,
            yawning: false,
            visor_glint: 0.0,
            wink: false,
            happy_eyes: false,
            wide_eyes: false,
            droopy_eyes: false,
            blush: 0.0,
            antenna_alt: 0.0,
            micro_t: 0.0,
            glyph: MicroGlyph::None,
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

        sm.trigger_reaction(PetReaction::TaskComplete, t0);
        assert_eq!(sm.tick(t0, day, &coding_ctx).mood, PetMood::TaskComplete);
        assert_eq!(
            sm.tick(t0 + Duration::from_millis(1850), day, &coding_ctx)
                .mood,
            PetMood::CodingMode
        );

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
    fn personality_controls_cadence_and_repertoire() {
        let t0 = Instant::now();
        let day = wall(14, 0);
        let ctx = PetContext {
            is_coding_app: true, // active desktop work must NOT block expressions
            ..Default::default()
        };

        for p in PetPersonality::ALL {
            let (min_s, max_s) = p.idle_interval_secs_range();
            let mut sm = PetStateMachine::with_personality(t0, p);
            let first_gap = sm.next_micro_at.duration_since(t0).as_secs();
            assert!(
                (min_s..=max_s).contains(&first_gap),
                "p={p:?} gap={first_gap}"
            );

            let mut seen = Vec::new();
            for _ in 0..32 {
                let start = sm.next_micro_at;
                sm.active_micro = None;
                let _ = sm.tick(start, day, &ctx);
                let kind = sm.active_micro_kind().expect("micro action starts");
                if p == PetPersonality::Serious {
                    assert!(
                        MicroAnim::SERIOUS_POOL.contains(&kind),
                        "Serious mode emitted energetic {kind:?}"
                    );
                }
                seen.push(kind);
                let end = sm.active_micro.map(|(_, _, e)| e).unwrap();
                let _ = sm.tick(end + Duration::from_millis(1), day, &ctx);
            }
            if p != PetPersonality::Serious {
                let mut uniq = seen;
                uniq.sort_by_key(|k| *k as u8);
                uniq.dedup();
                assert!(
                    uniq.len() >= 6,
                    "expected varied repertoire for {p:?}: {uniq:?}"
                );
            }
        }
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
            let start = sm.next_micro_at;
            let _ = sm.tick(start, day, &ctx);
            assert!(sm.active_micro_kind().is_none());
        }
    }
}
