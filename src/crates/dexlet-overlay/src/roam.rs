//! Autonomous signature roam tricks:
//! - **Desktop Glide** (`Glide`): joy lap along the taskbar (~7.8 s)
//! - **Peek-a-Boo Dip** (`PeekABoo`): ducks behind the taskbar line with
//!   peeking antennae, scans left/right, then pops back up (~6.0 s)
//! - **Sky Loop** (`SkyLoop`): graceful figure-8 loop above the resting anchor
//!   with trailing sparkles and happy apex flourish (~6.5 s)
//!
//! Pure state machine with configurable cadence, personality scaling, safe
//! `5 min` floor, non-repeating rotation, and strict `rcWork` bounds clamping.

use std::time::{Duration, Instant};

use dexlet_core::{normalize_roam_interval_mins, PetPersonality};

use crate::window::WorkArea;

/// Minimum safety floor between autonomous tricks (`5 min`).
pub const MIN_ROAM_INTERVAL_SECS: u64 = 5 * 60;
/// Desktop Glide lap duration.
pub const GLIDE_DURATION_MS: u64 = 7800;
/// Peek-a-Boo dip duration.
pub const PEEK_DURATION_MS: u64 = 6000;
/// Sky Loop figure-8 duration.
pub const LOOP_DURATION_MS: u64 = 6500;
/// Edge margin kept between the mascot window and monitor work-area edges.
pub const ROAM_EDGE_MARGIN: i32 = 16;
/// Lift-off hop height in logical pixels during Desktop Glide.
pub const ROAM_LIFT_PX: f32 = 8.0;
/// Swift return-home glide used when the popover opens mid-roam.
pub const ROAM_HOME_GLIDE_MS: u64 = 200;

/// Signature trick kinds rotated non-repeatingly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrickKind {
    Glide,
    PeekABoo,
    SkyLoop,
}

impl TrickKind {
    /// All signature tricks in rotation order.
    pub const ALL: [Self; 3] = [Self::Glide, Self::PeekABoo, Self::SkyLoop];

    /// Total duration of this trick in milliseconds.
    pub const fn duration_ms(self) -> u64 {
        match self {
            Self::Glide => GLIDE_DURATION_MS,
            Self::PeekABoo => PEEK_DURATION_MS,
            Self::SkyLoop => LOOP_DURATION_MS,
        }
    }
}

/// Runtime guards that must all allow a roam before it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RoamGuards {
    pub awake: bool,
    pub visible: bool,
    pub manual_hidden: bool,
    pub fullscreen_suppressed: bool,
    pub popover_open: bool,
    pub dragging: bool,
    pub toast_active: bool,
    pub roam_enabled: bool,
    pub calm_mode: bool,
    pub focus_active: bool,
}

impl RoamGuards {
    /// Returns `true` only when an autonomous trick is safe and welcome.
    pub fn can_start(&self) -> bool {
        self.awake
            && self.visible
            && !self.manual_hidden
            && !self.fullscreen_suppressed
            && !self.popover_open
            && !self.dragging
            && !self.toast_active
            && self.roam_enabled
            && !self.calm_mode
            && !self.focus_active
    }
}

/// Per-frame window position and visual pose cues.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoamFrame {
    pub x: i32,
    pub y: i32,
    pub tilt_deg: f32,
    pub trail: f32,
    /// `-1.0` moving left, `1.0` moving right, `0.0` stationary.
    pub dir: f32,
    /// Vertical local body offset inside the `240×240` canvas (used by `PeekABoo`).
    pub body_offset_y: f32,
    /// Optional bottom clip Y in logical coordinates (used by `PeekABoo`).
    pub clip_bottom_y: Option<f32>,
    /// Flash happy `^ ^` eyes (apex of `SkyLoop` / pop-up of `PeekABoo`).
    pub happy_eyes: bool,
}

/// How to abort an active trick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoamCancel {
    /// Glide smoothly back home over ~200 ms (for popover open).
    GlideHome,
    /// Snap straight back to the resting anchor (for hide/sleep/fullscreen).
    SnapHome,
}

enum Phase {
    Active,
    Cancelling { from: (i32, i32), started: Instant },
}

struct Trip {
    kind: TrickKind,
    home: (i32, i32),
    area: WorkArea,
    win_size: (i32, i32),
    target_x: i32,
    started: Instant,
    phase: Phase,
}

/// Roam scheduler and signature trick animator.
pub struct RoamState {
    rng_state: u64,
    interval_mins: u32,
    personality: PetPersonality,
    next_at: Option<Instant>,
    trip: Option<Trip>,
    last_frame: Option<RoamFrame>,
    last_trick: Option<TrickKind>,
}

impl RoamState {
    /// Create a scheduler with default `30 min` interval and `Balanced` personality.
    #[cfg(test)]
    pub fn new(now: Instant) -> Self {
        Self::with_config(now, 30, PetPersonality::default())
    }

    /// Create a scheduler configured with `interval_mins` and `personality`.
    pub fn with_config(now: Instant, interval_mins: u32, personality: PetPersonality) -> Self {
        let mut state = Self {
            rng_state: 0x9E37_79B9_7F4A_7C15,
            interval_mins: normalize_roam_interval_mins(interval_mins),
            personality,
            next_at: None,
            trip: None,
            last_frame: None,
            last_trick: None,
        };
        state.schedule_next(now);
        state
    }

    /// Update cadence or personality live and re-arm the next scheduled trick.
    pub fn set_schedule_config(
        &mut self,
        now: Instant,
        interval_mins: u32,
        personality: PetPersonality,
    ) {
        let normalized = normalize_roam_interval_mins(interval_mins);
        if self.interval_mins != normalized || self.personality != personality {
            self.interval_mins = normalized;
            self.personality = personality;
            if self.trip.is_none() {
                self.schedule_next(now);
            }
        }
    }

    /// Compute the deterministic min/max randomized window in seconds for the
    /// active cadence + personality (`0.8×..=1.2×` * multiplier, floored at `5 min`).
    pub fn interval_bounds_secs(&self) -> (u64, u64) {
        let base = f64::from(self.interval_mins) * 60.0;
        let mult = f64::from(self.personality.roam_interval_mult());
        let min_s = (base * 0.8 * mult).round() as u64;
        let max_s = (base * 1.2 * mult).round() as u64;
        let lo = min_s.max(MIN_ROAM_INTERVAL_SECS);
        let hi = max_s.max(lo);
        (lo, hi)
    }

    /// Returns `true` while a trick or return glide is running.
    pub fn is_active(&self) -> bool {
        self.trip.is_some()
    }

    /// Active trick kind, if one is running.
    #[cfg(test)]
    pub fn active_trick(&self) -> Option<TrickKind> {
        self.trip.as_ref().map(|t| t.kind)
    }

    /// Timestamp of the next scheduled trick start.
    pub fn next_at(&self) -> Option<Instant> {
        self.next_at
    }

    /// Soonest instant the overlay should wake for roam state.
    pub fn next_wakeup(&self, now: Instant) -> Option<Instant> {
        if self.trip.is_some() {
            Some(now + Duration::from_millis(16))
        } else {
            self.next_at
        }
    }

    fn schedule_next(&mut self, now: Instant) {
        let (lo, hi) = self.interval_bounds_secs();
        let span = hi.saturating_sub(lo).saturating_add(1);
        let secs = lo + (self.next_rand() % span);
        self.next_at = Some(now + Duration::from_secs(secs));
    }

    fn pick_next_trick(&mut self) -> TrickKind {
        if !self.personality.allows_playful_tricks() {
            return TrickKind::Glide;
        }
        let mut chosen = TrickKind::ALL[(self.next_rand() as usize) % TrickKind::ALL.len()];
        for _ in 0..4 {
            if Some(chosen) != self.last_trick {
                break;
            }
            chosen = TrickKind::ALL[(self.next_rand() as usize) % TrickKind::ALL.len()];
        }
        if Some(chosen) == self.last_trick {
            let idx = TrickKind::ALL
                .iter()
                .position(|k| Some(*k) == self.last_trick)
                .unwrap_or(0);
            chosen = TrickKind::ALL[(idx + 1) % TrickKind::ALL.len()];
        }
        chosen
    }

    /// Advance one tick. Starts a random allowed trick when due and guards allow.
    pub fn tick(
        &mut self,
        now: Instant,
        home: (i32, i32),
        win_size: (i32, i32),
        area: WorkArea,
        guards: &RoamGuards,
    ) -> Option<RoamFrame> {
        if self.trip.is_none() {
            if !guards.can_start() {
                return None;
            }
            let due = self.next_at.is_none_or(|at| now >= at);
            if !due {
                return None;
            }
            let kind = self.pick_next_trick();
            self.start_trick(kind, now, home, win_size, area, false);
        }

        let frame = self.evaluate(now);
        self.last_frame = frame;
        if frame.is_none() {
            self.trip = None;
            self.schedule_next(now);
        }
        frame
    }

    /// Trigger a specific trick immediately (Settings Preview buttons).
    pub fn trigger_kind_now(
        &mut self,
        kind: TrickKind,
        now: Instant,
        home: (i32, i32),
        win_size: (i32, i32),
        area: WorkArea,
        guards: &RoamGuards,
    ) -> bool {
        if self.trip.is_some() || !guards.can_start() {
            return false;
        }
        self.start_trick(kind, now, home, win_size, area, true)
    }

    /// Start a Glide immediately (helper used by existing callers & tests).
    #[cfg(test)]
    pub fn trigger_now(
        &mut self,
        now: Instant,
        home: (i32, i32),
        win_size: (i32, i32),
        area: WorkArea,
        guards: &RoamGuards,
    ) -> bool {
        self.trigger_kind_now(TrickKind::Glide, now, home, win_size, area, guards)
    }

    fn start_trick(
        &mut self,
        kind: TrickKind,
        now: Instant,
        home: (i32, i32),
        win_size: (i32, i32),
        area: WorkArea,
        from_preview: bool,
    ) -> bool {
        let target_x = match kind {
            TrickKind::Glide => {
                let (tx, by) = lap_plan(home, win_size, area, self.next_rand());
                if tx == home.0 && (by - home.1).abs() <= 1 {
                    if from_preview {
                        self.next_at = None;
                    }
                    return false;
                }
                tx
            }
            TrickKind::PeekABoo | TrickKind::SkyLoop => home.0,
        };
        self.last_trick = Some(kind);
        self.trip = Some(Trip {
            kind,
            home,
            area,
            win_size,
            target_x,
            started: now,
            phase: Phase::Active,
        });
        if from_preview {
            self.next_at = None;
        }
        true
    }

    /// Cancel an active trick. Returns the window position to apply right away
    /// for `SnapHome`, or `None` while a `GlideHome` runs for ~200 ms.
    pub fn cancel(
        &mut self,
        now: Instant,
        mode: RoamCancel,
        home: (i32, i32),
    ) -> Option<(i32, i32)> {
        let trip = self.trip.as_mut()?;
        let current = self.last_frame.map_or(trip.home, |f| (f.x, f.y));
        match mode {
            RoamCancel::SnapHome => {
                let target_home = if trip.home == current {
                    home
                } else {
                    trip.home
                };
                self.trip = None;
                self.last_frame = None;
                self.schedule_next(now);
                Some(target_home)
            }
            RoamCancel::GlideHome => {
                trip.phase = Phase::Cancelling {
                    from: current,
                    started: now,
                };
                None
            }
        }
    }

    fn evaluate(&mut self, now: Instant) -> Option<RoamFrame> {
        let rand = self.next_rand();
        let trip = self.trip.as_ref()?;
        match &trip.phase {
            Phase::Cancelling { from, started } => {
                let elapsed = now.saturating_duration_since(*started);
                let u =
                    (elapsed.as_secs_f32() / (ROAM_HOME_GLIDE_MS as f32 / 1000.0)).clamp(0.0, 1.0);
                if u >= 1.0 {
                    return None;
                }
                let ease = ease_out_cubic(u);
                Some(RoamFrame {
                    x: lerp_i32(from.0, trip.home.0, ease),
                    y: lerp_i32(from.1, trip.home.1, ease),
                    tilt_deg: 0.0,
                    trail: 0.0,
                    dir: 0.0,
                    body_offset_y: 0.0,
                    clip_bottom_y: None,
                    happy_eyes: false,
                })
            }
            Phase::Active => {
                if now.saturating_duration_since(trip.started)
                    >= Duration::from_millis(trip.kind.duration_ms())
                {
                    return None;
                }
                Some(match trip.kind {
                    TrickKind::Glide => glide_frame(trip, now, rand),
                    TrickKind::PeekABoo => peek_frame(trip, now),
                    TrickKind::SkyLoop => sky_loop_frame(trip, now),
                })
            }
        }
    }

    fn next_rand(&mut self) -> u64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.rng_state >> 32
    }
}

/// Choose the glide target on the opposite side of the work area and the safe
/// bottom lane `y` above the taskbar.
pub fn lap_plan(home: (i32, i32), win_size: (i32, i32), area: WorkArea, rand: u64) -> (i32, i32) {
    let (win_w, win_h) = win_size;
    let min_x = area.left.saturating_add(ROAM_EDGE_MARGIN);
    let max_x = area
        .right
        .saturating_sub(win_w)
        .saturating_sub(ROAM_EDGE_MARGIN)
        .max(min_x);
    let base_y = area.bottom.saturating_sub(win_h).max(area.top);
    let home_center = home.0.saturating_add(win_w / 2);
    let area_center = area.left.saturating_add(area.width() / 2);
    let target_x = if home_center < area_center {
        max_x
    } else if home_center > area_center {
        min_x
    } else if rand.is_multiple_of(2) {
        max_x
    } else {
        min_x
    };
    (target_x, base_y)
}

fn clamp_pos(x: f32, y: f32, area: WorkArea, win_size: (i32, i32)) -> (i32, i32) {
    let (win_w, win_h) = win_size;
    let min_x = area.left;
    let max_x = area.right.saturating_sub(win_w).max(min_x);
    let min_y = area.top;
    let max_y = area.bottom.saturating_sub(win_h).max(min_y);
    (
        (x.round() as i32).clamp(min_x, max_x),
        (y.round() as i32).clamp(min_y, max_y),
    )
}

/// Desktop Glide lap along the bottom of the active monitor (`7.8 s`).
fn glide_frame(trip: &Trip, now: Instant, rand: u64) -> RoamFrame {
    const T_LIFT_END: f32 = 0.6;
    const T_OUT_END: f32 = 3.2;
    const T_PAUSE_END: f32 = 4.4;
    const T_RETURN_END: f32 = 7.0;
    const T_TOTAL: f32 = 7.8;

    let elapsed = now.saturating_duration_since(trip.started).as_secs_f32();
    let (_, win_h) = trip.win_size;
    let base_y = trip.area.bottom.saturating_sub(win_h).max(trip.area.top);
    let home = trip.home;
    let target_x = trip.target_x;
    let dir = if target_x >= home.0 { 1.0 } else { -1.0 };
    let bob_phase = (rand % 1000) as f32 / 1000.0 * std::f32::consts::TAU;

    let (x, y, tilt, trail, facing) = if elapsed < T_LIFT_END {
        let u = (elapsed / T_LIFT_END).clamp(0.0, 1.0);
        let lift = ROAM_LIFT_PX * (u * std::f32::consts::PI).sin();
        (home.0 as f32, home.1 as f32 - lift, 0.0, 0.0, 0.0)
    } else if elapsed < T_OUT_END {
        let u = ((elapsed - T_LIFT_END) / (T_OUT_END - T_LIFT_END)).clamp(0.0, 1.0);
        let eased = ease_in_out(u);
        let x = home.0 as f32 + (target_x - home.0) as f32 * eased;
        let speed = (std::f32::consts::PI * u).sin();
        let y = base_y as f32
            - ROAM_LIFT_PX
            - 3.5 * (u * std::f32::consts::TAU + bob_phase).sin().abs();
        (x, y, dir * 9.5 * speed, speed, dir)
    } else if elapsed < T_PAUSE_END {
        let u = ((elapsed - T_OUT_END) / (T_PAUSE_END - T_OUT_END)).clamp(0.0, 1.0);
        let look = (u * std::f32::consts::TAU).sin() * 3.0 * dir;
        (
            target_x as f32,
            base_y as f32 - ROAM_LIFT_PX,
            look,
            0.0,
            dir,
        )
    } else if elapsed < T_RETURN_END {
        let u = ((elapsed - T_PAUSE_END) / (T_RETURN_END - T_PAUSE_END)).clamp(0.0, 1.0);
        let eased = ease_in_out(u);
        let x = target_x as f32 + (home.0 - target_x) as f32 * eased;
        let lane = base_y as f32
            - ROAM_LIFT_PX
            - 3.5 * (u * std::f32::consts::TAU + bob_phase).sin().abs();
        let y = lane + (home.1 as f32 - base_y as f32) * eased;
        let speed = (std::f32::consts::PI * u).sin();
        let back_dir = -dir;
        (x, y, back_dir * 9.5 * speed, speed, back_dir)
    } else {
        let u = ((elapsed - T_RETURN_END) / (T_TOTAL - T_RETURN_END)).clamp(0.0, 1.0);
        let bounce = 4.5 * (u * std::f32::consts::PI).sin() * (1.0 - u);
        (home.0 as f32, home.1 as f32 - bounce, 0.0, 0.0, 0.0)
    };

    let (cx, cy) = if elapsed >= T_TOTAL - 0.001 {
        home
    } else {
        clamp_pos(x, y, trip.area, trip.win_size)
    };
    RoamFrame {
        x: cx,
        y: cy,
        tilt_deg: tilt,
        trail: trail.clamp(0.0, 1.0),
        dir: facing,
        body_offset_y: 0.0,
        clip_bottom_y: None,
        happy_eyes: elapsed >= T_RETURN_END,
    }
}

/// Peek-a-Boo Dip (`6.0 s`): Dexlet ducks behind its bottom resting plane
/// (clipped cleanly at `214.0` logical Y so antennae wiggle above the taskbar!),
/// peeks halfway up scanning left/right, then springs joyfully back up.
fn peek_frame(trip: &Trip, now: Instant) -> RoamFrame {
    const CLIP_LINE_Y: f32 = 214.0;
    let e = now.saturating_duration_since(trip.started).as_secs_f32();
    let (body_offset_y, tilt, happy) = if e < 1.1 {
        // Duck smoothly down leaving twin glowing antennae visible.
        let u = ease_in_out((e / 1.1).clamp(0.0, 1.0));
        (46.0 * u, 0.0, false)
    } else if e < 2.3 {
        // Antennae wiggle playfully behind the taskbar line (~1.2 s).
        let u = (e - 1.1) / 1.2;
        (46.0, (u * std::f32::consts::TAU * 2.5).sin() * 8.0, false)
    } else if e < 3.8 {
        // Peek halfway up scanning left & right (~1.5 s).
        let u = (e - 2.3) / 1.5;
        let scan = (u * std::f32::consts::TAU).sin();
        (22.0 + 3.0 * scan.abs(), scan * 9.0, false)
    } else if e < 4.7 {
        // Pop joyfully up with a happy bounce!
        let u = ((e - 3.8) / 0.9).clamp(0.0, 1.0);
        let spring = (u * std::f32::consts::PI).sin() * 14.0;
        (22.0 * (1.0 - ease_out_cubic(u)) - spring, 0.0, true)
    } else {
        // Settle softly home with happy grin.
        let u = ((e - 4.7) / 1.3).clamp(0.0, 1.0);
        let bob = (u * std::f32::consts::PI * 2.0).sin() * 3.0 * (1.0 - u);
        (-bob, 0.0, u < 0.65)
    };

    RoamFrame {
        x: trip.home.0,
        y: trip.home.1,
        tilt_deg: tilt,
        trail: if happy { 0.7 } else { 0.0 },
        dir: 0.0,
        body_offset_y,
        clip_bottom_y: Some(CLIP_LINE_Y),
        happy_eyes: happy,
    }
}

/// Sky Loop (`6.5 s`): floats `~52 px` above home (strictly clamped inside
/// `rcWork`), traces a graceful glowing figure-8 loop, flashes `^ ^` at the
/// apex, and drifts smoothly back down home.
fn sky_loop_frame(trip: &Trip, now: Instant) -> RoamFrame {
    let e = now.saturating_duration_since(trip.started).as_secs_f32();
    let home = trip.home;
    let (x, y, tilt, trail, dir, happy) = if e < 1.1 {
        let u = ease_in_out((e / 1.1).clamp(0.0, 1.0));
        (
            home.0 as f32,
            home.1 as f32 - 54.0 * u,
            0.0,
            u * 0.6,
            0.0,
            false,
        )
    } else if e < 4.9 {
        // Figure-8 parametric Lissajous loop: x = A sin(t), y = -B sin(2t)/2.
        let u = ((e - 1.1) / 3.8).clamp(0.0, 1.0);
        let theta = u * std::f32::consts::TAU;
        let dx = 46.0 * theta.sin();
        let dy = -20.0 * (theta * 2.0).sin();
        let vx = theta.cos();
        let happy_apex = (0.18..=0.45).contains(&u) || (0.68..=0.88).contains(&u);
        (
            home.0 as f32 + dx,
            home.1 as f32 - 54.0 + dy,
            vx * 11.0,
            0.95,
            if vx >= 0.0 { 1.0 } else { -1.0 },
            happy_apex,
        )
    } else {
        let u = ((e - 4.9) / 1.6).clamp(0.0, 1.0);
        let ease = ease_in_out(u);
        let bounce = (u * std::f32::consts::PI).sin() * 4.0 * (1.0 - u);
        (
            home.0 as f32,
            home.1 as f32 - 54.0 * (1.0 - ease) - bounce,
            0.0,
            (1.0 - u) * 0.5,
            0.0,
            u < 0.45,
        )
    };

    let (cx, cy) = clamp_pos(x, y, trip.area, trip.win_size);
    RoamFrame {
        x: cx,
        y: cy,
        tilt_deg: tilt,
        trail,
        dir,
        body_offset_y: 0.0,
        clip_bottom_y: None,
        happy_eyes: happy,
    }
}

fn ease_in_out(u: f32) -> f32 {
    if u < 0.5 {
        2.0 * u * u
    } else {
        1.0 - (-2.0 * u + 2.0).powi(2) * 0.5
    }
}

fn ease_out_cubic(u: f32) -> f32 {
    1.0 - (1.0 - u).powi(3)
}

fn lerp_i32(a: i32, b: i32, t: f32) -> i32 {
    (a as f32 + (b - a) as f32 * t).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> WorkArea {
        WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        }
    }

    fn allowed() -> RoamGuards {
        RoamGuards {
            awake: true,
            visible: true,
            roam_enabled: true,
            ..Default::default()
        }
    }

    #[test]
    fn interval_bounds_scale_by_personality_and_respect_5min_floor() {
        let t0 = Instant::now();
        let balanced = RoamState::with_config(t0, 30, PetPersonality::Balanced);
        assert_eq!(balanced.interval_bounds_secs(), (1440, 2160));

        let serious = RoamState::with_config(t0, 30, PetPersonality::Serious);
        assert_eq!(serious.interval_bounds_secs(), (2880, 4320));

        // 10m * 0.8 * 0.55 = 264 s -> clamped up to 300 s (5 min floor)
        let playful = RoamState::with_config(t0, 10, PetPersonality::Playful);
        let (lo, hi) = playful.interval_bounds_secs();
        assert_eq!(lo, MIN_ROAM_INTERVAL_SECS);
        assert!(hi >= lo);
    }

    #[test]
    fn all_three_tricks_stay_inside_work_area_and_return_home() {
        let a = area();
        let home = (900, 792);
        let win = (240, 240);

        for kind in TrickKind::ALL {
            let t0 = Instant::now();
            let mut roam = RoamState::new(t0);
            assert!(roam.trigger_kind_now(kind, t0, home, win, a, &allowed()));
            assert_eq!(roam.active_trick(), Some(kind));

            for ms in (0..kind.duration_ms()).step_by(100) {
                let frame = roam
                    .tick(t0 + Duration::from_millis(ms), home, win, a, &allowed())
                    .expect("frame");
                assert!(frame.x >= a.left && frame.x <= a.right - win.0);
                assert!(frame.y >= a.top && frame.y <= a.bottom - win.1);
                if kind == TrickKind::PeekABoo {
                    assert!(frame.clip_bottom_y.is_some());
                }
            }

            let done = roam.tick(
                t0 + Duration::from_millis(kind.duration_ms() + 50),
                home,
                win,
                a,
                &allowed(),
            );
            assert!(done.is_none());
            assert!(!roam.is_active());
        }
    }

    #[test]
    fn rotation_never_repeats_and_serious_uses_only_glide() {
        let t0 = Instant::now();
        let mut serious = RoamState::with_config(t0, 30, PetPersonality::Serious);
        for _ in 0..10 {
            assert_eq!(serious.pick_next_trick(), TrickKind::Glide);
        }

        let mut balanced = RoamState::with_config(t0, 30, PetPersonality::Balanced);
        let mut prev = None;
        let mut seen = Vec::new();
        for _ in 0..20 {
            let next = balanced.pick_next_trick();
            balanced.last_trick = Some(next);
            if let Some(p) = prev {
                assert_ne!(p, next, "trick repeated back-to-back");
            }
            prev = Some(next);
            seen.push(next);
        }
        assert!(seen.contains(&TrickKind::Glide));
        assert!(seen.contains(&TrickKind::PeekABoo));
        assert!(seen.contains(&TrickKind::SkyLoop));
    }

    #[test]
    fn cancel_snaps_or_glides_home_without_touching_saved_anchor() {
        let t0 = Instant::now();
        let a = area();
        let home = (1600, 792);
        let win = (240, 240);
        let mut roam = RoamState::new(t0);
        assert!(roam.trigger_now(t0, home, win, a, &allowed()));
        let mid = t0 + Duration::from_millis(2500);
        let frame = roam.tick(mid, home, win, a, &allowed()).unwrap();
        assert_ne!((frame.x, frame.y), home);

        assert!(roam.cancel(mid, RoamCancel::GlideHome, home).is_none());
        let during = roam
            .tick(mid + Duration::from_millis(100), home, win, a, &allowed())
            .unwrap();
        assert_ne!((during.x, during.y), home);
        assert!(roam
            .tick(
                mid + Duration::from_millis(ROAM_HOME_GLIDE_MS + 10),
                home,
                win,
                a,
                &allowed(),
            )
            .is_none());
        assert!(!roam.is_active());

        assert!(roam.trigger_now(t0, home, win, a, &allowed()));
        assert_ne!(
            roam.tick(t0 + Duration::from_millis(2000), home, win, a, &allowed())
                .unwrap()
                .x,
            home.0
        );
        assert_eq!(
            roam.cancel(t0 + Duration::from_millis(2000), RoamCancel::SnapHome, home),
            Some(home)
        );
        assert!(!roam.is_active());
    }
}
