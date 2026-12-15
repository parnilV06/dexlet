//! Click, double-click, drag threshold, and screen-edge snap controller.

use std::time::{Duration, Instant};

use crate::window::{clamp_to_work_area, WorkArea};

/// Pointer movement beyond this threshold (in logical px) starts a drag.
pub const DRAG_THRESHOLD_LOGICAL_PX: f64 = 4.0;

/// Maximum interval between two discrete left-clicks to count as a double-click.
pub const DOUBLE_CLICK_MS: u64 = 350;

/// Distance from a work-area edge (in physical px) that triggers flush snapping.
pub const EDGE_SNAP_THRESHOLD_PX: i32 = 24;

/// Result emitted when the left mouse button is released.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseOutcome {
    None,
    Click,
    DoubleClick,
    DragFinished { anchor: (i32, i32) },
}

/// Snap `(x, y)` flush to nearby edges of `area` and clamp within bounds.
pub fn snap_to_work_area_edge(
    x: i32,
    y: i32,
    win_w: i32,
    win_h: i32,
    area: WorkArea,
    snap_threshold: i32,
) -> (i32, i32) {
    let (mut sx, mut sy) = clamp_to_work_area(x, y, win_w, win_h, area);
    let max_x = area.right.saturating_sub(win_w).max(area.left);
    let max_y = area.bottom.saturating_sub(win_h).max(area.top);

    if sx.saturating_sub(area.left) <= snap_threshold {
        sx = area.left;
    } else if max_x.saturating_sub(sx) <= snap_threshold {
        sx = max_x;
    }

    // Prefer flush bottom taskbar alignment when near the bottom edge.
    if max_y.saturating_sub(sy) <= snap_threshold {
        sy = max_y;
    } else if sy.saturating_sub(area.top) <= snap_threshold {
        sy = area.top;
    }

    (sx, sy)
}

/// Stateful controller separating discrete clicks/double-clicks from window drags.
#[derive(Debug, Default)]
pub struct DragController {
    pressed: bool,
    is_dragging: bool,
    press_window_pos: (i32, i32),
    press_screen_cursor: (i32, i32),
    last_click_at: Option<Instant>,
}

impl DragController {
    /// Create a new idle [`DragController`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if a pointer drag is currently active.
    pub fn is_dragging(&self) -> bool {
        self.is_dragging
    }

    /// Record left mouse button press without moving the window yet.
    pub fn on_press(&mut self, window_pos: (i32, i32), screen_cursor: (i32, i32)) {
        self.pressed = true;
        self.is_dragging = false;
        self.press_window_pos = window_pos;
        self.press_screen_cursor = screen_cursor;
    }

    /// Process a cursor move while pressed.
    ///
    /// Returns `Some((new_x, new_y))` when actively dragging.
    pub fn on_move(&mut self, screen_cursor: (i32, i32), scale_factor: f64) -> Option<(i32, i32)> {
        if !self.pressed {
            return None;
        }

        let dx = screen_cursor.0.saturating_sub(self.press_screen_cursor.0);
        let dy = screen_cursor.1.saturating_sub(self.press_screen_cursor.1);
        let scale = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };

        if !self.is_dragging {
            let dist_logical = ((dx as f64).hypot(dy as f64)) / scale;
            if dist_logical > DRAG_THRESHOLD_LOGICAL_PX {
                self.is_dragging = true;
            }
        }

        if self.is_dragging {
            Some((
                self.press_window_pos.0.saturating_add(dx),
                self.press_window_pos.1.saturating_add(dy),
            ))
        } else {
            None
        }
    }

    /// Finalize press/drag on left mouse button release.
    pub fn on_release(
        &mut self,
        now: Instant,
        current_window_pos: (i32, i32),
        win_w: i32,
        win_h: i32,
        area: WorkArea,
    ) -> ReleaseOutcome {
        if !self.pressed {
            return ReleaseOutcome::None;
        }

        self.pressed = false;
        if self.is_dragging {
            self.is_dragging = false;
            let anchor = snap_to_work_area_edge(
                current_window_pos.0,
                current_window_pos.1,
                win_w,
                win_h,
                area,
                EDGE_SNAP_THRESHOLD_PX,
            );
            return ReleaseOutcome::DragFinished { anchor };
        }

        if let Some(prev) = self.last_click_at {
            if now.saturating_duration_since(prev) <= Duration::from_millis(DOUBLE_CLICK_MS) {
                self.last_click_at = None;
                return ReleaseOutcome::DoubleClick;
            }
        }

        self.last_click_at = Some(now);
        ReleaseOutcome::Click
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
    fn small_move_is_click_and_rapid_second_is_double_click() {
        let mut ctrl = DragController::new();
        let t0 = Instant::now();

        ctrl.on_press((500, 500), (620, 688));
        assert!(ctrl.on_move((623, 690), 1.0).is_none()); // ~3.6 px <= 4.0
        assert!(!ctrl.is_dragging());
        assert_eq!(
            ctrl.on_release(t0, (500, 500), 240, 240, area()),
            ReleaseOutcome::Click
        );

        // Second click within 350 ms -> DoubleClick.
        ctrl.on_press((500, 500), (620, 688));
        assert_eq!(
            ctrl.on_release(
                t0 + Duration::from_millis(200),
                (500, 500),
                240,
                240,
                area()
            ),
            ReleaseOutcome::DoubleClick
        );

        // Third click after 350 ms -> fresh Click.
        ctrl.on_press((500, 500), (620, 688));
        assert_eq!(
            ctrl.on_release(
                t0 + Duration::from_millis(700),
                (500, 500),
                240,
                240,
                area()
            ),
            ReleaseOutcome::Click
        );
    }

    #[test]
    fn move_over_threshold_drags_and_snaps_on_release() {
        let mut ctrl = DragController::new();
        let t0 = Instant::now();

        ctrl.on_press((500, 500), (600, 600));
        let moved = ctrl.on_move((610, 600), 1.0).unwrap();
        assert!(ctrl.is_dragging());
        assert_eq!(moved, (510, 500));

        // Release near the bottom-right corner -> snaps flush to both edges.
        let outcome = ctrl.on_release(t0, (1670, 780), 240, 240, area());
        assert_eq!(
            outcome,
            ReleaseOutcome::DragFinished {
                anchor: (1680, 792)
            }
        );
        assert!(!ctrl.is_dragging());
    }

    #[test]
    fn edge_snap_clamps_out_of_bounds_and_snaps_all_edges() {
        let a = area();
        // Near left & top.
        assert_eq!(snap_to_work_area_edge(12, 18, 240, 240, a, 24), (0, 0));
        // Near right & bottom.
        assert_eq!(
            snap_to_work_area_edge(1665, 775, 240, 240, a, 24),
            (1680, 792)
        );
        // Middle stays put.
        assert_eq!(
            snap_to_work_area_edge(400, 300, 240, 240, a, 24),
            (400, 300)
        );
        // Out-of-bounds clamped safely.
        assert_eq!(
            snap_to_work_area_edge(3000, -100, 240, 240, a, 24),
            (1680, 0)
        );
    }
}
