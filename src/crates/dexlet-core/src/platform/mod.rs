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

    /// Returns `true` only for a genuine fullscreen foreground window (exclusive
    /// D3D games or true borderless fullscreen media), never for maximized or
    /// framed desktop apps.
    fn is_foreground_fullscreen(&self) -> bool;
}

/// Notification/presentation state reported by `SHQueryUserNotificationState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NotificationState {
    /// `QUNS_RUNNING_D3D_FULL_SCREEN`: an exclusive D3D fullscreen app is running.
    D3dFullScreen,
    /// `QUNS_BUSY`: a full-screen app (F11 / video fullscreen) suppressed notifications.
    Busy,
    /// Any other state (normal desktop, presentation mode, quiet time, ...).
    #[default]
    Other,
}

/// Plain window facts needed to classify a foreground window as true fullscreen.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FullscreenWindowInfo {
    pub class_name: String,
    pub exe_name: Option<String>,
    pub is_own_process: bool,
    pub is_zoomed: bool,
    pub has_caption: bool,
    pub has_thick_frame: bool,
    pub covers_full_monitor: bool,
    pub notification_state: NotificationState,
}

/// Returns `true` for taskbar / desktop shell window classes.
pub fn is_shell_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Progman" | "WorkerW"
    )
}

/// Pure fullscreen classifier shared by Win32 probing and unit tests.
///
/// A window counts as true fullscreen only when it is not a shell window,
/// not owned by Dexlet, covers the whole monitor, is not maximized
/// (`IsZoomed`), and has neither a caption nor a sizing frame. Exclusive
/// D3D fullscreen apps are always accepted once they cover the monitor.
pub fn is_true_fullscreen(info: &FullscreenWindowInfo) -> bool {
    if is_shell_class(&info.class_name) || info.is_own_process {
        return false;
    }
    if let Some(exe) = info.exe_name.as_deref() {
        if exe.eq_ignore_ascii_case("dexlet-overlay.exe")
            || exe.eq_ignore_ascii_case("dexlet-ui.exe")
        {
            return false;
        }
    }
    if !info.covers_full_monitor {
        return false;
    }
    if info.notification_state == NotificationState::D3dFullScreen {
        return true;
    }
    if info.is_zoomed {
        return false;
    }
    if info.has_caption || info.has_thick_frame {
        return false;
    }
    // Borderless window covering the full monitor (F11 browser fullscreen or
    // video fullscreen), including when the OS reports `QUNS_BUSY`.
    true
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

/// Derive a clean human-readable display name from an executable filename or
/// UWP-style app id (e.g. `WhatsApp.Root` -> `WhatsApp`, `SnippingTool.exe` ->
/// `Snipping Tool`).
pub fn human_display_name(exe_name: &str) -> String {
    let raw = exe_name.trim();
    let mut lookup = raw;
    for suffix in [".exe", ".EXE", ".Exe"] {
        if let Some(stripped) = lookup.strip_suffix(suffix) {
            lookup = stripped;
            break;
        }
    }
    if let Some(stripped) = lookup.strip_suffix(".Root") {
        lookup = stripped;
    }
    let lower = lookup.to_ascii_lowercase();
    if let Some(known) = match lower.as_str() {
        "code" => Some("Visual Studio Code"),
        "code - insiders" => Some("VS Code Insiders"),
        "devenv" => Some("Visual Studio"),
        "windowsterminal" => Some("Windows Terminal"),
        "wt" => Some("Windows Terminal"),
        "alacritty" => Some("Alacritty"),
        "wezterm-gui" => Some("WezTerm"),
        "idea64" => Some("IntelliJ IDEA"),
        "rustrover64" => Some("RustRover"),
        "antigravity" | "antigravityide" => Some("Antigravity IDE"),
        "zed" => Some("Zed"),
        "sublime_text" => Some("Sublime Text"),
        "chrome" => Some("Google Chrome"),
        "msedge" => Some("Microsoft Edge"),
        "firefox" => Some("Firefox"),
        "brave" => Some("Brave"),
        "opera" | "opera_gx" => Some("Opera"),
        "explorer" => Some("File Explorer"),
        "applicationframehost" => Some("Windows App"),
        "systemsettings" => Some("Settings"),
        "snippingtool" => Some("Snipping Tool"),
        "notepad" => Some("Notepad"),
        "calc" => Some("Calculator"),
        "cmd" => Some("Command Prompt"),
        "powershell" => Some("PowerShell"),
        "pwsh" => Some("PowerShell"),
        "taskmgr" => Some("Task Manager"),
        "discord" => Some("Discord"),
        "spotify" => Some("Spotify"),
        "slack" => Some("Slack"),
        "telegram" => Some("Telegram"),
        "whatsapp" => Some("WhatsApp"),
        "snipping tool" => Some("Snipping Tool"),
        "steam" | "steamwebhelper" => Some("Steam"),
        "vlc" => Some("VLC media player"),
        "photoshop" => Some("Adobe Photoshop"),
        "figma" => Some("Figma"),
        _ => None,
    } {
        return known.to_owned();
    }

    // Strip installer-style suffixes and `.exe`.
    let mut base = raw;
    for suffix in [".exe", ".EXE", ".Exe"] {
        if let Some(stripped) = base.strip_suffix(suffix) {
            base = stripped;
            break;
        }
    }
    // UWP app ids end in `.Root` (`WhatsApp.Root` -> `WhatsApp`).
    if let Some(stripped) = base.strip_suffix(".Root") {
        base = stripped;
    }
    // Drop publisher-style dotted tails (`Microsoft.WindowsCalculator` keeps last segment
    // only when the rest is a known package prefix).
    if let Some((_, tail)) = base.rsplit_once('.') {
        if !tail.is_empty() && tail.chars().all(|c| c.is_ascii_alphanumeric()) && base.contains('.')
        {
            base = tail;
        }
    }

    let clean = base.trim_matches(['-', '_', ' ']);
    if clean.is_empty() {
        return raw.to_owned();
    }

    if clean.contains('-') || clean.contains('_') {
        return clean
            .split(['-', '_'])
            .filter(|part| !part.is_empty())
            .map(title_case_word)
            .collect::<Vec<_>>()
            .join(" ");
    }

    // Split PascalCase / acronym boundaries: `SnippingTool` -> `Snipping Tool`,
    // `VLCplayer` -> `VL Cplayer` cleaned as `VLC Player`.
    let mut out = String::with_capacity(clean.len() + 4);
    let chars: Vec<char> = clean.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        let prev = idx.checked_sub(1).and_then(|i| chars.get(i)).copied();
        let next = chars.get(idx + 1).copied();
        let boundary = if idx == 0 {
            false
        } else if ch.is_ascii_uppercase() {
            let prev_lower_or_digit =
                prev.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit());
            let acronym_end = prev.is_some_and(|p| p.is_ascii_uppercase())
                && next.is_some_and(|n| n.is_ascii_lowercase());
            prev_lower_or_digit || acronym_end
        } else {
            false
        };
        if boundary {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

fn title_case_word(word: &str) -> String {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    if word.chars().all(|c| c.is_ascii_uppercase()) {
        return word.to_owned();
    }
    let mut out = String::new();
    out.extend(first.to_uppercase());
    out.extend(chars);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate() -> FullscreenWindowInfo {
        FullscreenWindowInfo {
            class_name: "Chrome_WidgetWin_1".to_owned(),
            exe_name: Some("chrome.exe".to_owned()),
            is_own_process: false,
            is_zoomed: false,
            has_caption: false,
            has_thick_frame: false,
            covers_full_monitor: true,
            notification_state: NotificationState::Busy,
        }
    }

    #[test]
    fn maximized_framed_desktop_app_is_not_fullscreen() {
        let mut info = candidate();
        info.is_zoomed = true;
        info.has_caption = true;
        info.has_thick_frame = true;
        assert!(!is_true_fullscreen(&info));

        // Even a borderless window that only covers the maximized work area.
        let mut work_area_only = candidate();
        work_area_only.covers_full_monitor = false;
        work_area_only.notification_state = NotificationState::Other;
        assert!(!is_true_fullscreen(&work_area_only));

        // A framed window that happens to span the monitor is not fullscreen.
        let mut framed = candidate();
        framed.has_caption = true;
        framed.notification_state = NotificationState::Other;
        assert!(!is_true_fullscreen(&framed));
        let mut thick = candidate();
        thick.has_thick_frame = true;
        thick.notification_state = NotificationState::Other;
        assert!(!is_true_fullscreen(&thick));
        let mut zoomed = candidate();
        zoomed.is_zoomed = true;
        zoomed.notification_state = NotificationState::Other;
        assert!(!is_true_fullscreen(&zoomed));
    }

    #[test]
    fn d3d_and_borderless_full_monitor_windows_are_fullscreen() {
        let mut d3d = candidate();
        d3d.exe_name = Some("game.exe".to_owned());
        d3d.class_name = "UnrealWindow".to_owned();
        d3d.notification_state = NotificationState::D3dFullScreen;
        // D3D exclusive fullscreen can report odd styles; covering the monitor is enough.
        d3d.has_caption = true;
        d3d.is_zoomed = true;
        assert!(is_true_fullscreen(&d3d));

        let borderless = candidate();
        assert_eq!(borderless.notification_state, NotificationState::Busy);
        assert!(is_true_fullscreen(&borderless));

        let mut accepts_notifications = candidate();
        accepts_notifications.notification_state = NotificationState::Other;
        assert!(is_true_fullscreen(&accepts_notifications));
    }

    #[test]
    fn shell_and_dexlet_windows_are_never_fullscreen() {
        for class_name in [
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
            "Progman",
            "WorkerW",
        ] {
            let mut info = candidate();
            info.class_name = class_name.to_owned();
            assert!(
                !is_true_fullscreen(&info),
                "{class_name} must not hide Dexlet"
            );
        }

        let mut own_process = candidate();
        own_process.is_own_process = true;
        assert!(!is_true_fullscreen(&own_process));

        let mut own_exe = candidate();
        own_exe.exe_name = Some("Dexlet-Overlay.exe".to_owned());
        assert!(!is_true_fullscreen(&own_exe));

        let mut own_ui = candidate();
        own_ui.exe_name = Some("DEXLET-UI.EXE".to_owned());
        assert!(!is_true_fullscreen(&own_ui));

        let mut missing_exe = candidate();
        missing_exe.exe_name = None;
        assert!(is_true_fullscreen(&missing_exe));
    }

    #[test]
    fn human_display_name_cleans_uwp_and_pascal_case() {
        assert_eq!(human_display_name("WhatsApp.Root"), "WhatsApp");
        assert_eq!(human_display_name("SnippingTool.exe"), "Snipping Tool");
        assert_eq!(human_display_name("snippingtool.exe"), "Snipping Tool");
        assert_eq!(human_display_name("antigravityide.exe"), "Antigravity IDE");
        assert_eq!(human_display_name("Antigravity.exe"), "Antigravity IDE");
        assert_eq!(human_display_name("Code.exe"), "Visual Studio Code");
        assert_eq!(human_display_name("wezterm-gui.exe"), "WezTerm");
        assert_eq!(human_display_name("My Custom_App.exe"), "My Custom App");
        assert_eq!(human_display_name("Unknown.Root"), "Unknown");
        assert_eq!(human_display_name("SomeApp.exe"), "Some App");
    }
}
