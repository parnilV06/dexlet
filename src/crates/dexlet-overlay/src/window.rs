//! Overlay window creation, desktop work-area discovery, and bounds clamping.

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::window::{Window, WindowAttributes, WindowLevel};

/// Fixed logical canvas dimension (width and height in logical pixels).
pub const CANVAS_LOGICAL_SIZE: f64 = 240.0;

/// Horizontal margin from the right edge of the primary work area when spawning.
pub const TASKBAR_RIGHT_MARGIN_PX: i32 = 24;

/// Usable desktop work area rectangle (excluding the taskbar / OS docks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Query the primary monitor's usable work area (excluding the taskbar).
pub fn primary_work_area() -> WorkArea {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `rect` is a valid stack out-parameter for `SPI_GETWORKAREA`.
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                (&mut rect as *mut RECT).cast::<c_void>(),
                0,
            )
        };
        if ok != 0 && rect.right > rect.left && rect.bottom > rect.top {
            return WorkArea {
                left: rect.left,
                top: rect.top,
                right: rect.right,
                bottom: rect.bottom,
            };
        }
    }

    WorkArea {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1032,
    }
}

/// Compute the default spawn position: bottom-right of `work_area`, flush above
/// the taskbar with a small right margin.
pub fn default_anchor_position(work_area: WorkArea, win_w: i32, win_h: i32) -> (i32, i32) {
    let x = work_area
        .right
        .saturating_sub(win_w)
        .saturating_sub(TASKBAR_RIGHT_MARGIN_PX);
    let y = work_area.bottom.saturating_sub(win_h);
    clamp_to_work_area(x, y, win_w, win_h, work_area)
}

/// Clamp window top-left `(x, y)` coordinates so the entire `win_w x win_h`
/// window stays inside `work_area`.
pub fn clamp_to_work_area(x: i32, y: i32, win_w: i32, win_h: i32, area: WorkArea) -> (i32, i32) {
    let max_x = area.right.saturating_sub(win_w).max(area.left);
    let max_y = area.bottom.saturating_sub(win_h).max(area.top);
    (x.clamp(area.left, max_x), y.clamp(area.top, max_y))
}

/// Resolve the initial window position from an optional persisted anchor.
///
/// Missing or negative anchors fall back to [`default_anchor_position`].
pub fn resolve_initial_position(
    saved: Option<(i32, i32)>,
    work_area: WorkArea,
    win_w: i32,
    win_h: i32,
) -> (i32, i32) {
    match saved {
        Some((x, y)) if x >= 0 && y >= 0 => clamp_to_work_area(x, y, win_w, win_h, work_area),
        _ => default_anchor_position(work_area, win_w, win_h),
    }
}

/// Build the frameless, transparent, always-on-top `winit` window attributes.
pub fn build_window_attributes(position: (i32, i32)) -> WindowAttributes {
    let attrs = Window::default_attributes()
        .with_title("Dexlet")
        .with_inner_size(LogicalSize::new(CANVAS_LOGICAL_SIZE, CANVAS_LOGICAL_SIZE))
        .with_position(PhysicalPosition::new(position.0, position.1))
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_window_level(WindowLevel::AlwaysOnTop);

    #[cfg(windows)]
    {
        use winit::platform::windows::WindowAttributesExtWindows;
        attrs.with_skip_taskbar(true)
    }

    #[cfg(not(windows))]
    {
        attrs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_anchor_sits_bottom_right_above_taskbar() {
        let area = WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let (x, y) = default_anchor_position(area, 240, 240);
        assert_eq!(x, 1920 - 240 - TASKBAR_RIGHT_MARGIN_PX);
        assert_eq!(y, 1032 - 240);
    }

    #[test]
    fn clamp_handles_single_and_multi_monitor_work_areas() {
        let primary = WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        // Disconnected right monitor anchor clamped back into primary bounds.
        assert_eq!(
            clamp_to_work_area(3200, 1500, 240, 240, primary),
            (1680, 792)
        );
        // Negative off-screen anchor clamped to top-left.
        assert_eq!(clamp_to_work_area(-50, -20, 240, 240, primary), (0, 0));

        // Secondary monitor positioned left of primary (negative coordinates).
        let left_monitor = WorkArea {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1040,
        };
        assert_eq!(
            clamp_to_work_area(-1000, 500, 240, 240, left_monitor),
            (-1000, 500)
        );
        assert_eq!(
            clamp_to_work_area(-2500, 2000, 240, 240, left_monitor),
            (-1920, 800)
        );
    }

    #[test]
    fn resolve_initial_position_falls_back_for_negative_saved_anchor() {
        let area = WorkArea {
            left: 0,
            top: 0,
            right: 1280,
            bottom: 720,
        };
        let fallback = default_anchor_position(area, 240, 240);
        assert_eq!(resolve_initial_position(None, area, 240, 240), fallback);
        assert_eq!(
            resolve_initial_position(Some((-1, -1)), area, 240, 240),
            fallback
        );
        assert_eq!(
            resolve_initial_position(Some((100, 200)), area, 240, 240),
            (100, 200)
        );
    }
}
