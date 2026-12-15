//! First-run `"Name your Dexlet:"` floating onboarding card state.

use dexlet_core::db::{sanitize_pet_name, MAX_PET_NAME_LEN};

/// Interactive state for the first-run naming prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingState {
    pub active: bool,
    pub input: String,
    pub cursor_visible: bool,
}

impl OnboardingState {
    /// Create a new [`OnboardingState`].
    pub fn new(active: bool) -> Self {
        Self {
            active,
            input: String::new(),
            cursor_visible: true,
        }
    }

    /// Append a printable character if onboarding is active and length `< 24`.
    pub fn push_char(&mut self, ch: char) -> bool {
        if !self.active || ch.is_control() {
            return false;
        }
        if self.input.chars().count() >= MAX_PET_NAME_LEN {
            return false;
        }
        self.input.push(ch);
        true
    }

    /// Remove the last typed character.
    pub fn backspace(&mut self) -> bool {
        if !self.active {
            return false;
        }
        self.input.pop().is_some()
    }

    /// Finalize onboarding, returning the sanitized name (`"Dex"` if empty).
    pub fn commit(&mut self) -> String {
        self.active = false;
        sanitize_pet_name(&self.input)
    }

    /// Toggle the blinking input cursor visibility.
    pub fn toggle_cursor(&mut self) -> bool {
        if !self.active {
            return false;
        }
        self.cursor_visible = !self.cursor_visible;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onboarding_enforces_24_char_limit_backspace_and_default_name() {
        let mut state = OnboardingState::new(true);
        assert!(state.active);

        for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ123".chars() {
            state.push_char(ch);
        }
        assert_eq!(state.input.chars().count(), 24);
        assert!(!state.push_char('Z'));

        assert!(state.backspace());
        assert_eq!(state.input.chars().count(), 23);

        // Control characters are ignored.
        assert!(!state.push_char('\n'));
        assert!(!state.push_char('\x1b'));

        // Empty/whitespace input commits as "Dex".
        let mut empty = OnboardingState::new(true);
        empty.push_char(' ');
        empty.push_char(' ');
        assert_eq!(empty.commit(), "Dex");
        assert!(!empty.active);
    }
}
