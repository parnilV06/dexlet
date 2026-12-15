//! Cross-platform stub implementation of [`PlatformTracker`] for non-Windows targets.

use std::time::Duration;

use super::{ActiveWindowInfo, PlatformTracker};

/// Safe no-op [`PlatformTracker`] used on non-Windows platforms.
#[derive(Debug, Default, Clone, Copy)]
pub struct StubPlatformTracker;

impl PlatformTracker for StubPlatformTracker {
    fn active_window(&self) -> Option<ActiveWindowInfo> {
        None
    }

    fn idle_duration(&self) -> Duration {
        Duration::ZERO
    }

    fn cursor_position(&self) -> Option<(i32, i32)> {
        None
    }

    fn is_foreground_fullscreen(&self) -> bool {
        false
    }
}
