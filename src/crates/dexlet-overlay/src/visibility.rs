//! Overlay visibility state machine shared by the global hotkey, the tray
//! menu, and fullscreen auto-hide.

/// Tracks whether the mascot is visible, manually tucked away, or suppressed
/// by a genuine fullscreen app while still allowed to be summoned over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VisibilityState {
    manual_hidden: bool,
    summoned_over_fullscreen: bool,
    fullscreen_detected: bool,
}

impl VisibilityState {
    /// Create a visible state with no fullscreen suppression.
    pub const fn new() -> Self {
        Self {
            manual_hidden: false,
            summoned_over_fullscreen: false,
            fullscreen_detected: false,
        }
    }

    /// Returns `true` when the mascot should be shown right now.
    pub const fn is_visible(&self) -> bool {
        !self.manual_hidden && (!self.fullscreen_detected || self.summoned_over_fullscreen)
    }

    /// True when the user tucked Dexlet away with the hotkey or tray.
    pub const fn manual_hidden(&self) -> bool {
        self.manual_hidden
    }

    /// True when a genuine fullscreen app is suppressing Dexlet.
    pub const fn fullscreen_detected(&self) -> bool {
        self.fullscreen_detected
    }

    /// True when Dexlet was summoned on purpose over a fullscreen app.
    pub const fn summoned_over_fullscreen(&self) -> bool {
        self.summoned_over_fullscreen
    }

    /// Feed the latest `hide_in_fullscreen && is_foreground_fullscreen()` value.
    /// Leaving fullscreen clears any summon override back to normal auto behaviour.
    pub fn update_fullscreen(&mut self, detected: bool) {
        self.fullscreen_detected = detected;
        if !detected {
            self.summoned_over_fullscreen = false;
        }
    }

    /// Toggle show/hide. Returns `true` when Dexlet is visible after the toggle.
    ///
    /// - Visible -> hidden (`manual_hidden = true`).
    /// - Hidden (tucked away or suppressed by fullscreen) -> visible
    ///   (`manual_hidden = false`; summoned over fullscreen when suppressed).
    pub fn toggle(&mut self) -> bool {
        if self.is_visible() {
            self.manual_hidden = true;
            self.summoned_over_fullscreen = false;
            false
        } else {
            self.manual_hidden = false;
            self.summoned_over_fullscreen = self.fullscreen_detected;
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_toggles_to_hidden_and_back() {
        let mut state = VisibilityState::new();
        assert!(state.is_visible());

        assert!(!state.toggle());
        assert!(!state.is_visible());
        assert!(state.manual_hidden);

        assert!(state.toggle());
        assert!(state.is_visible());
        assert!(!state.manual_hidden);
        assert!(!state.summoned_over_fullscreen);
    }

    #[test]
    fn fullscreen_suppressed_can_be_summoned_hidden_and_reset_on_exit() {
        let mut state = VisibilityState::new();

        // A fullscreen game suppresses the mascot automatically.
        state.update_fullscreen(true);
        assert!(!state.is_visible());
        assert!(!state.manual_hidden);

        // First hotkey press summons it over the fullscreen app.
        assert!(state.toggle());
        assert!(state.is_visible());
        assert!(state.summoned_over_fullscreen);
        assert!(!state.manual_hidden);

        // Second press tucks it back away without exiting the app.
        assert!(!state.toggle());
        assert!(!state.is_visible());
        assert!(state.manual_hidden);
        assert!(!state.summoned_over_fullscreen);

        // Third press summons it over fullscreen again.
        assert!(state.toggle());
        assert!(state.is_visible());
        assert!(state.summoned_over_fullscreen);

        // Exiting fullscreen clears the override and returns to normal auto behaviour.
        state.update_fullscreen(false);
        assert!(!state.summoned_over_fullscreen);
        assert!(state.is_visible());

        // When manually hidden, exiting fullscreen keeps Dexlet tucked away.
        state.toggle();
        assert!(!state.is_visible());
        state.update_fullscreen(true);
        state.update_fullscreen(false);
        assert!(!state.is_visible());
        assert!(state.manual_hidden);
        assert!(!state.summoned_over_fullscreen);
    }

    #[test]
    fn toggling_while_fullscreen_detected_stays_summoned() {
        let mut state = VisibilityState::new();
        state.update_fullscreen(true);
        state.toggle();
        state.update_fullscreen(true);
        assert!(state.is_visible());
        assert!(state.summoned_over_fullscreen);

        // Turning "hide in fullscreen" off (detected = false) clears the override but stays visible.
        state.update_fullscreen(false);
        assert!(state.is_visible());
        assert!(!state.summoned_over_fullscreen);
    }
}
