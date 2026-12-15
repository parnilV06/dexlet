//! OS-specific activity tracking abstraction.
//!
//! All Win32 API calls are isolated inside `win32.rs` (`#[cfg(windows)]`), with
//! a safe no-op fallback in `stub.rs` for non-Windows compilation.

use std::time::Duration;

#[cfg(not(windows))]
mod stub;
#[cfg(windows)]
mod win32;

/// Metadata for the currently focused foreground application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveWindowInfo {
    /// Executable filename (e.g., `"Code.exe"`).
    pub exe_name: String,
    /// Human-readable application name (e.g., `"Visual Studio Code"`).
    pub display_name: String,
}

/// Platform interface for foreground app inspection, hardware idle polling,
/// cursor tracking, and fullscreen detection.
pub trait PlatformTracker: Send + Sync {
    /// Returns the currently focused foreground application, if resolvable.
    fn active_window(&self) -> Option<ActiveWindowInfo>;

    /// Returns elapsed duration since the last hardware keyboard/mouse input.
    fn idle_duration(&self) -> Duration;

    /// Returns global desktop cursor coordinates, if available.
    fn cursor_position(&self) -> Option<(i32, i32)>;

    /// Returns `true` if a non-shell foreground window covers the entire active monitor.
    fn is_foreground_fullscreen(&self) -> bool;
}

/// Construct the default [`PlatformTracker`] for the current operating system.
pub fn default_platform_tracker() -> Box<dyn PlatformTracker> {
    #[cfg(windows)]
    {
        Box::new(win32::Win32PlatformTracker)
    }

    #[cfg(not(windows))]
    {
        Box::new(stub::StubPlatformTracker)
    }
}

/// Derive a clean human-readable display name from an executable filename.
pub fn human_display_name(exe_name: &str) -> String {
    match exe_name.to_ascii_lowercase().as_str() {
        "code.exe" => "Visual Studio Code".to_owned(),
        "devenv.exe" => "Visual Studio".to_owned(),
        "windowsterminal.exe" => "Windows Terminal".to_owned(),
        "alacritty.exe" => "Alacritty".to_owned(),
        "wezterm-gui.exe" => "WezTerm".to_owned(),
        "idea64.exe" => "IntelliJ IDEA".to_owned(),
        "rustrover64.exe" => "RustRover".to_owned(),
        "chrome.exe" => "Google Chrome".to_owned(),
        "msedge.exe" => "Microsoft Edge".to_owned(),
        "firefox.exe" => "Firefox".to_owned(),
        "explorer.exe" => "File Explorer".to_owned(),
        _ => {
            let stripped = exe_name
                .strip_suffix(".exe")
                .or_else(|| exe_name.strip_suffix(".EXE"))
                .unwrap_or(exe_name);
            stripped.replace(['-', '_'], " ")
        }
    }
}
