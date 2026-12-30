//! Procedural flat 2D vector renderer for the Dexlet mascot (`tiny-skia`).
//!
//! Strictly flat geometry with locked Aurora palette tokens: zero 3D shading,
//! bevels, drop shadows, or bitmap sprites.

use dexlet_core::palette::{AURORA_MINT, MIDNIGHT_ABYSS};
use tiny_skia::{FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::pet::PetMood;
use crate::render::expressions;

/// Mascot outer body width in logical pixels.
pub const MASCOT_WIDTH: f32 = 56.0;

/// Mascot outer body height in logical pixels.
pub const MASCOT_HEIGHT: f32 = 52.0;

/// Tiny peripheral-readable vector prop spawned by idle micro-expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MicroGlyph {
    #[default]
    None,
    /// Curious floating `?` mark beside the antenna.
    Question,
    /// Joyful rising Aurora Mint sparkles.
    Sparkles,
    /// Playful tiny heart/diamond pop beside cheek.
    Heart,
    /// Rising eighth-note musical icons during mini-hum vibe.
    MusicNotes,
    /// Tiny floating `z` during sleepy nod.
    SleepZ,
}

/// Parametric pose descriptor for the procedural mascot renderer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MascotPose {
    pub mood: PetMood,
    pub eye_offset_x: f32,
    pub eye_offset_y: f32,
    pub blink_scale: f32,
    pub body_offset_y: f32,
    pub body_tilt_deg: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub antenna_tilt_rad: f32,
    pub spark_scale: f32,
    pub yawning: bool,
    pub show_reminder_ring: bool,
    /// Progress (0..1) of an active reminder reaction animation.
    pub anim_t: f32,
    /// Progress (0..1) of an active idle micro-action (drives glyph rise/fade).
    pub micro_t: f32,
    /// Diagonal visor glint sweep progress (0..1, 0 = hidden).
    pub visor_glint: f32,
    /// One-eye playful wink during the idle micro-action.
    pub wink: bool,
    /// Override eyes to happy `^ ^` arches during celebratory double-hop / vibe.
    pub happy_eyes: bool,
    /// Override eyes slightly wider during alert look-around.
    pub wide_eyes: bool,
    /// Override eyes half-lidded during sleepy nod.
    pub droopy_eyes: bool,
    /// Shy cheek blush shimmer intensity (0..1).
    pub blush: f32,
    /// Alternating twin-antenna twinkle balance (-1..1).
    pub antenna_alt: f32,
    /// Trailing spark dots intensity while gliding or looping (0..1).
    pub roam_trail: f32,
    /// Glide direction (-1 left, 1 right).
    pub roam_dir: f32,
    /// Optional floating glyph rendered beside the mascot during micro-actions.
    pub micro_glyph: MicroGlyph,
    /// Optional bottom clip line (logical Y) used by `PeekABoo` behind the taskbar.
    pub clip_bottom_y: Option<f32>,
}

impl Default for MascotPose {
    fn default() -> Self {
        Self {
            mood: PetMood::NeutralIdle,
            eye_offset_x: 0.0,
            eye_offset_y: 0.0,
            blink_scale: 1.0,
            body_offset_y: 0.0,
            body_tilt_deg: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            antenna_tilt_rad: 0.0,
            spark_scale: 1.0,
            yawning: false,
            show_reminder_ring: false,
            anim_t: 0.0,
            micro_t: 0.0,
            visor_glint: 0.0,
            wink: false,
            happy_eyes: false,
            wide_eyes: false,
            droopy_eyes: false,
            blush: 0.0,
            antenna_alt: 0.0,
            roam_trail: 0.0,
            roam_dir: 0.0,
            micro_glyph: MicroGlyph::None,
            clip_bottom_y: None,
        }
    }
}

/// Rasterize the Dexlet mascot centered at logical `(cx, cy)` into `pixmap`.
pub fn draw_mascot(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    pose: &MascotPose,
    base_transform: Transform,
) {
    let half_w = MASCOT_WIDTH * 0.5;
    let half_h = MASCOT_HEIGHT * 0.5;
    let anim_cy = cy + pose.body_offset_y;

    let mut local = Transform::identity();
    let sx = pose.scale_x.clamp(0.75, 1.35);
    let sy = pose.scale_y.clamp(0.75, 1.35);
    if (sx - 1.0).abs() > f32::EPSILON || (sy - 1.0).abs() > f32::EPSILON {
        // Anchor squash/stretch around bottom foot so Dexlet feels grounded.
        let foot_y = anim_cy + half_h;
        local = local
            .post_translate(-cx, -foot_y)
            .post_scale(sx, sy)
            .post_translate(cx, foot_y);
    }
    if pose.body_tilt_deg.abs() > f32::EPSILON {
        local = local.post_concat(Transform::from_rotate_at(pose.body_tilt_deg, cx, anim_cy));
    }
    let body_transform = base_transform.pre_concat(local);

    // Optional bottom mask for Peek-a-Boo dipping cleanly behind the taskbar edge.
    let clip_mask = pose.clip_bottom_y.and_then(|bottom_y| {
        let mut mask = tiny_skia::Mask::new(pixmap.width(), pixmap.height())?;
        let scale_y = base_transform.sy.max(0.01);
        let clip_px_y = (bottom_y * scale_y).max(0.0);
        if let Some(rect) = Rect::from_xywh(0.0, 0.0, pixmap.width() as f32, clip_px_y) {
            let path = PathBuilder::from_rect(rect);
            mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
            Some(mask)
        } else {
            None
        }
    });
    let mask_ref = clip_mask.as_ref();

    let mut layer = match mask_ref {
        Some(_) => Pixmap::new(pixmap.width(), pixmap.height()),
        None => None,
    };
    let target: &mut Pixmap = layer.as_mut().unwrap_or(pixmap);

    // 0. Focus/DeepFlow headband arch behind the antennae and body so the
    //    crown curves cleanly above the head without cutting across the forehead
    //    or diamond spark tips.
    if matches!(pose.mood, PetMood::PomodoroFocus | PetMood::DeepFlow) {
        expressions::draw_headband(target, cx, anim_cy, half_w, half_h, body_transform);
    }

    // 1. Twin diamond spark antennae behind the upper shoulders.
    let left_spark = pose.spark_scale * (1.0 + pose.antenna_alt * 0.40).max(0.35);
    let right_spark = pose.spark_scale * (1.0 - pose.antenna_alt * 0.40).max(0.35);
    draw_antenna(
        target,
        cx - 12.0,
        anim_cy - half_h + 1.5,
        -pose.antenna_tilt_rad,
        left_spark,
        body_transform,
    );
    draw_antenna(
        target,
        cx + 12.0,
        anim_cy - half_h + 1.5,
        pose.antenna_tilt_rad,
        right_spark,
        body_transform,
    );

    // 2. Outer flat-topped, flat-bottomed rounded hexagon body (#2AEAB9).
    if let Some(body_path) = build_rounded_hexagon(cx, anim_cy, half_w, half_h, 6.0) {
        let paint = solid_paint(AURORA_MINT);
        target.fill_path(&body_path, &paint, FillRule::Winding, body_transform, None);
    }

    // 3. Recessed chamfered inner visor (#061826).
    let visor_half_w = half_w * 0.72;
    let visor_half_h = half_h * 0.52;
    let visor_cy = anim_cy - 1.0;
    if let Some(visor_path) = build_rounded_hexagon(cx, visor_cy, visor_half_w, visor_half_h, 3.5) {
        let paint = solid_paint(MIDNIGHT_ABYSS);
        target.fill_path(&visor_path, &paint, FillRule::Winding, body_transform, None);
    }

    // 4. Mood-driven expression inside the visor.
    expressions::draw_expression(target, cx, visor_cy, pose, body_transform);

    // 5. Contextual flat 2D props around the mascot silhouette.
    expressions::draw_props(target, cx, anim_cy, half_w, half_h, pose, body_transform);

    if let (Some(src), Some(mask)) = (layer.as_ref(), mask_ref) {
        let paint = tiny_skia::PixmapPaint::default();
        pixmap.draw_pixmap(
            0,
            0,
            src.as_ref(),
            &paint,
            Transform::identity(),
            Some(mask),
        );
    }
}

fn draw_antenna(
    pixmap: &mut Pixmap,
    base_x: f32,
    base_y: f32,
    tilt_rad: f32,
    spark_scale: f32,
    base_transform: Transform,
) {
    let local_tilt = if tilt_rad.abs() > f32::EPSILON {
        Transform::from_rotate_at(tilt_rad.to_degrees(), base_x, base_y)
    } else {
        Transform::identity()
    };
    let transform = base_transform.pre_concat(local_tilt);

    let stem_height = 10.5;
    let tip_y = base_y - stem_height;
    let mint_paint = solid_paint(AURORA_MINT);
    let abyss_paint = solid_paint(MIDNIGHT_ABYSS);

    let mut stem = PathBuilder::new();
    stem.move_to(base_x, base_y + 1.0);
    stem.line_to(base_x, tip_y + 3.0);
    if let Some(stem_path) = stem.finish() {
        let stroke = Stroke {
            width: 2.2,
            line_cap: LineCap::Round,
            ..Default::default()
        };
        pixmap.stroke_path(&stem_path, &mint_paint, &stroke, transform, None);
    }

    let r_outer = 5.5 * spark_scale.clamp(0.8, 1.5);
    let r_inner = 2.5 * spark_scale.clamp(0.8, 1.5);
    if let Some(outer) = build_diamond_spark(base_x, tip_y, r_outer, r_outer) {
        pixmap.fill_path(&outer, &mint_paint, FillRule::Winding, transform, None);
    }
    if let Some(inner) = build_diamond_spark(base_x, tip_y, r_inner, r_inner) {
        pixmap.fill_path(&inner, &abyss_paint, FillRule::Winding, transform, None);
    }
}

pub(crate) fn solid_paint(rgba: [u8; 4]) -> Paint<'static> {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]);
    paint
}

fn build_rounded_hexagon(cx: f32, cy: f32, half_w: f32, half_h: f32, radius: f32) -> Option<Path> {
    let x_inner = half_w * 0.56;
    let verts = [
        (cx - x_inner, cy - half_h),
        (cx + x_inner, cy - half_h),
        (cx + half_w, cy),
        (cx + x_inner, cy + half_h),
        (cx - x_inner, cy + half_h),
        (cx - half_w, cy),
    ];

    let mut pb = PathBuilder::new();
    let n = verts.len();
    for i in 0..n {
        let prev = verts[(i + n - 1) % n];
        let curr = verts[i];
        let next = verts[(i + 1) % n];

        let p_in = move_toward(curr, prev, radius);
        let p_out = move_toward(curr, next, radius);

        if i == 0 {
            pb.move_to(p_in.0, p_in.1);
        } else {
            pb.line_to(p_in.0, p_in.1);
        }
        pb.quad_to(curr.0, curr.1, p_out.0, p_out.1);
    }
    pb.close();
    pb.finish()
}

fn move_toward(from: (f32, f32), to: (f32, f32), dist: f32) -> (f32, f32) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= f32::EPSILON {
        return from;
    }
    let step = dist.min(len * 0.45);
    (from.0 + dx * (step / len), from.1 + dy * (step / len))
}

pub(crate) fn build_rounded_rect(cx: f32, cy: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let left = cx - w * 0.5;
    let top = cy - h * 0.5;
    let right = cx + w * 0.5;
    let bottom = cy + h * 0.5;
    let r = r.min(w * 0.5).min(h * 0.5);

    let mut pb = PathBuilder::new();
    pb.move_to(left + r, top);
    pb.line_to(right - r, top);
    pb.quad_to(right, top, right, top + r);
    pb.line_to(right, bottom - r);
    pb.quad_to(right, bottom, right - r, bottom);
    pb.line_to(left + r, bottom);
    pb.quad_to(left, bottom, left, bottom - r);
    pb.line_to(left, top + r);
    pb.quad_to(left, top, left + r, top);
    pb.close();
    pb.finish()
}

pub(crate) fn build_diamond_spark(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    let waist = 0.28;
    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy - ry);
    pb.quad_to(cx + rx * waist, cy - ry * waist, cx + rx, cy);
    pb.quad_to(cx + rx * waist, cy + ry * waist, cx, cy + ry);
    pb.quad_to(cx - rx * waist, cy + ry * waist, cx - rx, cy);
    pb.quad_to(cx - rx * waist, cy - ry * waist, cx, cy - ry);
    pb.close();
    pb.finish()
}

#[cfg(test)]
mod tests {
    use tiny_skia::Color;

    use super::*;

    #[test]
    fn mascot_renders_aurora_tokens_and_transparent_corners() {
        let mut pixmap = Pixmap::new(240, 240).unwrap();
        pixmap.fill(Color::TRANSPARENT);
        draw_mascot(
            &mut pixmap,
            120.0,
            188.0,
            &MascotPose::default(),
            Transform::identity(),
        );

        let w = pixmap.width() as usize;
        let pixels = pixmap.pixels();

        for (x, y) in [(0, 0), (239, 0), (0, 239), (239, 239)] {
            assert_eq!(pixels[y * w + x].alpha(), 0);
        }

        let mut saw_mint = false;
        let mut saw_abyss = false;
        for y in 145..220 {
            for x in 85..155 {
                let p = pixels[y * w + x];
                if p.alpha() == 255 {
                    let rgb = [p.red(), p.green(), p.blue()];
                    if rgb == [AURORA_MINT[0], AURORA_MINT[1], AURORA_MINT[2]] {
                        saw_mint = true;
                    }
                    if rgb == [MIDNIGHT_ABYSS[0], MIDNIGHT_ABYSS[1], MIDNIGHT_ABYSS[2]] {
                        saw_abyss = true;
                    }
                }
            }
        }
        assert!(saw_mint);
        assert!(saw_abyss);
    }

    #[test]
    fn all_mood_variants_render_cleanly_with_transparent_corners() {
        let moods = [
            PetMood::NeutralIdle,
            PetMood::Drowsy,
            PetMood::Sleep,
            PetMood::TaskComplete,
            PetMood::PetClicked,
            PetMood::ReminderPing,
            PetMood::WaterReminder,
            PetMood::BreakReminder,
            PetMood::SkepticalCheck,
            PetMood::OverdueAlert,
            PetMood::PomodoroFocus,
            PetMood::DeepFlow,
            PetMood::BreakHydration,
            PetMood::CodingMode,
            PetMood::LateNightOwl,
        ];

        for mood in moods {
            let mut pixmap = Pixmap::new(240, 240).unwrap();
            pixmap.fill(Color::TRANSPARENT);
            let pose = MascotPose {
                mood,
                show_reminder_ring: mood == PetMood::ReminderPing,
                ..Default::default()
            };
            draw_mascot(&mut pixmap, 120.0, 188.0, &pose, Transform::identity());

            let w = pixmap.width() as usize;
            let pixels = pixmap.pixels();
            for (x, y) in [(0, 0), (239, 0), (0, 239), (239, 239)] {
                assert_eq!(pixels[y * w + x].alpha(), 0, "corner leak in {mood:?}");
            }
            let opaque_count = (145..220)
                .flat_map(|y| (85..155).map(move |x| pixels[y * w + x]))
                .filter(|p| p.alpha() == 255)
                .count();
            assert!(opaque_count > 500, "too few opaque pixels in {mood:?}");
        }
    }
}
