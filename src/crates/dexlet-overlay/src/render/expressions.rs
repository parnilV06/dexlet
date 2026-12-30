//! Procedural facial expressions and contextual flat 2D props (`tiny-skia`).
//!
//! Strictly adheres to the locked Aurora palette with zero 3D shading or blurs.

use dexlet_core::palette::{AURORA_MINT, ICE_MINT_MIST, OCEANIC_SLATE};
use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::pet::PetMood;
use crate::render::mascot::{
    build_diamond_spark, build_rounded_rect, solid_paint, MascotPose, MicroGlyph,
};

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

    // 0. Aqua visor pulse for the Water reminder reaction.
    if pose.mood == PetMood::WaterReminder {
        let pulse = 0.5 + 0.5 * (pose.anim_t * std::f32::consts::TAU * 2.0).sin();
        let alpha = (70.0 + 60.0 * pulse).round().clamp(0.0, 255.0) as u8;
        if let Some(glow) = build_rounded_rect(cx, visor_cy, 35.0, 22.0, 6.0) {
            pixmap.fill_path(
                &glow,
                &rgba_paint([79, 227, 208, alpha]),
                FillRule::Winding,
                transform,
                None,
            );
        }
    }

    // 1. Eyes
    match pose.mood {
        PetMood::Sleep => {
            draw_bliss_u_eyes(pixmap, cx, eye_cy + 1.0, eye_spacing, &mint, transform);
        }
        PetMood::PetClicked => {
            draw_bliss_u_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
            draw_cheek_dashes(pixmap, cx, visor_cy + 3.5, &mist, transform);
        }
        PetMood::BreakHydration | PetMood::BreakReminder => {
            draw_bliss_u_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
            if pose.mood == PetMood::BreakReminder {
                let blush_alpha = (90.0 + 80.0 * pose.anim_t).round().clamp(0.0, 255.0) as u8;
                draw_cheek_blush(
                    pixmap,
                    cx,
                    visor_cy + 4.0,
                    [203, 239, 235, blush_alpha],
                    transform,
                );
            }
        }
        PetMood::WaterReminder => {
            draw_happy_arch_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::TaskComplete => {
            draw_happy_arch_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::OverdueAlert => {
            draw_x_eyes(pixmap, cx, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::Drowsy => {
            draw_half_lidded_eyes(pixmap, cx + ox, eye_cy, eye_spacing, &mint, transform);
        }
        PetMood::LateNightOwl => {
            if pose.happy_eyes {
                draw_happy_arch_eyes(pixmap, cx + ox, eye_cy, eye_spacing, &mint, transform);
            } else if pose.wink {
                draw_pill_eye(
                    pixmap,
                    cx - eye_spacing + ox,
                    eye_cy,
                    5.5,
                    10.5,
                    true,
                    &mint,
                    &mist,
                    transform,
                );
                let mut wink = PathBuilder::new();
                let wx = cx + eye_spacing + ox;
                wink.move_to(wx - 4.0, eye_cy + 1.2);
                wink.quad_to(wx, eye_cy - 3.0, wx + 4.0, eye_cy + 1.2);
                stroke_path(pixmap, wink.finish(), &mint, 2.2, transform);
            } else if pose.wide_eyes {
                for side in [-1.0_f32, 1.0_f32] {
                    let ex = cx + side * eye_spacing + ox;
                    draw_pill_eye(pixmap, ex, eye_cy, 6.2, 12.2, true, &mint, &mist, transform);
                }
            } else {
                draw_half_lidded_eyes(pixmap, cx + ox, eye_cy, eye_spacing, &mint, transform);
            }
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
        PetMood::NeutralIdle | PetMood::CodingMode
            if pose.happy_eyes || pose.wink || pose.droopy_eyes || pose.wide_eyes =>
        {
            if pose.happy_eyes {
                draw_happy_arch_eyes(pixmap, cx + ox, eye_cy, eye_spacing, &mint, transform);
            } else if pose.wink {
                draw_pill_eye(
                    pixmap,
                    cx - eye_spacing + ox,
                    eye_cy,
                    5.5,
                    10.5,
                    true,
                    &mint,
                    &mist,
                    transform,
                );
                let mut wink = PathBuilder::new();
                let wx = cx + eye_spacing + ox;
                wink.move_to(wx - 4.0, eye_cy + 1.2);
                wink.quad_to(wx, eye_cy - 3.0, wx + 4.0, eye_cy + 1.2);
                stroke_path(pixmap, wink.finish(), &mint, 2.2, transform);
            } else if pose.droopy_eyes {
                draw_half_lidded_eyes(pixmap, cx + ox, eye_cy + 0.5, eye_spacing, &mint, transform);
            } else {
                for side in [-1.0_f32, 1.0_f32] {
                    let ex = cx + side * eye_spacing + ox;
                    draw_pill_eye(pixmap, ex, eye_cy, 6.2, 12.2, true, &mint, &mist, transform);
                }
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
            PetMood::WaterReminder => {
                // Cheerful little sip/gulp "o" mouth.
                if let Some(gulp) = build_rounded_rect(mouth_x, mouth_y + 0.2, 4.8, 5.6, 2.4) {
                    pixmap.fill_path(&gulp, &mint, FillRule::Winding, transform, None);
                }
            }
            PetMood::BreakReminder => draw_smile(pixmap, mouth_x, mouth_y, &mint, transform),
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

    // 3. Idle micro-action overlays: diagonal visor glint sweep + rosy-mint blush.
    if pose.visor_glint > 0.0
        && pose.visor_glint < 1.0
        && matches!(
            pose.mood,
            PetMood::NeutralIdle | PetMood::CodingMode | PetMood::LateNightOwl
        )
    {
        let gx = cx - 16.0 + pose.visor_glint * 32.0;
        let glint = rgba_paint([203, 239, 235, 140]);
        draw_line(
            pixmap,
            gx - 2.8,
            visor_cy - 10.0,
            gx + 1.6,
            visor_cy + 10.0,
            3.0,
            &glint,
            transform,
        );
        draw_line(
            pixmap,
            gx + 2.4,
            visor_cy - 8.5,
            gx + 5.6,
            visor_cy + 8.5,
            1.4,
            &glint,
            transform,
        );
    }
    if pose.blush > 0.0
        && matches!(
            pose.mood,
            PetMood::NeutralIdle | PetMood::CodingMode | PetMood::LateNightOwl
        )
    {
        let alpha = (175.0 * pose.blush).round().clamp(0.0, 255.0) as u8;
        draw_cheek_blush(
            pixmap,
            cx,
            visor_cy + 4.0,
            [248, 168, 184, alpha],
            transform,
        );
    }
}

/// Draw the tapered over-head headband arch behind Dexlet's body & antennae so
/// it hugs cleanly ~3 px outside the rounded hexagon crown and terminates right
/// into the top center of the left/right earcup shells.
pub fn draw_headband(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    half_w: f32,
    half_h: f32,
    transform: Transform,
) {
    // Anchor points tracing ~3 px outside the rounded hexagon top & sloped sides.
    let crown_y = cy - half_h - 4.2;
    let deep_slate = rgba_paint([17, 40, 58, 255]); // #11283A
    let outer_slate = solid_paint(OCEANIC_SLATE); // #173247
    let soft_rim = rgba_paint([203, 239, 235, 92]); // subtle ~36% Ice Mint Mist

    // Tapered ribbon polygon (thicker 4.2 px at crown, tapering to 2.6 px at earcup joins).
    let samples = 24;
    let mut outer_pts = Vec::with_capacity(samples + 1);
    let mut inner_pts = Vec::with_capacity(samples + 1);

    let p0 = (cx - half_w - 4.4, cy - 6.8);
    let c1 = (cx - half_w - 5.2, cy - half_h - 5.2);
    let c2 = (cx + half_w + 5.2, cy - half_h - 5.2);
    let p3 = (cx + half_w + 4.4, cy - 6.8);

    // Sample a smooth cubic arch whose apex sits cleanly above the flat top edge.
    let eval_arch = |t: f32| -> (f32, f32) {
        let t = t.clamp(0.0, 1.0);
        let u = 1.0 - t;
        let x =
            u * u * u * p0.0 + 3.0 * u * u * t * c1.0 + 3.0 * u * t * t * c2.0 + t * t * t * p3.0;
        let base_y =
            u * u * u * p0.1 + 3.0 * u * u * t * c1.1 + 3.0 * u * t * t * c2.1 + t * t * t * p3.1;
        // Guard sin() >= 0.0 so f32 PI rounding at t=1.0 never produces NaN in powf().
        let flat_lift = (t * std::f32::consts::PI).sin().max(0.0).powf(0.6) * 2.4;
        let y = (base_y - flat_lift).max(crown_y - 3.6);
        (x, y)
    };

    for i in 0..=samples {
        let t = i as f32 / samples as f32;
        let (x, y) = eval_arch(t);
        let prev = eval_arch((t - 0.02).max(0.0));
        let next = eval_arch((t + 0.02).min(1.0));
        let tx = next.0 - prev.0;
        let ty = next.1 - prev.1;
        let len = (tx * tx + ty * ty).sqrt().max(0.001);
        // Outward normal pointing upward/away from head center.
        let nx = ty / len;
        let ny = -tx / len;

        let half_thick = 1.3 + 0.85 * (t * std::f32::consts::PI).sin();
        outer_pts.push((x + nx * half_thick, y + ny * half_thick));
        inner_pts.push((x - nx * half_thick, y - ny * half_thick));
    }

    let mut pb = PathBuilder::new();
    for (i, &(x, y)) in outer_pts.iter().enumerate() {
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    for &(x, y) in inner_pts.iter().rev() {
        pb.line_to(x, y);
    }
    pb.close();
    if let Some(band_path) = pb.finish() {
        pixmap.fill_path(&band_path, &outer_slate, FillRule::Winding, transform, None);
        stroke_path(pixmap, Some(band_path), &deep_slate, 0.8, transform);
    }

    // Subtle 1 px top specular rim across the upper crown only (t in 0.14..=0.86).
    let mut rim_pb = PathBuilder::new();
    let start_idx = 3;
    let end_idx = samples - 3;
    for (k, i) in (start_idx..=end_idx).enumerate() {
        let (x, y) = outer_pts[i];
        if k == 0 {
            rim_pb.move_to(x, y + 0.45);
        } else {
            rim_pb.line_to(x, y + 0.45);
        }
    }
    stroke_path(pixmap, rim_pb.finish(), &soft_rim, 0.95, transform);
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
            // Sleek over-ear studio cans seated flush on the left/right bevels,
            // centered on the visor/eye axis. Headband is drawn behind the body
            // in `mascot::draw_mascot` via `draw_headband`.
            let ear_cy = cy - 0.8;
            let deep_pad = rgba_paint([6, 24, 38, 255]); // #061826 cushion
            let yoke_slate = rgba_paint([17, 40, 58, 255]); // #11283A hinge cap
            let soft_rim = rgba_paint([203, 239, 235, 96]); // ~38% subtle rim
            let mint = solid_paint(AURORA_MINT);
            let is_deep = pose.mood == PetMood::DeepFlow;

            for side in [-1.0_f32, 1.0_f32] {
                // Inner Midnight Abyss cushion pad hugging the outer hexagon flank.
                let pad_x = cx + side * (half_w + 0.4);
                if let Some(pad) = build_rounded_rect(pad_x, ear_cy, 4.4, 16.0, 2.2) {
                    pixmap.fill_path(&pad, &deep_pad, FillRule::Winding, transform, None);
                }

                // Compact yoke hinge cap receiving the headband end cleanly.
                let yoke_x = cx + side * (half_w + 4.4);
                if let Some(yoke) = build_rounded_rect(yoke_x, ear_cy - 6.8, 3.6, 3.0, 1.3) {
                    pixmap.fill_path(&yoke, &yoke_slate, FillRule::Winding, transform, None);
                    stroke_path(pixmap, Some(yoke), &soft_rim, 0.7, transform);
                }

                // Outward-curved D-shaped studio-can shell in Oceanic Slate.
                let inner_x = cx + side * (half_w + 1.4);
                let outer_x = cx + side * (half_w + 7.6);
                let top_y = ear_cy - 6.8;
                let bot_y = ear_cy + 6.8;
                let mut shell_pb = PathBuilder::new();
                shell_pb.move_to(inner_x, top_y);
                shell_pb.quad_to(
                    outer_x + side * 0.4,
                    top_y - 0.3,
                    outer_x + side * 0.6,
                    ear_cy,
                );
                shell_pb.quad_to(outer_x + side * 0.4, bot_y + 0.3, inner_x, bot_y);
                shell_pb.close();
                if let Some(shell) = shell_pb.finish() {
                    pixmap.fill_path(&shell, &slate, FillRule::Winding, transform, None);
                    stroke_path(pixmap, Some(shell), &soft_rim, 0.95, transform);
                }

                // Subtle Aurora Mint indicator slit (tight soft glow in DeepFlow).
                let slit_x = cx + side * (half_w + 4.8);
                if is_deep {
                    if let Some(glow) = build_rounded_rect(slit_x, ear_cy, 3.4, 7.2, 1.7) {
                        pixmap.fill_path(
                            &glow,
                            &rgba_paint([42, 234, 185, 72]),
                            FillRule::Winding,
                            transform,
                            None,
                        );
                    }
                }
                if let Some(slit) = build_rounded_rect(slit_x, ear_cy, 1.4, 5.2, 0.7) {
                    pixmap.fill_path(&slit, &mint, FillRule::Winding, transform, None);
                }
            }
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
        PetMood::WaterReminder => {
            // Rising translucent bubbles + bobbing water droplet beside Dexlet.
            let aqua = rgba_paint([79, 227, 208, 255]);
            let aqua_soft = rgba_paint([79, 227, 208, 120]);
            let bob = 4.0 * (pose.anim_t * std::f32::consts::TAU * 2.0).sin();
            let bx = cx + half_w + 6.0;
            let by = cy - half_h - 1.0 + bob;
            let mut drop = PathBuilder::new();
            drop.move_to(bx, by - 6.0);
            drop.quad_to(bx + 5.4, by + 1.0, bx, by + 5.0);
            drop.quad_to(bx - 5.4, by + 1.0, bx, by - 6.0);
            drop.close();
            if let Some(path) = drop.finish() {
                pixmap.fill_path(&path, &aqua, FillRule::Winding, transform, None);
            }
            if let Some(hl) = build_rounded_rect(bx - 1.3, by + 0.6, 1.7, 2.8, 0.8) {
                pixmap.fill_path(
                    &hl,
                    &rgba_paint([230, 255, 250, 200]),
                    FillRule::Winding,
                    transform,
                    None,
                );
            }
            for (i, (ox, oy, r)) in [(-16.0, 8.0, 2.4), (-8.0, 18.0, 1.8), (2.0, 12.0, 2.0)]
                .iter()
                .enumerate()
            {
                let rise = (pose.anim_t * 14.0 + i as f32 * 4.0) % 14.0;
                let bubble_x = cx + ox;
                let bubble_y = cy - half_h + oy - rise;
                if let Some(circle) = circle_path(bubble_x, bubble_y, *r) {
                    stroke_ring(pixmap, circle, &aqua_soft, 1.2, transform);
                }
            }
        }
        PetMood::BreakReminder => {
            // Steamy mug prop with wavy steam curls and drifting sparkles.
            let cream = rgba_paint([244, 228, 184, 255]);
            let steam_paint = rgba_paint([230, 255, 250, 180]);
            let mx = cx + half_w + 5.0;
            let my = cy + 6.0;
            if let Some(mug) = build_rounded_rect(mx, my, 14.0, 12.0, 3.4) {
                pixmap.fill_path(&mug, &cream, FillRule::Winding, transform, None);
            }
            let mut handle = PathBuilder::new();
            handle.move_to(mx + 6.2, my - 3.0);
            handle.quad_to(mx + 12.2, my - 2.4, mx + 11.4, my + 1.6);
            handle.quad_to(mx + 10.8, my + 4.6, mx + 6.4, my + 3.6);
            stroke_path(pixmap, handle.finish(), &cream, 1.9, transform);
            for i in 0..3 {
                let sx = mx - 4.0 + i as f32 * 4.0;
                let wave = (pose.anim_t * std::f32::consts::TAU + i as f32).sin() * 1.8;
                let mut steam = PathBuilder::new();
                steam.move_to(sx, my - 7.5);
                steam.quad_to(sx + 2.2 + wave, my - 10.5, sx, my - 13.0);
                steam.quad_to(sx - 2.0 + wave, my - 15.4, sx + 0.6, my - 18.0);
                stroke_path(pixmap, steam.finish(), &steam_paint, 1.4, transform);
            }
            for (i, (sx, sy, r)) in [(-10.0, 16.0, 3.2), (4.0, 22.0, 2.4), (-2.0, 6.0, 2.0)]
                .iter()
                .enumerate()
            {
                let drift = (pose.anim_t * std::f32::consts::TAU + i as f32 * 1.3).sin() * 2.6;
                if let Some(star) = build_diamond_spark(
                    cx + sx + drift,
                    cy - half_h + sy - pose.anim_t * 4.0,
                    *r,
                    *r,
                ) {
                    pixmap.fill_path(&star, &mist, FillRule::Winding, transform, None);
                }
            }
        }
        PetMood::ReminderPing => {
            // Crisp bell badge floating top-right.
            let bx = cx + half_w + 6.0;
            let by = cy - half_h - 2.0;
            let bell_paint = rgba_paint([230, 255, 250, 255]);
            let mut bell = PathBuilder::new();
            bell.move_to(bx, by - 6.0);
            bell.quad_to(bx + 4.8, by - 5.4, bx + 4.4, by + 0.2);
            bell.quad_to(bx + 5.0, by + 3.6, bx + 6.2, by + 4.6);
            bell.line_to(bx - 6.2, by + 4.6);
            bell.quad_to(bx - 5.0, by + 3.6, bx - 4.4, by + 0.2);
            bell.quad_to(bx - 4.8, by - 5.4, bx, by - 6.0);
            bell.close();
            if let Some(path) = bell.finish() {
                pixmap.fill_path(&path, &bell_paint, FillRule::Winding, transform, None);
            }
            if let Some(clapper) = circle_path(bx, by + 6.2, 1.7) {
                pixmap.fill_path(&clapper, &bell_paint, FillRule::Winding, transform, None);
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

    // Trailing mint spark dots while gliding or sky-looping across the desktop.
    if pose.roam_trail > 0.001 {
        let dir = if pose.roam_dir.abs() < 0.1 {
            1.0
        } else {
            pose.roam_dir.signum()
        };
        let trail = pose.roam_trail.clamp(0.0, 1.0);
        for (i, (dist, dy, r)) in [
            (8.0_f32, 8.0_f32, 2.8_f32),
            (17.0, 3.0, 2.2),
            (25.0, 9.0, 1.7),
        ]
        .iter()
        .enumerate()
        {
            let alpha = (trail * (180.0 - i as f32 * 42.0)).clamp(0.0, 255.0) as u8;
            let sx = cx - dir * (half_w + dist);
            let sy = cy - half_h + dy;
            if let Some(dot) = build_diamond_spark(sx, sy, *r, *r) {
                pixmap.fill_path(
                    &dot,
                    &rgba_paint([42, 234, 185, alpha]),
                    FillRule::Winding,
                    transform,
                    None,
                );
            }
        }
    }

    // Peripheral-readable floating micro-expression glyphs (always within 240×240).
    draw_micro_glyph(pixmap, cx, cy, half_w, half_h, pose, transform);
}

fn draw_micro_glyph(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    half_w: f32,
    half_h: f32,
    pose: &MascotPose,
    transform: Transform,
) {
    let t = pose.micro_t.clamp(0.0, 1.0);
    let fade = (t * std::f32::consts::PI).sin().clamp(0.0, 1.0);
    if fade <= 0.01 {
        return;
    }
    let alpha = (235.0 * fade).round().clamp(0.0, 255.0) as u8;
    let mint = rgba_paint([42, 234, 185, alpha]);
    let mist = rgba_paint([203, 239, 235, alpha]);
    let blush_heart = rgba_paint([248, 168, 184, alpha]);

    match pose.micro_glyph {
        MicroGlyph::None => {}
        MicroGlyph::Question => {
            let qx = cx + half_w + 9.0;
            let qy = cy - half_h - 6.0 - 4.0 * fade;
            let mut pb = PathBuilder::new();
            pb.move_to(qx - 3.2, qy - 5.0);
            pb.quad_to(qx, qy - 9.0, qx + 3.4, qy - 5.0);
            pb.quad_to(qx + 3.4, qy - 1.5, qx, qy - 0.5);
            pb.line_to(qx, qy + 1.8);
            stroke_path(pixmap, pb.finish(), &mist, 2.1, transform);
            if let Some(dot) = circle_path(qx, qy + 4.8, 1.3) {
                pixmap.fill_path(&dot, &mint, FillRule::Winding, transform, None);
            }
        }
        MicroGlyph::Sparkles => {
            let rise = 10.0 * t;
            for (ox, oy, r, is_mint) in [
                (-half_w - 8.0, -half_h + 2.0, 4.6, true),
                (half_w + 9.0, -half_h - 3.0, 5.4, false),
                (half_w + 11.0, 6.0, 3.6, true),
                (-half_w - 10.0, 8.0, 3.2, false),
            ] {
                let p = if is_mint { &mint } else { &mist };
                if let Some(star) = build_diamond_spark(cx + ox, cy + oy - rise, r, r) {
                    pixmap.fill_path(&star, p, FillRule::Winding, transform, None);
                }
            }
        }
        MicroGlyph::Heart => {
            let hx = cx + half_w + 9.0;
            let hy = cy - half_h + 4.0 - 8.0 * t;
            let s = 4.2 * (0.75 + 0.35 * fade);
            let mut pb = PathBuilder::new();
            pb.move_to(hx, hy + s * 0.9);
            pb.cubic_to(
                hx - s * 1.4,
                hy - s * 0.2,
                hx - s * 0.9,
                hy - s * 1.3,
                hx,
                hy - s * 0.35,
            );
            pb.cubic_to(
                hx + s * 0.9,
                hy - s * 1.3,
                hx + s * 1.4,
                hy - s * 0.2,
                hx,
                hy + s * 0.9,
            );
            pb.close();
            if let Some(path) = pb.finish() {
                pixmap.fill_path(&path, &blush_heart, FillRule::Winding, transform, None);
            }
        }
        MicroGlyph::MusicNotes => {
            for (idx, (ox, base_oy, delay)) in
                [(half_w + 8.0, -2.0, 0.0_f32), (-half_w - 10.0, 4.0, 0.35)]
                    .iter()
                    .enumerate()
            {
                let lt = ((t - delay) / 0.65).clamp(0.0, 1.0);
                let lf = (lt * std::f32::consts::PI).sin();
                if lf <= 0.05 {
                    continue;
                }
                let nx = cx + ox + (lt * std::f32::consts::TAU).sin() * 2.5;
                let ny = cy - half_h + base_oy - lt * 16.0;
                let na = (230.0 * lf).round().clamp(0.0, 255.0) as u8;
                let p = if idx == 0 {
                    rgba_paint([42, 234, 185, na])
                } else {
                    rgba_paint([203, 239, 235, na])
                };
                if let Some(head) = circle_path(nx, ny + 4.0, 2.3) {
                    pixmap.fill_path(&head, &p, FillRule::Winding, transform, None);
                }
                draw_line(
                    pixmap,
                    nx + 2.0,
                    ny + 3.5,
                    nx + 2.0,
                    ny - 5.0,
                    1.7,
                    &p,
                    transform,
                );
                draw_line(
                    pixmap,
                    nx + 2.0,
                    ny - 5.0,
                    nx + 6.2,
                    ny - 3.4,
                    1.9,
                    &p,
                    transform,
                );
            }
        }
        MicroGlyph::SleepZ => {
            let zx = cx + half_w + 4.0;
            let zy = cy - half_h - 4.0 - 10.0 * t;
            draw_z_glyph(pixmap, zx, zy, 5.2, &mist, transform);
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

fn draw_cheek_blush(pixmap: &mut Pixmap, cx: f32, cy: f32, rgba: [u8; 4], transform: Transform) {
    let paint = rgba_paint(rgba);
    for side in [-1.0_f32, 1.0_f32] {
        let bx = cx + side * 12.5;
        draw_line(pixmap, bx - 2.6, cy, bx - 0.6, cy, 1.6, &paint, transform);
        draw_line(pixmap, bx + 0.6, cy, bx + 2.6, cy, 1.6, &paint, transform);
    }
}

fn rgba_paint(rgba: [u8; 4]) -> Paint<'static> {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]);
    paint
}

fn circle_path(cx: f32, cy: f32, r: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.push_circle(cx, cy, r);
    pb.finish()
}

fn stroke_ring(
    pixmap: &mut Pixmap,
    path: Path,
    paint: &Paint<'static>,
    width: f32,
    transform: Transform,
) {
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    pixmap.stroke_path(&path, paint, &stroke, transform, None);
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
