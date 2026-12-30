//! Overlay window creation, desktop work-area discovery, bounds clamping, and
//! edge-aware placement of the pet-attached popover.

use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::window::{Window, WindowAttributes, WindowLevel};

/// Fixed logical canvas dimension (width and height in logical pixels).
pub const CANVAS_LOGICAL_SIZE: f64 = 240.0;

/// Horizontal margin from the right edge of the primary work area when spawning.
pub const TASKBAR_RIGHT_MARGIN_PX: i32 = 24;

/// Logical window footprint of the attached popover (includes a 12 px shadow
/// margin on every side; the visible glass panel is 368 × 528).
pub const POPOVER_WINDOW_W: i32 = 392;
pub const POPOVER_WINDOW_H: i32 = 552;

/// Gap between the mascot silhouette and the popover edge (logical px).
pub const POPOVER_PET_GAP: i32 = 10;

/// Breathing room kept between the popover and the monitor work-area edges.
pub const POPOVER_WORK_MARGIN: i32 = 8;

/// Usable desktop work area rectangle (excluding the taskbar / OS docks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkArea {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl WorkArea {
    /// Width in physical pixels.
    pub const fn width(&self) -> i32 {
        self.right.saturating_sub(self.left)
    }

    /// Height in physical pixels.
    pub const fn height(&self) -> i32 {
        self.bottom.saturating_sub(self.top)
    }

    /// Returns `true` if `(x, y)` lies inside the work area (bottom/right exclusive).
    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

/// Enumerate the work areas of every active monitor.
///
/// On Windows this uses `EnumDisplayMonitors` + `GetMonitorInfoW`. If
/// enumeration fails or yields nothing, the primary work area is returned.
pub fn enumerate_work_areas() -> Vec<WorkArea> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT, TRUE};
        use windows_sys::Win32::Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
        };

        unsafe extern "system" fn collect(
            monitor: HMONITOR,
            _hdc: HDC,
            _rect: *mut RECT,
            lparam: LPARAM,
        ) -> BOOL {
            if lparam == 0 {
                return TRUE;
            }
            let areas = &mut *(lparam as *mut Vec<WorkArea>);
            let mut info = MONITORINFO {
                cbSize: u32::try_from(std::mem::size_of::<MONITORINFO>()).unwrap_or(40),
                rcMonitor: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                rcWork: RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                },
                dwFlags: 0,
            };
            // SAFETY: `monitor` comes from the enumeration callback and `info` is valid.
            if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
                let r = info.rcWork;
                if r.right > r.left && r.bottom > r.top {
                    areas.push(WorkArea {
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                    });
                }
            }
            TRUE
        }

        let mut areas: Vec<WorkArea> = Vec::new();
        // SAFETY: the callback only writes into `areas`, which outlives the call.
        let ok = unsafe {
            EnumDisplayMonitors(
                std::ptr::null_mut(),
                std::ptr::null(),
                Some(collect),
                (&mut areas as *mut Vec<WorkArea>) as LPARAM,
            )
        };
        if ok != 0 && !areas.is_empty() {
            return areas;
        }
    }

    vec![primary_work_area()]
}

/// Pick the monitor work area that contains `(x, y)`, else the nearest one.
/// Falls back to the primary work area only when nothing is enumerated.
pub fn work_area_for_point(point: (i32, i32)) -> WorkArea {
    let areas = enumerate_work_areas();
    if let Some(found) = areas.iter().find(|a| a.contains(point.0, point.1)) {
        return *found;
    }
    let primary = primary_work_area();
    areas
        .iter()
        .copied()
        .min_by_key(|a| {
            let dx = if point.0 < a.left {
                a.left - point.0
            } else if point.0 >= a.right {
                point.0 - a.right + 1
            } else {
                0
            };
            let dy = if point.1 < a.top {
                a.top - point.1
            } else if point.1 >= a.bottom {
                point.1 - a.bottom + 1
            } else {
                0
            };
            (i64::from(dx) + i64::from(dy), a != &primary)
        })
        .unwrap_or(primary)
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

/// Edge-aware popover placement relative to the mascot's screen rectangle
/// `(left, top, right, bottom)` (physical px) inside `area` (physical px).
///
/// The panel prefers to open **above** the pet; it flips **below** when the
/// work area has no room above, and clamps inside the work area otherwise.
/// Horizontally it centres on the pet and stays within the work area margins.
pub fn popover_placement(
    pet: (i32, i32, i32, i32),
    pop_w: i32,
    pop_h: i32,
    area: WorkArea,
) -> (i32, i32) {
    let pet_center_x = pet.0.saturating_add(pet.2) / 2;
    let min_x = area.left.saturating_add(POPOVER_WORK_MARGIN);
    let max_x = area
        .right
        .saturating_sub(pop_w)
        .saturating_sub(POPOVER_WORK_MARGIN)
        .max(min_x);
    let x = pet_center_x
        .saturating_sub(pop_w / 2)
        .clamp(min_x, max_x.max(min_x));

    let min_y = area.top.saturating_add(POPOVER_WORK_MARGIN);
    let max_y = area
        .bottom
        .saturating_sub(pop_h)
        .saturating_sub(POPOVER_WORK_MARGIN)
        .max(min_y);

    let above = pet.1.saturating_sub(POPOVER_PET_GAP).saturating_sub(pop_h);
    let below = pet.3.saturating_add(POPOVER_PET_GAP);

    let y = if above >= min_y {
        above
    } else if below <= max_y {
        below
    } else {
        // Neither side fits fully: sit in whichever half has more room.
        let room_above = pet.1.saturating_sub(area.top);
        let room_below = area.bottom.saturating_sub(pet.3);
        if room_above >= room_below {
            min_y.max(above)
        } else {
            max_y.min(below)
        }
    };

    (x, y.clamp(min_y, max_y))
}

/// Convert a physical placement into logical offsets from the work-area origin
/// so `dexlet-ui` can position its window on the matching monitor.
pub fn logical_work_offset(placement: (i32, i32), area: WorkArea, scale_factor: f64) -> (i32, i32) {
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    let dx = (f64::from(placement.0 - area.left) / scale).round() as i32;
    let dy = (f64::from(placement.1 - area.top) / scale).round() as i32;
    (dx, dy)
}

/// Logical work-area size for the given physical area and scale.
pub fn logical_work_size(area: WorkArea, scale_factor: f64) -> (i32, i32) {
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    (
        (f64::from(area.width()) / scale).round() as i32,
        (f64::from(area.height()) / scale).round() as i32,
    )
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

/// Re-assert `HWND_TOPMOST` without moving, resizing, or stealing keyboard focus.
///
/// Called while Dexlet is visible so other always-on-top apps cannot push it
/// behind normal windows.
pub fn force_always_on_top(window: &Window) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        };
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as *mut std::ffi::c_void;
        // SAFETY: `hwnd` is a valid window handle owned by this process.
        unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = window;
    }
}

/// Pick where the reminder toast sits relative to the pet inside the work
/// area. Near the top of the monitor it flips below the mascot; near the
/// bottom it stays above; the card is always inside the fixed-width canvas so
/// horizontal edges never clip it.
pub fn toast_placement(
    window_origin: (i32, i32),
    scale_factor: f64,
    mascot_anchor_y: f32,
    work_area: WorkArea,
) -> crate::render::toast::ToastPlacement {
    use crate::render::toast::ToastPlacement;
    let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    };
    let mascot_center_y = f64::from(window_origin.1) + f64::from(mascot_anchor_y) * scale;
    let room_above = mascot_center_y - f64::from(work_area.top);
    // Near the top edge, flip the toast below the mascot.
    if room_above < 200.0 * scale {
        ToastPlacement::Below
    } else {
        ToastPlacement::Above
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

    fn area() -> WorkArea {
        WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        }
    }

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
        let primary = area();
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

    #[test]
    fn popover_opens_above_pet_near_bottom_taskbar() {
        let a = area();
        // Pet sits bottom-right above the taskbar.
        let pet = (1680, 828, 1736, 880);
        let (x, y) = popover_placement(pet, POPOVER_WINDOW_W, POPOVER_WINDOW_H, a);
        // 10 px gap above the pet, centred over it and inside the right margin.
        assert_eq!(y, 828 - POPOVER_PET_GAP - POPOVER_WINDOW_H);
        assert_eq!(x, (1680 + 1736) / 2 - POPOVER_WINDOW_W / 2);
        assert!(x >= a.left + POPOVER_WORK_MARGIN);
        assert!(x + POPOVER_WINDOW_W <= a.right - POPOVER_WORK_MARGIN);
    }

    #[test]
    fn popover_flips_below_pet_at_top_edge() {
        let a = area();
        let pet = (600, 4, 656, 56);
        let (x, y) = popover_placement(pet, POPOVER_WINDOW_W, POPOVER_WINDOW_H, a);
        assert_eq!(y, 56 + POPOVER_PET_GAP);
        assert_eq!(x, 628 - POPOVER_WINDOW_W / 2);
    }

    #[test]
    fn popover_stays_inward_at_left_and_right_edges() {
        let a = area();
        let left_pet = (0, 500, 56, 552);
        let (lx, _) = popover_placement(left_pet, POPOVER_WINDOW_W, POPOVER_WINDOW_H, a);
        assert_eq!(lx, POPOVER_WORK_MARGIN);

        let right_pet = (1864, 500, 1920, 552);
        let (rx, _) = popover_placement(right_pet, POPOVER_WINDOW_W, POPOVER_WINDOW_H, a);
        assert_eq!(rx, a.right - POPOVER_WINDOW_W - POPOVER_WORK_MARGIN);
    }

    #[test]
    fn popover_works_on_negative_secondary_monitor() {
        let secondary = WorkArea {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1040,
        };
        let pet = (-100, 900, -44, 952);
        let (x, y) = popover_placement(pet, POPOVER_WINDOW_W, POPOVER_WINDOW_H, secondary);
        assert_eq!(y, 900 - POPOVER_PET_GAP - POPOVER_WINDOW_H);
        assert!(x >= secondary.left + POPOVER_WORK_MARGIN);
        assert!(x + POPOVER_WINDOW_W <= secondary.right - POPOVER_WORK_MARGIN);
    }

    #[test]
    fn logical_offsets_and_size_handle_dpi_scaling() {
        let a = WorkArea {
            left: 100,
            top: 50,
            right: 2020,
            bottom: 1130,
        };
        let (dx, dy) = logical_work_offset((400, 300), a, 1.5);
        assert_eq!(dx, 200);
        assert_eq!(dy, 167);
        assert_eq!(logical_work_size(a, 1.5), (1280, 720));
    }
}
