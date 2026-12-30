//! Autonomous "Desktop Glide" roam: a periodic 30–60 minute joy lap along the
//! bottom of the current monitor. Pure state machine with bounded timing.

use std::time::{Duration, Instant};

use crate::window::WorkArea;

/// Randomized idle interval bounds between glides.
pub const ROAM_MIN_INTERVAL_SECS: u64 = 1800;
pub const ROAM_MAX_INTERVAL_SECS: u64 = 3600;
/// Total glide lap duration (lift-off, outbound, pause, return, soft bounce).
pub const ROAM_DURATION_MS: u64 = 7800;
/// Edge margin kept between the mascot window and the monitor work-area edges.
pub const ROAM_EDGE_MARGIN: i32 = 16;
/// Lift-off hop height in logical pixels.
pub const ROAM_LIFT_PX: f32 = 8.0;
/// Momentary pause at the far side with a curious look-around.
#[cfg(test)]
pub const ROAM_PAUSE_MS: u64 = 1200;
/// Swift return-home glide used when the popover opens mid-roam.
pub const ROAM_HOME_GLIDE_MS: u64 = 200;

const T_LIFT_END: f32 = 0.6;
const T_OUT_END: f32 = 3.2;
const T_PAUSE_END: f32 = 4.4;
const T_RETURN_END: f32 = 7.0;
const T_TOTAL: f32 = 7.8;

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
    /// Returns `true` only when an autonomous glide is safe and welcome.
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

/// Per-frame window position and visual cues.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoamFrame {
    pub x: i32,
    pub y: i32,
    pub tilt_deg: f32,
    pub trail: f32,
    /// `-1.0` moving left, `1.0` moving right, `0.0` stationary.
    pub dir: f32,
}

/// How to abort an active glide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoamCancel {
    /// Glide smoothly back home over ~200 ms (for popover open).
    GlideHome,
    /// Snap straight back to the resting anchor (for hide/sleep/fullscreen).
    SnapHome,
}

enum Phase {
    Lap,
    Cancelling { from: (i32, i32), started: Instant },
}

struct Trip {
    home: (i32, i32),
    area: WorkArea,
    win_size: (i32, i32),
    target_x: i32,
    started: Instant,
    phase: Phase,
}

/// Roam scheduler and lap animator.
pub struct RoamState {
    rng_state: u64,
    next_at: Option<Instant>,
    trip: Option<Trip>,
    last_frame: Option<RoamFrame>,
}

impl RoamState {
    /// Create a scheduler with the first lap due inside `min..=max` seconds.
    pub fn new(now: Instant) -> Self {
        let mut state = Self {
            rng_state: 0x9E37_79B9_7F4A_7C15,
            next_at: None,
            trip: None,
            last_frame: None,
        };
        state.schedule_next(now);
        state
    }

    /// Returns `true` while a lap or return glide is running.
    pub fn is_active(&self) -> bool {
        self.trip.is_some()
    }

    /// Timestamp of the next scheduled lap start.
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
        let span = ROAM_MAX_INTERVAL_SECS - ROAM_MIN_INTERVAL_SECS + 1;
        let secs = ROAM_MIN_INTERVAL_SECS + (self.next_rand() % span);
        self.next_at = Some(now + Duration::from_secs(secs));
    }

    /// Advance one tick. Starts a lap when due and guards allow, returns the
    /// frame to apply to the window. `home` is the current resting top-left.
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
            let due = self.next_at.map_or(true, |at| now >= at);
            if !due {
                return None;
            }
            self.start_lap(now, home, win_size, area, false);
        }

        let frame = self.evaluate(now);
        self.last_frame = frame;
        if frame.is_none() {
            self.trip = None;
            self.schedule_next(now);
        }
        frame
    }

    /// Start a lap immediately (Preview button). Returns `false` when the
    /// guards reject it (e.g. Calm mode or Focus running).
    pub fn trigger_now(
        &mut self,
        now: Instant,
        home: (i32, i32),
        win_size: (i32, i32),
        area: WorkArea,
        guards: &RoamGuards,
    ) -> bool {
        if self.trip.is_some() || !guards.can_start() {
            return false;
        }
        self.start_lap(now, home, win_size, area, true)
    }

    fn start_lap(
        &mut self,
        now: Instant,
        home: (i32, i32),
        win_size: (i32, i32),
        area: WorkArea,
        from_preview: bool,
    ) -> bool {
        let (target_x, base_y) = lap_plan(home, win_size, area, self.next_rand());
        if target_x == home.0 && (base_y - home.1).abs() <= 1 {
            if from_preview {
                self.next_at = None;
            }
            return false;
        }
        self.trip = Some(Trip {
            home,
            area,
            win_size,
            target_x,
            started: now,
            phase: Phase::Lap,
        });
        if from_preview {
            self.next_at = None;
        }
        true
    }

    /// Cancel an active glide. Returns the window position to apply right away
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
                let home = if trip.home == current {
                    home
                } else {
                    trip.home
                };
                self.trip = None;
                self.last_frame = None;
                self.schedule_next(now);
                Some(home)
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

    /// Compute the frame for the current trip without mutating scheduling.
    fn evaluate(&mut self, now: Instant) -> Option<RoamFrame> {
        let rand = self.next_rand();
        let trip = self.trip.as_ref()?;
        match &trip.phase {
            Phase::Cancelling { from, started } => {
                let elapsed = now.saturating_duration_since(*started);
                let u =
                    (elapsed.as_secs_f32() / (ROAM_HOME_GLIDE_MS as f32 / 1000.0)).clamp(0.0, 1.0);
                let ease = ease_out_cubic(u);
                if u >= 1.0 {
                    return None;
                }
                let x = lerp_i32(from.0, trip.home.0, ease);
                let y = lerp_i32(from.1, trip.home.1, ease);
                Some(RoamFrame {
                    x,
                    y,
                    tilt_deg: 0.0,
                    trail: 0.0,
                    dir: 0.0,
                })
            }
            Phase::Lap => {
                if now.saturating_duration_since(trip.started)
                    >= Duration::from_millis(ROAM_DURATION_MS)
                {
                    return None;
                }
                Some(lap_frame(trip, now, rand))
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
    } else if rand % 2 == 0 {
        max_x
    } else {
        min_x
    };
    (target_x, base_y)
}

/// Strictly evaluate the lap path; every sample is clamped inside `area`.
fn lap_frame(trip: &Trip, now: Instant, rand: u64) -> RoamFrame {
    let elapsed = now.saturating_duration_since(trip.started).as_secs_f32();
    let (win_w, win_h) = trip.win_size;
    let area = trip.area;
    let base_y = area.bottom.saturating_sub(win_h).max(area.top);
    let home = trip.home;
    let target_x = trip.target_x;
    let dir = if target_x >= home.0 { 1.0 } else { -1.0 };
    let bob_phase = (rand % 1000) as f32 / 1000.0 * std::f32::consts::TAU;

    let (mut x, mut y, tilt, trail, facing) = if elapsed < T_LIFT_END {
        let u = (elapsed / T_LIFT_END).clamp(0.0, 1.0);
        let lift = ROAM_LIFT_PX * (u * std::f32::consts::PI).sin();
        (home.0 as f32, home.1 as f32 - lift, 0.0, 0.0, 0.0)
    } else if elapsed < T_OUT_END {
        let u = (elapsed - T_LIFT_END) / (T_OUT_END - T_LIFT_END);
        let eased = ease_in_out(u.clamp(0.0, 1.0));
        let x = home.0 as f32 + (target_x - home.0) as f32 * eased;
        let speed = (std::f32::consts::PI * u.clamp(0.0, 1.0)).sin();
        let y = base_y as f32
            - ROAM_LIFT_PX
            - 3.0 * (u * std::f32::consts::TAU + bob_phase).sin().abs();
        let tilt = dir * 8.0 * speed;
        (x, y, tilt, speed, dir)
    } else if elapsed < T_PAUSE_END {
        let u = (elapsed - T_OUT_END) / (T_PAUSE_END - T_OUT_END);
        let look = (u * std::f32::consts::TAU).sin() * 2.5 * dir;
        (
            target_x as f32,
            base_y as f32 - ROAM_LIFT_PX,
            look,
            0.0,
            dir,
        )
    } else if elapsed < T_RETURN_END {
        let u = (elapsed - T_PAUSE_END) / (T_RETURN_END - T_PAUSE_END);
        let eased = ease_in_out(u.clamp(0.0, 1.0));
        let x = target_x as f32 + (home.0 - target_x) as f32 * eased;
        let x_base = target_x as f32 + (home.0 - target_x) as f32 * eased;
        let _ = x;
        let lane = base_y as f32
            - ROAM_LIFT_PX
            - 3.0 * (u * std::f32::consts::TAU + bob_phase).sin().abs();
        let y = lane + (home.1 as f32 - (base_y as f32)) * eased;
        let speed = (std::f32::consts::PI * u.clamp(0.0, 1.0)).sin();
        let back_dir = -dir;
        (x_base, y, back_dir * 8.0 * speed, speed, back_dir)
    } else {
        // Soft spring bounce settle at the exact resting anchor.
        let u = ((elapsed - T_RETURN_END) / (T_TOTAL - T_RETURN_END)).clamp(0.0, 1.0);
        let bounce = 4.0 * (u * std::f32::consts::PI).sin() * (1.0 - u);
        (home.0 as f32, home.1 as f32 - bounce, 0.0, 0.0, 0.0)
    };

    // Hard clamp inside the work area; exact home when the lap completes.
    if elapsed >= T_TOTAL - 0.001 {
        x = home.0 as f32;
        y = home.1 as f32;
    }
    let work_min_x = area.left;
    let work_max_x = area.right.saturating_sub(win_w).max(area.left);
    // The resting anchor may sit closer to an edge than the lane margin; keep
    // the exact home position at the start/end, and clamp everything inside rcWork.
    let x_i = (x.round() as i32).clamp(work_min_x, work_max_x);
    let min_y = area.top;
    let max_y = area.bottom.saturating_sub(win_h).max(min_y);
    let y_i = (y.round() as i32).clamp(min_y, max_y);

    RoamFrame {
        x: if elapsed >= T_TOTAL - 0.001 {
            home.0
        } else {
            x_i
        },
        y: if elapsed >= T_TOTAL - 0.001 {
            home.1
        } else {
            y_i
        },
        tilt_deg: tilt,
        trail: trail.clamp(0.0, 1.0),
        dir: facing,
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
    fn pause_constant_matches_the_lap_timeline() {
        let pause_ms = ((T_PAUSE_END - T_OUT_END) * 1000.0).round() as u64;
        assert_eq!(pause_ms, ROAM_PAUSE_MS);
    }

    #[test]
    fn randomized_interval_is_between_30_and_60_minutes() {
        let t0 = Instant::now();
        for _ in 0..32 {
            let roam = RoamState::new(t0);
            let at = roam.next_at().unwrap();
            let secs = at.duration_since(t0).as_secs();
            assert!(
                (ROAM_MIN_INTERVAL_SECS..=ROAM_MAX_INTERVAL_SECS).contains(&secs),
                "interval {secs}s out of bounds"
            );
        }
    }

    #[test]
    fn lap_starts_and_ends_at_exact_home_and_stays_inside_work_area() {
        let t0 = Instant::now();
        let a = area();
        // Home on the left half so the lap heads to the far right lane edge.
        let home = (300, 792);
        let win = (240, 240);
        let mut roam = RoamState::new(t0);
        assert!(roam.trigger_now(t0, home, win, a, &allowed()));

        let first = roam
            .tick(t0, home, win, a, &allowed())
            .expect("first frame");
        assert_eq!((first.x, first.y), home);

        let mut max_x = home.0;
        let mut min_x = home.0;
        for ms in (0..ROAM_DURATION_MS).step_by(100) {
            let now = t0 + Duration::from_millis(ms);
            let frame = roam.tick(now, home, win, a, &allowed()).expect("frame");
            assert!(
                frame.x >= a.left && frame.x <= a.right - win.0,
                "x {} outside work area at {ms}ms",
                frame.x
            );
            assert!(frame.y >= a.top && frame.y <= a.bottom - win.1);
            max_x = max_x.max(frame.x);
            min_x = min_x.min(frame.x);
        }
        // Reached the opposite (right) side of the monitor and returned.
        assert_eq!(min_x, home.0);
        assert!(max_x >= a.right - win.0 - ROAM_EDGE_MARGIN, "max_x={max_x}");

        // At the end the lap completes and returns to the exact home anchor.
        let end = roam.tick(
            t0 + Duration::from_millis(ROAM_DURATION_MS + 50),
            home,
            win,
            a,
            &allowed(),
        );
        assert!(end.is_none());
        assert!(!roam.is_active());
        assert!(roam.next_at().unwrap() > t0 + Duration::from_millis(ROAM_DURATION_MS));
    }

    #[test]
    fn guards_reject_calm_focus_fullscreen_popover_sleep_hidden_and_toast() {
        let base = allowed();
        assert!(base.can_start());
        let blocked = [
            RoamGuards {
                awake: false,
                ..base
            },
            RoamGuards {
                visible: false,
                ..base
            },
            RoamGuards {
                manual_hidden: true,
                ..base
            },
            RoamGuards {
                fullscreen_suppressed: true,
                ..base
            },
            RoamGuards {
                popover_open: true,
                ..base
            },
            RoamGuards {
                dragging: true,
                ..base
            },
            RoamGuards {
                toast_active: true,
                ..base
            },
            RoamGuards {
                roam_enabled: false,
                ..base
            },
            RoamGuards {
                calm_mode: true,
                ..base
            },
            RoamGuards {
                focus_active: true,
                ..base
            },
        ];
        for guards in blocked {
            assert!(!guards.can_start());
            let t0 = Instant::now();
            let mut roam = RoamState::new(t0);
            assert!(!roam.trigger_now(t0, (100, 100), (240, 240), area(), &guards));
        }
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

        // GlideHome returns over ~200 ms.
        assert!(roam.cancel(mid, RoamCancel::GlideHome, home).is_none());
        let during = roam
            .tick(mid + Duration::from_millis(100), home, win, a, &allowed())
            .unwrap();
        assert_ne!((during.x, during.y), home);
        // At ~200 ms the glide finishes; the next tick clears the trip and the
        // overlay snaps the window back to the exact home anchor.
        let arrived = roam.tick(
            mid + Duration::from_millis(ROAM_HOME_GLIDE_MS + 10),
            home,
            win,
            a,
            &allowed(),
        );
        assert!(arrived.is_none());
        assert!(!roam.is_active());

        // SnapHome jumps straight to the resting anchor.
        assert!(roam.trigger_now(t0, home, win, a, &allowed()));
        let moved = roam
            .tick(t0 + Duration::from_millis(2000), home, win, a, &allowed())
            .unwrap();
        assert_ne!((moved.x, moved.y), home);
        let snapped = roam.cancel(t0 + Duration::from_millis(2000), RoamCancel::SnapHome, home);
        assert_eq!(snapped, Some(home));
        assert!(!roam.is_active());
    }
}
