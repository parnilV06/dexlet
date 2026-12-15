//! Procedural facial expressions and contextual flat 2D props (`tiny-skia`).
//!
//! Strictly adheres to the locked Aurora palette with zero 3D shading or blurs.

use dexlet_core::palette::{AURORA_MINT, ICE_MINT_MIST, OCEANIC_SLATE};
use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::pet::PetMood;
use crate::render::mascot::{build_diamond_spark, build_rounded_rect, solid_paint, MascotPose};

/// Render eye morphs, mouth, brow accents, and visor decals for `pose.mood`.
pub fn draw_expression(
    pixmap: &mut Pixmap,
    cx: f32,
    visor_cy: f32,
    pose: &MascotPose,
    transform: Transform,
) {
    let mint = solid_paint(AURORA_MINT);
    let mist = solid_paint(ICE_MINT_MIST);
    let ox = pose.eye_offset_x;
    let oy = pose.eye_offset_y;
    let eye_cy = visor_cy - 2.0 + oy;
    let eye_spacing = 7.5;

    // 1. Eyes
    match pose.mood {
        PetMood::Sleep => {
            draw_bliss_u_eyes(pixmap, cx, eye_cy + 1.0, eye_spacing, &mint, transform);
        }
        PetMood::PetClicked => {
            draw_bliss_u_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
            draw_cheek_dashes(pixmap, cx, visor_cy + 3.5, &mist, transform);
        }
        PetMood::BreakHydration => {
            draw_bliss_u_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::TaskComplete => {
            draw_happy_arch_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::OverdueAlert => {
            draw_x_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::Drowsy | PetMood::LateNightOwl => {
            draw_half_lidded_eyes(pixmap, cx + ox, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::SkepticalCheck => {
            draw_half_lidded_eye(pixmap, cx - eye_spacing + ox, eye_cy, &mint, transform);
            draw_pill_eye(
                pixmap,
                cx + eye_spacing + ox,
                eye_cy,
                5.5,
                10.0,
                true,
                &mint,
                &mist,
                transform,
            );
            // Raised skeptical brow on right side.
            draw_line(
                pixmap,
                cx + eye_spacing - 3.5 + ox,
                eye_cy - 7.5,
                cx + eye_spacing + 3.5 + ox,
                eye_cy - 8.5,
                1.8,
                &mint,
                transform,
            );
        }
        PetMood::PomodoroFocus | PetMood::DeepFlow => {
            let eye_h = 8.0 * pose.blink_scale.clamp(0.15, 1.0);
            for side in [-1.0_f32, 1.0_f32] {
                let ex = cx + side * eye_spacing + ox;
                draw_pill_eye(
                    pixmap,
                    ex,
                    eye_cy + 0.5,
                    5.5,
                    eye_h,
                    pose.mood == PetMood::DeepFlow,
                    &mint,
                    &mist,
                    transform,
                );
                // Determined inward-angled brow.
                draw_line(
                    pixmap,
                    ex - side * 3.5,
                    eye_cy - 5.5,
                    ex + side * 3.0,
                    eye_cy - 7.5,
                    1.8,
                    &mint,
                    transform,
                );
            }
        }
        PetMood::ReminderPing => {
            for side in [-1.0_f32, 1.0_f32] {
                let ex = cx + side * eye_spacing + ox;
                draw_pill_eye(pixmap, ex, eye_cy, 6.2, 11.5, true, &mint, &mist, transform);
                // Raised alert mini-brow.
                draw_line(
                    pixmap,
                    ex - 3.0,
                    eye_cy - 8.0,
                    ex + 3.0,
                    eye_cy - 8.0,
                    1.6,
                    &mist,
                    transform,
                );
            }
        }
        PetMood::CodingMode => {
            let eye_h = 10.5 * pose.blink_scale.clamp(0.15, 1.0);
            for side in [-1.0_f32, 1.0_f32] {
                let ex = cx + side * eye_spacing + ox;
                draw_pill_eye(
                    pixmap, ex, eye_cy, 5.5, eye_h, false, &mint, &mist, transform,
                );
                if pose.blink_scale >= 0.45 {
                    draw_code_glint(pixmap, ex, eye_cy, side < 0.0, &mist, transform);
                }
            }
        }
        PetMood::NeutralIdle => {
            let eye_h = 10.5 * pose.blink_scale.clamp(0.15, 1.0);
            for side in [-1.0_f32, 1.0_f32] {
                let ex = cx + side * eye_spacing + ox;
                draw_pill_eye(
                    pixmap,
                    ex,
                    eye_cy,
                    5.5,
                    eye_h,
                    pose.blink_scale >= 0.45,
                    &mint,
                    &mist,
                    transform,
                );
            }
        }
    }

    // 2. Mouth
    let mouth_x = cx + ox * 0.5;
    let mouth_y = visor_cy + 6.5 + oy * 0.35;
    if pose.yawning {
        draw_yawn_mouth(pixmap, mouth_x, mouth_y, &mint, transform);
    } else {
        match pose.mood {
            PetMood::TaskComplete => draw_open_grin(pixmap, mouth_x, mouth_y, &mint, transform),
            PetMood::OverdueAlert => draw_wavy_mouth(pixmap, mouth_x, mouth_y, &mint, transform),
            PetMood::Drowsy | PetMood::SkepticalCheck | PetMood::PomodoroFocus => {
                draw_line(
                    pixmap,
                    mouth_x - 4.5,
                    mouth_y,
                    mouth_x + 4.5,
                    mouth_y,
                    1.8,
                    &mint,
                    transform,
                );
            }
            PetMood::DeepFlow => {
                let mut pb = PathBuilder::new();
                pb.move_to(mouth_x - 4.5, mouth_y + 0.5);
                pb.quad_to(mouth_x + 1.0, mouth_y + 2.0, mouth_x + 5.5, mouth_y - 1.5);
                stroke_path(pixmap, pb.finish(), &mint, 1.9, transform);
            }
            _ => draw_smile(pixmap, mouth_x, mouth_y, &mint, transform),
        }
    }
}

/// Render contextual flat 2D props around the mascot silhouette.
pub fn draw_props(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    half_w: f32,
    half_h: f32,
    pose: &MascotPose,
    transform: Transform,
) {
    let slate = solid_paint(OCEANIC_SLATE);
    let mist = solid_paint(ICE_MINT_MIST);

    match pose.mood {
        PetMood::PomodoroFocus | PetMood::DeepFlow => {
            // Flat over-ear headphones hugging the left/right hexagon flanks.
            for side in [-1.0_f32, 1.0_f32] {
                let cup_x = cx + side * (half_w + 1.5);
                if let Some(cup) = build_rounded_rect(cup_x, cy - 1.0, 6.5, 16.0, 3.0) {
                    pixmap.fill_path(&cup, &slate, FillRule::Winding, transform, None);
                    stroke_path(pixmap, Some(cup), &mist, 1.4, transform);
                }
            }
            let mut band = PathBuilder::new();
            band.move_to(cx - half_w - 1.0, cy - 7.5);
            band.quad_to(cx, cy - half_h - 10.0, cx + half_w + 1.0, cy - 7.5);
            stroke_path(pixmap, band.finish(), &mist, 1.8, transform);
        }
        PetMood::Sleep => {
            // Three ascending `#CBEFEB` z Z z strokes floating top-right.
            draw_z_glyph(
                pixmap,
                cx + half_w - 2.0,
                cy - half_h - 4.0,
                4.5,
                &mist,
                transform,
            );
            draw_z_glyph(
                pixmap,
                cx + half_w + 6.0,
                cy - half_h - 12.0,
                6.0,
                &mist,
                transform,
            );
            draw_z_glyph(
                pixmap,
                cx + half_w + 15.0,
                cy - half_h - 21.0,
                4.5,
                &mist,
                transform,
            );
        }
        PetMood::TaskComplete => {
            // Extra Ice Mint Mist sparkle stars.
            for (sx, sy, r) in [
                (cx - half_w - 6.0, cy - half_h + 2.0, 4.5),
                (cx + half_w + 7.0, cy - half_h - 4.0, 5.5),
                (cx + half_w + 10.0, cy + 8.0, 3.5),
            ] {
                if let Some(star) = build_diamond_spark(sx, sy, r, r) {
                    pixmap.fill_path(&star, &mist, FillRule::Winding, transform, None);
                }
            }
        }
        PetMood::BreakHydration => {
            // Minimal flat droplet/mug badge floating top-right.
            let bx = cx + half_w + 7.0;
            let by = cy - half_h - 2.0;
            let mut drop = PathBuilder::new();
            drop.move_to(bx, by - 5.5);
            drop.quad_to(bx + 5.0, by + 1.0, bx, by + 4.5);
            drop.quad_to(bx - 5.0, by + 1.0, bx, by - 5.5);
            drop.close();
            if let Some(path) = drop.finish() {
                pixmap.fill_path(&path, &mist, FillRule::Winding, transform, None);
            }
        }
        PetMood::LateNightOwl => {
            // Minimal flat crescent moon badge floating top-right.
            let mx = cx + half_w + 8.0;
            let my = cy - half_h - 6.0;
            let mut moon = PathBuilder::new();
            moon.move_to(mx, my - 6.0);
            moon.quad_to(mx + 7.0, my, mx, my + 6.0);
            moon.quad_to(mx + 2.5, my, mx, my - 6.0);
            moon.close();
            if let Some(path) = moon.finish() {
                pixmap.fill_path(&path, &mist, FillRule::Winding, transform, None);
            }
        }
        _ => {}
    }

    if pose.show_reminder_ring {
        for side in [-1.0_f32, 1.0_f32] {
            let rx = cx + side * 12.0;
            let ry = cy - half_h - 9.0;
            if let Some(ring) = build_rounded_rect(rx, ry, 14.0, 14.0, 7.0) {
                stroke_path(pixmap, Some(ring), &mist, 1.4, transform);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_pill_eye(
    pixmap: &mut Pixmap,
    ex: f32,
    ey: f32,
    w: f32,
    h: f32,
    with_highlight: bool,
    mint: &Paint<'static>,
    mist: &Paint<'static>,
    transform: Transform,
) {
    let r = (w * 0.5).min(h * 0.5);
    if let Some(eye_path) = build_rounded_rect(ex, ey, w, h, r) {
        pixmap.fill_path(&eye_path, mint, FillRule::Winding, transform, None);
    }
    if with_highlight {
        let hl = 2.0;
        if let Some(rect) = Rect::from_xywh(ex - w * 0.5 + 0.9, ey - h * 0.5 + 1.2, hl, hl) {
            let path = PathBuilder::from_rect(rect);
            pixmap.fill_path(&path, mist, FillRule::Winding, transform, None);
        }
    }
}

fn draw_half_lidded_eyes(
    pixmap: &mut Pixmap,
    cx: f32,
    eye_cy: f32,
    spacing: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    draw_half_lidded_eye(pixmap, cx - spacing, eye_cy, mint, transform);
    draw_half_lidded_eye(pixmap, cx + spacing, eye_cy, mint, transform);
}

fn draw_half_lidded_eye(
    pixmap: &mut Pixmap,
    ex: f32,
    ey: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    if let Some(path) = build_rounded_rect(ex, ey + 1.5, 6.0, 4.2, 2.0) {
        pixmap.fill_path(&path, mint, FillRule::Winding, transform, None);
    }
    draw_line(
        pixmap,
        ex - 3.6,
        ey - 0.5,
        ex + 3.6,
        ey - 0.5,
        1.5,
        mint,
        transform,
    );
}

fn draw_happy_arch_eyes(
    pixmap: &mut Pixmap,
    cx: f32,
    eye_cy: f32,
    spacing: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    for side in [-1.0_f32, 1.0_f32] {
        let ex = cx + side * spacing;
        let mut pb = PathBuilder::new();
        pb.move_to(ex - 3.5, eye_cy + 1.5);
        pb.line_to(ex, eye_cy - 3.0);
        pb.line_to(ex + 3.5, eye_cy + 1.5);
        stroke_path(pixmap, pb.finish(), mint, 2.2, transform);
    }
}

fn draw_bliss_u_eyes(
    pixmap: &mut Pixmap,
    cx: f32,
    eye_cy: f32,
    spacing: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    for side in [-1.0_f32, 1.0_f32] {
        let ex = cx + side * spacing;
        let mut pb = PathBuilder::new();
        pb.move_to(ex - 3.5, eye_cy - 1.5);
        pb.quad_to(ex, eye_cy + 3.5, ex + 3.5, eye_cy - 1.5);
        stroke_path(pixmap, pb.finish(), mint, 2.2, transform);
    }
}

fn draw_x_eyes(
    pixmap: &mut Pixmap,
    cx: f32,
    eye_cy: f32,
    spacing: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    for side in [-1.0_f32, 1.0_f32] {
        let ex = cx + side * spacing;
        draw_line(
            pixmap,
            ex - 3.2,
            eye_cy - 3.2,
            ex + 3.2,
            eye_cy + 3.2,
            2.1,
            mint,
            transform,
        );
        draw_line(
            pixmap,
            ex + 3.2,
            eye_cy - 3.2,
            ex - 3.2,
            eye_cy + 3.2,
            2.1,
            mint,
            transform,
        );
    }
}

fn draw_code_glint(
    pixmap: &mut Pixmap,
    ex: f32,
    ey: f32,
    left: bool,
    mist: &Paint<'static>,
    transform: Transform,
) {
    let dir = if left { 1.0_f32 } else { -1.0_f32 };
    let mut pb = PathBuilder::new();
    pb.move_to(ex + dir * 1.0, ey - 2.2);
    pb.line_to(ex - dir * 1.2, ey);
    pb.line_to(ex + dir * 1.0, ey + 2.2);
    stroke_path(pixmap, pb.finish(), mist, 1.2, transform);
}

fn draw_cheek_dashes(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    mist: &Paint<'static>,
    transform: Transform,
) {
    for side in [-1.0_f32, 1.0_f32] {
        let bx = cx + side * 12.5;
        draw_line(pixmap, bx - 1.5, cy, bx + 1.5, cy, 1.6, mist, transform);
    }
}

fn draw_smile(pixmap: &mut Pixmap, mx: f32, my: f32, mint: &Paint<'static>, transform: Transform) {
    let mut pb = PathBuilder::new();
    pb.move_to(mx - 5.5, my - 0.8);
    pb.quad_to(mx, my + 3.2, mx + 5.5, my - 0.8);
    stroke_path(pixmap, pb.finish(), mint, 2.0, transform);
}

fn draw_open_grin(
    pixmap: &mut Pixmap,
    mx: f32,
    my: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(mx - 5.5, my - 1.2);
    pb.line_to(mx + 5.5, my - 1.2);
    pb.quad_to(mx, my + 5.2, mx - 5.5, my - 1.2);
    pb.close();
    if let Some(path) = pb.finish() {
        pixmap.fill_path(&path, mint, FillRule::Winding, transform, None);
    }
}

fn draw_wavy_mouth(
    pixmap: &mut Pixmap,
    mx: f32,
    my: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(mx - 6.0, my);
    pb.quad_to(mx - 3.0, my - 2.5, mx, my);
    pb.quad_to(mx + 3.0, my + 2.5, mx + 6.0, my);
    stroke_path(pixmap, pb.finish(), mint, 1.8, transform);
}

fn draw_yawn_mouth(
    pixmap: &mut Pixmap,
    mx: f32,
    my: f32,
    mint: &Paint<'static>,
    transform: Transform,
) {
    if let Some(o) = build_rounded_rect(mx, my + 0.5, 5.2, 6.2, 2.6) {
        pixmap.fill_path(&o, mint, FillRule::Winding, transform, None);
    }
}

fn draw_z_glyph(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    size: f32,
    mist: &Paint<'static>,
    transform: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x, y);
    pb.line_to(x + size, y);
    pb.line_to(x, y + size);
    pb.line_to(x + size, y + size);
    stroke_path(pixmap, pb.finish(), mist, 1.3, transform);
}

#[allow(clippy::too_many_arguments)]
fn draw_line(
    pixmap: &mut Pixmap,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    width: f32,
    paint: &Paint<'static>,
    transform: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    stroke_path(pixmap, pb.finish(), paint, width, transform);
}

fn stroke_path(
    pixmap: &mut Pixmap,
    path: Option<Path>,
    paint: &Paint<'static>,
    width: f32,
    transform: Transform,
) {
    if let Some(path) = path {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pixmap.stroke_path(&path, paint, &stroke, transform, None);
    }
}
