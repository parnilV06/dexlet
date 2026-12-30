//! Pure, interruptible damped spring physics for the glass popover.
//!
//! The spring keeps an exact model of position and velocity. When a movement is
//! retargeted halfway, velocity is preserved so the motion turns smoothly
//! instead of restarting. `Calm` mode applies targets immediately.

/// Largest time step (seconds) integrated in one frame; longer frames are split.
pub const MAX_FRAME_DT: f32 = 0.25;
/// Integration step used inside [`Spring::step`].
const SUBSTEP: f32 = 1.0 / 120.0;

/// Preset tuned for the popover panel entrance/exit (stiffness, damping).
pub const PRESET_PANEL_STIFFNESS: f32 = 420.0;
pub const PRESET_PANEL_DAMPING: f32 = 34.0;

/// Tuned presets kept for tests and future movement primitives.
#[cfg(test)]
pub const PRESET_PILL: (f32, f32) = (520.0, 30.0);
#[cfg(test)]
pub const PRESET_BOUNCE: (f32, f32) = (340.0, 18.0);

/// Motion style chosen in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MotionStyle {
    /// Physics-based springs with gentle settling.
    #[default]
    Spring,
    /// Values jump to their target; no bounce or overshoot.
    Calm,
}

impl MotionStyle {
    /// Parse the persisted `motion_style` setting value.
    pub fn from_setting(raw: &str) -> Self {
        if raw.trim().eq_ignore_ascii_case("calm") {
            Self::Calm
        } else {
            Self::Spring
        }
    }

    /// Persisted `motion_style` setting value.
    pub const fn as_setting(self) -> &'static str {
        match self {
            Self::Spring => "spring",
            Self::Calm => "calm",
        }
    }
}

/// A 1-D damped spring with explicit position and velocity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    value: f32,
    velocity: f32,
    target: f32,
    stiffness: f32,
    damping: f32,
    epsilon: f32,
}

impl Spring {
    /// Create a spring resting at `initial`.
    pub fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            stiffness: stiffness.max(0.0),
            damping: damping.max(0.0),
            epsilon: 0.001,
        }
    }

    /// Create a spring from one of the tuned presets at `initial`.
    pub fn preset(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self::new(initial, stiffness, damping)
    }

    /// Current value.
    pub const fn value(&self) -> f32 {
        self.value
    }

    /// Current velocity (units per second).
    #[cfg(test)]
    pub const fn velocity(&self) -> f32 {
        self.velocity
    }

    /// Current target.
    pub const fn target(&self) -> f32 {
        self.target
    }

    /// Retarget the spring. Velocity is preserved so an interrupted movement
    /// turns around smoothly from where it is.
    pub fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    /// Jump the value to `value` with no velocity (used in Calm mode and when
    /// first showing a value).
    pub fn snap_to(&mut self, value: f32) {
        if value.is_finite() {
            self.value = value;
            self.target = value;
            self.velocity = 0.0;
        }
    }

    /// Returns `true` when the spring is at rest (small error and velocity).
    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() <= self.epsilon && self.velocity.abs() <= 0.01
    }

    /// Advance the spring by `dt` seconds and return the new value.
    ///
    /// In [`MotionStyle::Calm`] the target is applied immediately.
    pub fn step(&mut self, dt: f32, style: MotionStyle) -> f32 {
        if style == MotionStyle::Calm {
            self.snap_to(self.target);
            return self.value;
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return self.value;
        }

        let mut remaining = if dt.is_finite() && dt > 0.0 {
            dt.min(MAX_FRAME_DT)
        } else {
            SUBSTEP
        };

        while remaining > f32::EPSILON {
            let h = remaining.min(SUBSTEP);
            let accel = -self.stiffness * (self.value - self.target) - self.damping * self.velocity;
            self.velocity += accel * h;
            self.value += self.velocity * h;
            remaining -= h;
        }

        if (self.value - self.target).abs() <= self.epsilon && self.velocity.abs() <= 0.01 {
            self.value = self.target;
            self.velocity = 0.0;
        }
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_and_settles() {
        let mut s = Spring::preset(0.0, PRESET_PANEL_STIFFNESS, PRESET_PANEL_DAMPING);
        s.set_target(1.0);
        let mut frames = 0;
        while !s.is_settled() && frames < 600 {
            s.step(1.0 / 60.0, MotionStyle::Spring);
            frames += 1;
        }
        assert!(s.is_settled(), "spring did not settle within 10 seconds");
        assert!((s.value() - 1.0).abs() < 0.01);
        assert!(
            frames < 120,
            "critically damped spring took {frames} frames"
        );
    }

    #[test]
    fn retarget_preserves_velocity_when_interrupted() {
        let mut s = Spring::preset(0.0, PRESET_PILL.0, PRESET_PILL.1);
        s.set_target(1.0);
        // Run for a few frames so the spring has picked up velocity.
        for _ in 0..5 {
            s.step(1.0 / 60.0, MotionStyle::Spring);
        }
        let velocity_before = s.velocity();
        let value_before = s.value();
        assert!(velocity_before > 0.0);
        // Interrupt and reverse: position and velocity must be preserved.
        s.set_target(0.0);
        assert!((s.value() - value_before).abs() < f32::EPSILON);
        assert!((s.velocity() - velocity_before).abs() < f32::EPSILON);
        // The spring first keeps moving forward before it turns around.
        s.step(1.0 / 120.0, MotionStyle::Spring);
        assert!(s.value() >= value_before || s.velocity() < velocity_before);
    }

    #[test]
    fn calm_mode_settles_instantly() {
        let mut s = Spring::preset(0.0, PRESET_PANEL_STIFFNESS, PRESET_PANEL_DAMPING);
        s.set_target(0.75);
        let v = s.step(1.0 / 60.0, MotionStyle::Calm);
        assert_eq!(v, 0.75);
        assert!(s.is_settled());
        assert_eq!(s.velocity(), 0.0);
    }

    #[test]
    fn snap_and_invalid_values_are_safe() {
        let mut s = Spring::preset(2.0, PRESET_BOUNCE.0, PRESET_BOUNCE.1);
        s.set_target(f32::NAN);
        assert_eq!(s.target(), 2.0);
        s.snap_to(5.0);
        assert_eq!(s.value(), 5.0);
        assert!(s.is_settled());
        // Zero or negative dt is clamped instead of producing NaN.
        s.set_target(1.0);
        let v = s.step(-1.0, MotionStyle::Spring);
        assert!(v.is_finite());
    }

    #[test]
    fn motion_style_round_trips_setting_strings() {
        assert_eq!(MotionStyle::from_setting("calm"), MotionStyle::Calm);
        assert_eq!(MotionStyle::from_setting(" CALM "), MotionStyle::Calm);
        assert_eq!(MotionStyle::from_setting("spring"), MotionStyle::Spring);
        assert_eq!(MotionStyle::from_setting("unknown"), MotionStyle::Spring);
        assert_eq!(MotionStyle::Calm.as_setting(), "calm");
        assert_eq!(MotionStyle::Spring.as_setting(), "spring");
    }
}
