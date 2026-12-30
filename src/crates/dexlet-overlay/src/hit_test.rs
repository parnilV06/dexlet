//! Per-pixel alpha hit-testing for transparent click-through overlay windows.

use tiny_skia::Pixmap;

#[cfg(test)]
use crate::window::CANVAS_LOGICAL_SIZE;

/// Minimum pixel alpha required for a cursor coordinate to intercept mouse input.
pub const HIT_ALPHA_THRESHOLD: u8 = 16;

/// Logical padding (in px) around opaque pixels so thin antenna stems and
/// rounded hexagon corners are forgiving to click.
const FORGIVING_RADIUS_LOGICAL: f64 = 3.0;

/// Convert global screen cursor coordinates into window-local logical coordinates
/// using the window's client origin (`inner_position`) and DPI `scale_factor`.
pub fn screen_cursor_to_local_logical(
    cursor_screen: (i32, i32),
    window_origin: (i32, i32),
    scale_factor: f64,
) -> Option<(f64, f64)> {
    if !scale_factor.is_finite() || scale_factor <= 0.0 {
        return None;
    }
    let dx = f64::from(cursor_screen.0.saturating_sub(window_origin.0));
    let dy = f64::from(cursor_screen.1.saturating_sub(window_origin.1));
    Some((dx / scale_factor, dy / scale_factor))
}

/// Returns `true` if logical coordinates fall inside a canvas of `width × height`.
pub fn is_inside_canvas_logical_sized(lx: f64, ly: f64, width: f64, height: f64) -> bool {
    (0.0..=width).contains(&lx) && (0.0..=height).contains(&ly)
}

/// Compact alpha lookup mask built from the latest rendered [`Pixmap`].
#[derive(Debug, Clone)]
pub struct AlphaHitMask {
    width: u32,
    height: u32,
    alpha: Vec<u8>,
}

impl AlphaHitMask {
    /// Create an empty transparent mask.
    pub fn empty() -> Self {
        Self {
            width: 0,
            height: 0,
            alpha: Vec::new(),
        }
    }

    /// Build a hit mask from the alpha channel of `pixmap`.
    pub fn from_pixmap(pixmap: &Pixmap) -> Self {
        let width = pixmap.width();
        let height = pixmap.height();
        let alpha = pixmap.pixels().iter().map(|p| p.alpha()).collect();
        Self {
            width,
            height,
            alpha,
        }
    }

    /// Construct a mask directly from raw alpha bytes (useful for tests).
    #[cfg(test)]
    pub fn from_raw(width: u32, height: u32, alpha: Vec<u8>) -> Self {
        Self {
            width,
            height,
            alpha,
        }
    }

    /// Returns `true` if physical pixel `(x, y)` is inside bounds and has
    /// `alpha >= HIT_ALPHA_THRESHOLD`.
    pub fn is_hit_physical(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 {
            return false;
        }
        let ux = x as u32;
        let uy = y as u32;
        if ux >= self.width || uy >= self.height {
            return false;
        }
        let idx = (uy as usize)
            .saturating_mul(self.width as usize)
            .saturating_add(ux as usize);
        self.alpha
            .get(idx)
            .is_some_and(|&a| a >= HIT_ALPHA_THRESHOLD)
    }

    /// Returns `true` if logical coordinate `(x, y)` at `scale_factor` hits an
    /// opaque pixel (`alpha >= HIT_ALPHA_THRESHOLD`).
    pub fn is_hit_logical(&self, x: f64, y: f64, scale_factor: f64) -> bool {
        if !x.is_finite() || !y.is_finite() || !scale_factor.is_finite() || scale_factor <= 0.0 {
            return false;
        }
        let px = (x * scale_factor).floor() as i32;
        let py = (y * scale_factor).floor() as i32;
        self.is_hit_physical(px, py)
    }

    /// Slightly forgiving hit-test around opaque pixels so thin antenna stems
    /// and rounded corners are easy to click on high-DPI displays.
    pub fn is_hit_forgiving(&self, x: f64, y: f64, scale_factor: f64) -> bool {
        if self.is_hit_logical(x, y, scale_factor) {
            return true;
        }
        let r = FORGIVING_RADIUS_LOGICAL;
        for (ox, oy) in [
            (-r, 0.0),
            (r, 0.0),
            (0.0, -r),
            (0.0, r),
            (-r * 0.7, -r * 0.7),
            (r * 0.7, -r * 0.7),
            (-r * 0.7, r * 0.7),
            (r * 0.7, r * 0.7),
        ] {
            if self.is_hit_logical(x + ox, y + oy, scale_factor) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::mascot::{draw_mascot, MascotPose};
    use crate::render::{MASCOT_ANCHOR_X, MASCOT_ANCHOR_Y};
    use tiny_skia::{Color, Transform};

    #[test]
    fn physical_threshold_and_bounds_check() {
        let mask = AlphaHitMask::from_raw(3, 2, vec![0, 15, 16, 255, 0, 128]);
        assert!(!mask.is_hit_physical(0, 0)); // alpha 0
        assert!(!mask.is_hit_physical(1, 0)); // alpha 15 (< 16)
        assert!(mask.is_hit_physical(2, 0)); // alpha 16 (threshold)
        assert!(mask.is_hit_physical(0, 1)); // alpha 255
        assert!(!mask.is_hit_physical(-1, 0));
        assert!(!mask.is_hit_physical(3, 0));
        assert!(!mask.is_hit_physical(0, 2));
    }

    #[test]
    fn logical_hit_scales_for_hidpi() {
        let mut alpha = vec![0u8; 16];
        alpha[2 * 4 + 3] = 200;
        let mask = AlphaHitMask::from_raw(4, 4, alpha);

        assert!(!mask.is_hit_logical(0.5, 0.5, 2.0));
        assert!(!mask.is_hit_logical(1.0, 1.0, 2.0));
        assert!(mask.is_hit_logical(1.6, 1.2, 2.0));
        assert!(!mask.is_hit_logical(1.6, 1.2, 0.0));
    }

    #[test]
    fn screen_cursor_to_local_logical_at_1_0_and_1_5_dpi() {
        // 1.0 DPI
        let pos_1x = screen_cursor_to_local_logical((1120, 980), (1000, 792), 1.0).unwrap();
        assert!((pos_1x.0 - 120.0).abs() < 1e-6);
        assert!((pos_1x.1 - 188.0).abs() < 1e-6);

        // 1.5 DPI (180 px offset == 120 logical px; 282 px offset == 188 logical px)
        let pos_15x = screen_cursor_to_local_logical((1180, 1074), (1000, 792), 1.5).unwrap();
        assert!((pos_15x.0 - 120.0).abs() < 1e-6);
        assert!((pos_15x.1 - 188.0).abs() < 1e-6);

        assert!(screen_cursor_to_local_logical((0, 0), (0, 0), 0.0).is_none());
    }

    #[test]
    fn toast_and_mascot_hit_rects_work_at_1_0_and_1_5_dpi() {
        use crate::render::text::TextEngine;
        use crate::render::toast::{
            contains, draw_toast, hit_action, toast_rect, ToastPlacement, ToastVisual,
            TOAST_CANVAS_LOGICAL_H,
        };
        use dexlet_core::ReminderKind;

        let text = TextEngine::load_system();
        let visual = ToastVisual {
            title: "Drink water".to_owned(),
            subtitle: "Every 1 hr".to_owned(),
            kind: ReminderKind::Water,
            queued: 0,
            placement: ToastPlacement::Above,
        };
        let (cx, cy, cw, ch) = toast_rect(ToastPlacement::Above);
        for scale in [1.0_f64, 1.5_f64] {
            let w = (CANVAS_LOGICAL_SIZE * scale).round() as u32;
            let h = (TOAST_CANVAS_LOGICAL_H as f64 * scale).round() as u32;
            let mut pixmap = Pixmap::new(w, h).unwrap();
            pixmap.fill(Color::TRANSPARENT);
            let transform = Transform::from_scale(scale as f32, scale as f32);
            draw_mascot(
                &mut pixmap,
                MASCOT_ANCHOR_X,
                MASCOT_ANCHOR_Y,
                &MascotPose::default(),
                transform,
            );
            draw_toast(&mut pixmap, &visual, &text, scale as f32, transform);
            let mask = AlphaHitMask::from_pixmap(&pixmap);

            // Mascot center still hits and empty gaps between toast/mascot pass through.
            assert!(mask.is_hit_forgiving(
                f64::from(MASCOT_ANCHOR_X),
                f64::from(MASCOT_ANCHOR_Y),
                scale
            ));
            assert!(!mask.is_hit_forgiving(4.0, 4.0, scale));
            // Gap between the bottom of the toast card and the mascot antennas.
            assert!(!mask.is_hit_forgiving(120.0, f64::from(cy) + 62.0, scale));

            // Toast card body and each button are hittable at logical coordinates.
            let card_mid = (f64::from(cx + 14.0), f64::from(cy + ch * 0.5));
            assert!(contains(ToastPlacement::Above, card_mid.0, card_mid.1));
            assert!(mask.is_hit_forgiving(card_mid.0, card_mid.1, scale));
            for (action, bx, by, bw, bh) in
                crate::render::toast::toast_button_rects(ToastPlacement::Above)
            {
                let hx = f64::from(bx + bw * 0.5);
                let hy = f64::from(by + bh * 0.5);
                assert_eq!(hit_action(ToastPlacement::Above, hx, hy), Some(action));
                assert!(
                    mask.is_hit_logical(hx, hy, scale),
                    "button {action:?} must hit at {scale}x"
                );
            }
            // Dead space between the caption and the mascot stays click-through.
            assert!(!mask.is_hit_forgiving(120.0, 150.0, scale));
            let _ = (cx, cw, ch);
        }
    }

    #[test]
    fn mascot_hit_transitions_at_1_0_and_1_5_dpi() {
        for scale in [1.0_f64, 1.5_f64] {
            let size = (CANVAS_LOGICAL_SIZE * scale).round() as u32;
            let mut pixmap = Pixmap::new(size, size).unwrap();
            pixmap.fill(Color::TRANSPARENT);
            draw_mascot(
                &mut pixmap,
                MASCOT_ANCHOR_X,
                MASCOT_ANCHOR_Y,
                &MascotPose::default(),
                Transform::from_scale(scale as f32, scale as f32),
            );
            let mask = AlphaHitMask::from_pixmap(&pixmap);

            // Center of mascot must hit; outer transparent corners must pass through.
            assert!(
                mask.is_hit_forgiving(
                    f64::from(MASCOT_ANCHOR_X),
                    f64::from(MASCOT_ANCHOR_Y),
                    scale
                ),
                "expected hit on mascot center at scale {scale}"
            );
            assert!(
                !mask.is_hit_forgiving(4.0, 4.0, scale),
                "expected pass-through on top-left corner at scale {scale}"
            );
            assert!(
                !mask.is_hit_forgiving(236.0, 236.0, scale),
                "expected pass-through on bottom-right corner at scale {scale}"
            );
        }
    }
}
