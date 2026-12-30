//! CPU-only `tiny-skia` vector rasterizer and `softbuffer` blit pipeline.

pub mod expressions;
pub mod mascot;
pub mod pill;
pub mod text;
pub mod toast;

use tiny_skia::{Color, Pixmap, Transform};

use crate::hit_test::AlphaHitMask;
use crate::render::mascot::MascotPose;
use crate::render::pill::PillState;
use crate::render::text::TextEngine;
use crate::render::toast::ToastVisual;
use crate::toast::ToastAction;

/// Horizontal mascot center in logical pixels within the `240 x 240` canvas.
pub const MASCOT_ANCHOR_X: f32 = 120.0;

/// Vertical mascot center in logical pixels within the `240 x 240` canvas.
pub const MASCOT_ANCHOR_Y: f32 = 188.0;

/// Pack premultiplied `(r, g, b, a)` channels into a `softbuffer` `0xAARRGGBB` `u32`.
#[inline]
pub fn pack_argb_u32(r: u8, g: u8, b: u8, a: u8) -> u32 {
    (u32::from(a) << 24) | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

/// Blit premultiplied RGBA pixels from `pixmap` into a `softbuffer` pixel slice.
pub fn blit_pixmap_to_buffer(pixmap: &Pixmap, buffer: &mut [u32]) {
    for (dst, src) in buffer.iter_mut().zip(pixmap.pixels().iter()) {
        *dst = pack_argb_u32(src.red(), src.green(), src.blue(), src.alpha());
    }
}

/// Event-driven CPU renderer managing the `tiny-skia` pixmap and hit mask.
pub struct OverlayRenderer {
    pixmap: Pixmap,
    scale_factor: f64,
    dirty: bool,
    hit_mask: AlphaHitMask,
    pose: MascotPose,
    pill: PillState,
    toast: Option<ToastVisual>,
    text: TextEngine,
}

impl OverlayRenderer {
    /// Allocate a new [`OverlayRenderer`] for the given physical pixel size.
    pub fn new(width: u32, height: u32, scale_factor: f64) -> Option<Self> {
        let w = width.max(1);
        let h = height.max(1);
        let pixmap = Pixmap::new(w, h)?;
        Some(Self {
            pixmap,
            scale_factor: sanitize_scale(scale_factor),
            dirty: true,
            hit_mask: AlphaHitMask::empty(),
            pose: MascotPose::default(),
            pill: PillState::default(),
            toast: None,
            text: TextEngine::load_system(),
        })
    }

    /// Resize the backing pixmap and update DPI scaling if dimensions changed.
    pub fn resize(&mut self, width: u32, height: u32, scale_factor: f64) {
        let w = width.max(1);
        let h = height.max(1);
        let new_scale = sanitize_scale(scale_factor);

        if self.pixmap.width() != w || self.pixmap.height() != h {
            if let Some(new_pixmap) = Pixmap::new(w, h) {
                self.pixmap = new_pixmap;
                self.dirty = true;
            }
        }
        if (self.scale_factor - new_scale).abs() > f64::EPSILON {
            self.scale_factor = new_scale;
            self.dirty = true;
        }
    }

    /// Mark the canvas dirty so the next `RedrawRequested` re-rasterizes.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Returns `true` when the canvas requires re-rendering.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Update the active [`MascotPose`], marking dirty **only** if it changed.
    pub fn set_pose(&mut self, pose: MascotPose) -> bool {
        if self.pose != pose {
            self.pose = pose;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Update the live focus mini-pill, marking dirty **only** if it changed.
    pub fn set_pill(&mut self, pill: PillState) -> bool {
        if self.pill != pill {
            self.pill = pill;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Current mini-pill state (used for hit-testing).
    pub fn pill(&self) -> &PillState {
        &self.pill
    }

    /// Update the visible reminder toast, marking dirty only when it changed.
    pub fn set_toast(&mut self, toast: Option<ToastVisual>) -> bool {
        if self.toast != toast {
            self.toast = toast;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    /// Returns the logical canvas size derived from the current pixmap + DPI.
    pub fn canvas_logical_size(&self) -> (f32, f32) {
        let s = self.scale_factor as f32;
        (
            self.pixmap.width() as f32 / s,
            self.pixmap.height() as f32 / s,
        )
    }

    /// Resolve a toast button hit at logical coordinates.
    pub fn toast_action_at(&self, lx: f64, ly: f64) -> Option<ToastAction> {
        let toast = self.toast.as_ref()?;
        toast::hit_action(toast.placement, lx, ly)
    }

    /// Returns `true` if logical coordinates fall anywhere on the toast card.
    pub fn toast_contains(&self, lx: f64, ly: f64) -> bool {
        let Some(toast) = self.toast.as_ref() else {
            return false;
        };
        toast::contains(toast.placement, lx, ly)
    }

    /// Returns the alpha hit-test mask from the most recent render pass.
    pub fn hit_mask(&self) -> &AlphaHitMask {
        &self.hit_mask
    }

    /// Render the frame and blit into `surface_buffer` **only** when dirty.
    ///
    /// Returns `true` if a frame was rendered and blitted.
    pub fn render_if_dirty(&mut self, surface_buffer: &mut [u32]) -> bool {
        if !self.dirty {
            return false;
        }

        self.pixmap.fill(Color::TRANSPARENT);
        let s = self.scale_factor as f32;
        let transform = Transform::from_scale(s, s);

        mascot::draw_mascot(
            &mut self.pixmap,
            MASCOT_ANCHOR_X,
            MASCOT_ANCHOR_Y,
            &self.pose,
            transform,
        );
        pill::draw_pill(&mut self.pixmap, &self.pill, transform);
        if let Some(toast) = self.toast.as_ref() {
            toast::draw_toast(&mut self.pixmap, toast, &self.text, s, transform);
        }

        self.hit_mask = AlphaHitMask::from_pixmap(&self.pixmap);
        blit_pixmap_to_buffer(&self.pixmap, surface_buffer);
        self.dirty = false;
        true
    }
}

fn sanitize_scale(scale_factor: f64) -> f64 {
    if scale_factor.is_finite() && scale_factor > 0.0 {
        scale_factor
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use dexlet_core::palette::AURORA_MINT;
    use tiny_skia::{FillRule, Paint, PathBuilder, Rect};

    use super::*;

    #[test]
    fn pack_argb_preserves_premultiplied_alpha_and_channels() {
        assert_eq!(pack_argb_u32(0x12, 0x34, 0x56, 0x80), 0x8012_3456);
        assert_eq!(pack_argb_u32(0, 0, 0, 0), 0x0000_0000);
        assert_eq!(
            pack_argb_u32(
                AURORA_MINT[0],
                AURORA_MINT[1],
                AURORA_MINT[2],
                AURORA_MINT[3]
            ),
            0xFF2A_EAB9
        );
    }

    #[test]
    fn blit_writes_expected_u32_pixels() {
        let mut pixmap = Pixmap::new(2, 1).unwrap();
        let mut paint = Paint {
            anti_alias: false,
            ..Default::default()
        };
        paint.set_color_rgba8(255, 0, 0, 128);
        pixmap.fill_path(
            &PathBuilder::from_rect(Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap()),
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );

        let mut buf = [0u32; 2];
        blit_pixmap_to_buffer(&pixmap, &mut buf);
        let p0 = pixmap.pixels()[0];
        assert_eq!(
            buf[0],
            pack_argb_u32(p0.red(), p0.green(), p0.blue(), p0.alpha())
        );
        assert_eq!(p0.alpha(), 128);
        assert_eq!(buf[1], 0x0000_0000);
    }
}
