//! Compact live-status mini-pill drawn beside the mascot while Focus runs:
//! a frosted capsule with an Aurora Mint progress ring and crisp filled
//! seven-segment `MM:SS` digits (no stroke-glyph text).

use dexlet_core::palette::{AURORA_MINT, ICE_MINT_MIST, MIDNIGHT_ABYSS, OCEANIC_SLATE};
use tiny_skia::{FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::render::mascot::build_rounded_rect;

/// Mini-pill bounding box in the `240 × 240` logical overlay canvas.
pub const PILL_X: f32 = 62.0;
pub const PILL_Y: f32 = 92.0;
pub const PILL_W: f32 = 116.0;
pub const PILL_H: f32 = 38.0;

/// Snapshot of the live focus timer shown in the mini-pill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PillState {
    pub visible: bool,
    pub progress: f32,
    pub remaining_secs: u64,
    pub is_break: bool,
}

impl Default for PillState {
    fn default() -> Self {
        Self {
            visible: false,
            progress: 0.0,
            remaining_secs: 0,
            is_break: false,
        }
    }
}

impl PillState {
    /// Returns `true` if logical `(lx, ly)` lies inside the mini-pill capsule.
    pub fn hit(&self, lx: f64, ly: f64) -> bool {
        self.visible
            && lx >= f64::from(PILL_X)
            && lx <= f64::from(PILL_X + PILL_W)
            && ly >= f64::from(PILL_Y)
            && ly <= f64::from(PILL_Y + PILL_H)
    }
}

/// Draw the mini-pill capsule with ring gauge and tabular `MM:SS`.
pub fn draw_pill(pixmap: &mut Pixmap, state: &PillState, transform: Transform) {
    if !state.visible {
        return;
    }

    let cx = PILL_X + PILL_W * 0.5;
    let cy = PILL_Y + PILL_H * 0.5;

    // Soft shadow beneath the capsule.
    if let Some(shadow) = build_rounded_rect(cx, cy + 2.0, PILL_W + 2.0, PILL_H + 2.0, PILL_H * 0.5)
    {
        let paint = solid(0, 0, 0, 80);
        pixmap.fill_path(&shadow, &paint, FillRule::Winding, transform, None);
    }

    // Frosted midnight capsule with a single ice-mint specular rim.
    if let Some(capsule) = build_rounded_rect(cx, cy, PILL_W, PILL_H, PILL_H * 0.5) {
        let mut fill = Paint {
            anti_alias: true,
            ..Default::default()
        };
        let bg = MIDNIGHT_ABYSS;
        fill.set_color_rgba8(bg[0], bg[1], bg[2], 230);
        pixmap.fill_path(&capsule, &fill, FillRule::Winding, transform, None);

        let mut rim = Paint {
            anti_alias: true,
            ..Default::default()
        };
        rim.set_color_rgba8(203, 239, 235, 30);
        let stroke = Stroke {
            width: 1.0,
            ..Default::default()
        };
        pixmap.stroke_path(&capsule, &rim, &stroke, transform, None);
    }

    // Ring gauge on the left, optically centred with the time digits.
    let ring_cx = PILL_X + 35.5;
    let ring_cy = cy;
    let ring_r = 11.0;
    draw_ring(pixmap, ring_cx, ring_cy, ring_r, state, transform);

    // Tabular MM:SS digits.
    let mins = state.remaining_secs / 60;
    let secs = state.remaining_secs % 60;
    let text = [
        digit_char((mins / 10 % 10) as u8),
        digit_char((mins % 10) as u8),
        10,
        digit_char((secs / 10 % 10) as u8),
        digit_char((secs % 10) as u8),
    ];
    let digit_w = 5.6;
    let digit_h = 10.0;
    let gap = 2.4;
    let colon_w = 2.0;
    let mut x = PILL_X + 54.5;
    let y = cy - digit_h * 0.5;

    for ch in text {
        if ch == 10 {
            draw_colon(pixmap, x + 0.5, y, digit_h, transform);
            x += colon_w + gap;
        } else {
            draw_digit(pixmap, ch, x, y, digit_w, digit_h, transform);
            x += digit_w + gap;
        }
    }
}

fn draw_ring(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    r: f32,
    state: &PillState,
    transform: Transform,
) {
    let width = 3.2;
    // Track.
    if let Some(track) = circle_path(cx, cy, r) {
        let mut paint = Paint {
            anti_alias: true,
            ..Default::default()
        };
        let c = OCEANIC_SLATE;
        paint.set_color_rgba8(c[0], c[1], c[2], 230);
        let stroke = Stroke {
            width,
            ..Default::default()
        };
        pixmap.stroke_path(&track, &paint, &stroke, transform, None);
    }

    let progress = state.progress.clamp(0.0, 1.0);
    if progress > 0.001 {
        // Comet arc: keep at least a tiny visible sweep for small progress.
        let sweep_deg = (progress * 360.0).max(10.0);
        let path = arc_path(cx, cy, r, -90.0, -90.0 + sweep_deg);
        if let Some(path) = path {
            let mut paint = Paint {
                anti_alias: true,
                ..Default::default()
            };
            let c = if state.is_break {
                ICE_MINT_MIST
            } else {
                AURORA_MINT
            };
            paint.set_color_rgba8(c[0], c[1], c[2], c[3]);
            let stroke = Stroke {
                width,
                line_cap: LineCap::Round,
                ..Default::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, transform, None);
        }
    }
}

fn circle_path(cx: f32, cy: f32, r: f32) -> Option<Path> {
    arc_path(cx, cy, r, 0.0, 360.0)
}

/// Build a circular arc using cubic Bezier segments, clockwise in screen space.
fn arc_path(cx: f32, cy: f32, r: f32, start_deg: f32, end_deg: f32) -> Option<Path> {
    let sweep = (end_deg - start_deg).clamp(-360.0, 360.0);
    if sweep.abs() < 0.01 {
        return None;
    }
    let segments = ((sweep.abs() / 45.0).ceil() as usize).max(1);
    let step = sweep.to_radians() / segments as f32;
    let start = start_deg.to_radians();

    let mut pb = PathBuilder::new();
    let sx = cx + r * start.cos();
    let sy = cy + r * start.sin();
    pb.move_to(sx, sy);
    for i in 0..segments {
        let a0 = start + step * i as f32;
        let a1 = a0 + step;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let p0 = (cx + r * a0.cos(), cy + r * a0.sin());
        let p3 = (cx + r * a1.cos(), cy + r * a1.sin());
        let c1 = (p0.0 - k * r * a0.sin(), p0.1 + k * r * a0.cos());
        let c2 = (p3.0 + k * r * a1.sin(), p3.1 - k * r * a1.cos());
        pb.cubic_to(c1.0, c1.1, c2.0, c2.1, p3.0, p3.1);
    }
    pb.finish()
}

fn digit_char(d: u8) -> u8 {
    d.min(9)
}

/// Draw one filled seven-segment digit with rounded caps.
fn draw_digit(
    pixmap: &mut Pixmap,
    digit: u8,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    transform: Transform,
) {
    // Segments in order: A(top) B(top-right) C(bottom-right) D(bottom)
    // E(bottom-left) F(top-left) G(middle).
    let segments: [bool; 7] = [
        digit != 1 && digit != 4,
        digit != 5 && digit != 6,
        digit != 2,
        digit != 1 && digit != 4 && digit != 7,
        digit == 0 || digit == 2 || digit == 6 || digit == 8,
        digit != 1 && digit != 2 && digit != 3 && digit != 7,
        digit != 0 && digit != 1 && digit != 7,
    ];

    let t = 1.55; // segment thickness
    let r = t * 0.5;
    let segs: [(f32, f32, f32, f32); 7] = [
        (x + r, y, w - t, t),                     // A top
        (x + w - t, y + r, t, h * 0.5 - t),       // B top-right
        (x + w - t, y + h * 0.5, t, h * 0.5 - r), // C bottom-right
        (x + r, y + h - t, w - t, t),             // D bottom
        (x, y + h * 0.5, t, h * 0.5 - r),         // E bottom-left
        (x, y + r, t, h * 0.5 - t),               // F top-left
        (x + r, y + h * 0.5 - t * 0.5, w - t, t), // G middle
    ];

    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(
        ICE_MINT_MIST[0],
        ICE_MINT_MIST[1],
        ICE_MINT_MIST[2],
        ICE_MINT_MIST[3],
    );
    for (on, (sx, sy, sw, sh)) in segments.iter().zip(segs.iter()) {
        if !on || *sw <= 0.0 || *sh <= 0.0 {
            continue;
        }
        if let Some(rect) = Rect::from_xywh(*sx, *sy, *sw, *sh) {
            let path = PathBuilder::from_rect(rect);
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                transform.pre_concat(Transform::identity()),
                None,
            );
        }
    }
}

fn draw_colon(pixmap: &mut Pixmap, x: f32, y: f32, h: f32, transform: Transform) {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(
        ICE_MINT_MIST[0],
        ICE_MINT_MIST[1],
        ICE_MINT_MIST[2],
        ICE_MINT_MIST[3],
    );
    for cy in [y + h * 0.30, y + h * 0.70] {
        if let Some(rect) = Rect::from_xywh(x, cy - 0.9, 1.8, 1.8) {
            let path = PathBuilder::from_rect(rect);
            pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
        }
    }
}

fn solid(r: u8, g: u8, b: u8, a: u8) -> Paint<'static> {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(r, g, b, a);
    paint
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_hit_only_when_visible() {
        let mut state = PillState::default();
        assert!(!state.hit(120.0, 111.0));
        state.visible = true;
        assert!(state.hit(120.0, 111.0));
        assert!(!state.hit(10.0, 10.0));
        assert!(!state.hit(200.0, 111.0));
    }

    #[test]
    fn pill_renders_visible_pixels_inside_capsule_only() {
        let mut pixmap = Pixmap::new(240, 240).unwrap();
        pixmap.fill(tiny_skia::Color::TRANSPARENT);
        let state = PillState {
            visible: true,
            progress: 0.5,
            remaining_secs: 24 * 60 + 12,
            is_break: false,
        };
        draw_pill(&mut pixmap, &state, Transform::identity());
        // Center of the capsule is opaque; far corner stays transparent.
        let center = pixmap.pixel(120, 111).unwrap();
        assert!(center.alpha() > 180);
        let corner = pixmap.pixel(2, 2).unwrap();
        assert_eq!(corner.alpha(), 0);
        // Digits draw ice-mint pixels to the right of the ring.
        let mut has_light = false;
        for x in 112..160 {
            for y in 103..120 {
                let p = pixmap.pixel(x, y).unwrap();
                if p.alpha() > 200 && p.red() > 150 && p.green() > 190 {
                    has_light = true;
                }
            }
        }
        assert!(has_light);
    }

    #[test]
    fn invisible_pill_draws_nothing() {
        let mut pixmap = Pixmap::new(240, 240).unwrap();
        pixmap.fill(tiny_skia::Color::TRANSPARENT);
        draw_pill(&mut pixmap, &PillState::default(), Transform::identity());
        assert!(pixmap.pixels().iter().all(|p| p.alpha() == 0));
    }
}
