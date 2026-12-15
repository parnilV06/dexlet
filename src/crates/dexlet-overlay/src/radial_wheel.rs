//! 6-segment radial action wheel state and polar hit-testing.

use std::f64::consts::{FRAC_PI_2, TAU};

use dexlet_core::DashboardTab;

/// Logical center X of the radial wheel inside the `240 x 240` canvas.
pub const WHEEL_CENTER_X: f32 = 120.0;

/// Logical center Y of the radial wheel (elevated above the mascot).
pub const WHEEL_CENTER_Y: f32 = 114.0;

/// Inner dead-zone radius in logical pixels.
pub const WHEEL_INNER_RADIUS: f32 = 34.0;

/// Outer ring radius in logical pixels.
pub const WHEEL_OUTER_RADIUS: f32 = 94.0;

/// Actions mapped to the 6 equal `60°` wedges clockwise from 12 o'clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WheelAction {
    Focus,
    Tasks,
    Notes,
    Reminders,
    Stats,
    Sleep,
}

impl WheelAction {
    /// Ordered clockwise starting at 12 o'clock (`0°–60°`).
    pub const ALL: [Self; 6] = [
        Self::Focus,
        Self::Tasks,
        Self::Notes,
        Self::Reminders,
        Self::Stats,
        Self::Sleep,
    ];

    /// Short uppercase label rendered inside the wedge.
    pub fn label(self) -> &'static str {
        match self {
            Self::Focus => "FOCUS",
            Self::Tasks => "TASKS",
            Self::Notes => "NOTES",
            Self::Reminders => "REMIND",
            Self::Stats => "STATS",
            Self::Sleep => "SLEEP",
        }
    }

    /// Corresponding `dexlet-ui` tab, or `None` for overlay-only actions (`Sleep`).
    pub fn dashboard_tab(self) -> Option<DashboardTab> {
        match self {
            Self::Focus => Some(DashboardTab::Pomodoro),
            Self::Tasks => Some(DashboardTab::Todos),
            Self::Notes => Some(DashboardTab::Notepad),
            Self::Reminders => Some(DashboardTab::Reminders),
            Self::Stats => Some(DashboardTab::ScreenTime),
            Self::Sleep => None,
        }
    }
}

/// CLI `--tab <slug>` value for a [`DashboardTab`].
pub fn tab_slug(tab: DashboardTab) -> &'static str {
    match tab {
        DashboardTab::ScreenTime => "screen_time",
        DashboardTab::Pomodoro => "pomodoro",
        DashboardTab::Todos => "todos",
        DashboardTab::Notepad => "notepad",
        DashboardTab::Reminders => "reminders",
        DashboardTab::Settings => "settings",
    }
}

/// Runtime state of the 6-segment radial action wheel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RadialWheelState {
    pub is_open: bool,
    pub hovered: Option<WheelAction>,
}

impl RadialWheelState {
    /// Toggle the wheel open/closed, clearing hover state when closing.
    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
        if !self.is_open {
            self.hovered = None;
        }
    }

    /// Close the wheel and clear hover state.
    pub fn close(&mut self) {
        self.is_open = false;
        self.hovered = None;
    }

    /// Update the hovered wedge. Returns `true` only if hover state changed.
    pub fn set_hovered(&mut self, action: Option<WheelAction>) -> bool {
        if self.hovered != action {
            self.hovered = action;
            true
        } else {
            false
        }
    }

    /// Map a logical pointer coordinate to a [`WheelAction`] wedge.
    ///
    /// Returns `None` inside the inner dead-zone or outside the outer radius.
    pub fn hit_test(logical_x: f64, logical_y: f64) -> Option<WheelAction> {
        let dx = logical_x - f64::from(WHEEL_CENTER_X);
        let dy = logical_y - f64::from(WHEEL_CENTER_Y);
        let r = dx.hypot(dy);
        if r < f64::from(WHEEL_INNER_RADIUS) || r > f64::from(WHEEL_OUTER_RADIUS) {
            return None;
        }

        // Clockwise angle from 12 o'clock in [0, 2π).
        let theta = (dy.atan2(dx) + FRAC_PI_2).rem_euclid(TAU);
        let idx = (theta / (TAU / 6.0)).floor() as usize;
        WheelAction::ALL.get(idx).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polar_hit_test_maps_all_six_wedges_and_rejects_deadzone() {
        let cx = f64::from(WHEEL_CENTER_X);
        let cy = f64::from(WHEEL_CENTER_Y);
        let mid_r = f64::from((WHEEL_INNER_RADIUS + WHEEL_OUTER_RADIUS) * 0.5);

        // Inside dead-zone and outside outer radius return None.
        assert_eq!(RadialWheelState::hit_test(cx, cy), None);
        assert_eq!(RadialWheelState::hit_test(cx, cy - 20.0), None);
        assert_eq!(RadialWheelState::hit_test(cx, cy - 110.0), None);

        // Midpoint of each 60° wedge clockwise from 12 o'clock (30°, 90°, 150°, 210°, 270°, 330°).
        let expected = WheelAction::ALL;
        for (i, action) in expected.into_iter().enumerate() {
            let deg = 30.0 + (i as f64) * 60.0;
            let rad = (deg - 90.0).to_radians();
            let px = cx + mid_r * rad.cos();
            let py = cy + mid_r * rad.sin();
            assert_eq!(
                RadialWheelState::hit_test(px, py),
                Some(action),
                "angle {deg}° should map to {action:?}"
            );
        }
    }
}
