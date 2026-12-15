//! Procedural renderer for the 6-segment Aurora radial action wheel.

use std::f32::consts::{FRAC_PI_2, TAU};

use dexlet_core::palette::{AURORA_MINT, ICE_MINT_MIST, MIDNIGHT_ABYSS, OCEANIC_SLATE};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

use crate::radial_wheel::{
    RadialWheelState, WheelAction, WHEEL_CENTER_X, WHEEL_CENTER_Y, WHEEL_INNER_RADIUS,
    WHEEL_OUTER_RADIUS,
};
use crate::render::glyphs;

/// Rasterize the open 6-segment radial action wheel onto `pixmap`.
pub fn draw_radial_wheel(pixmap: &mut Pixmap, state: &RadialWheelState, transform: Transform) {
    if !state.is_open {
        return;
    }

    let step = TAU / 6.0;
    for (i, action) in WheelAction::ALL.into_iter().enumerate() {
        let start = -FRAC_PI_2 + i as f32 * step;
        let end = start + step;
        let is_hovered = state.hovered == Some(action);

        if let Some(wedge) = build_wedge_path(
            WHEEL_CENTER_X,
            WHEEL_CENTER_Y,
            WHEEL_INNER_RADIUS,
            WHEEL_OUTER_RADIUS,
            start,
            end,
        ) {
            let mut fill = Paint {
                anti_alias: true,
                ..Default::default()
            };
            fill.set_color_rgba8(OCEANIC_SLATE[0], OCEANIC_SLATE[1], OCEANIC_SLATE[2], 242);
            pixmap.fill_path(&wedge, &fill, FillRule::Winding, transform, None);

            let mut border = Paint {
                anti_alias: true,
                ..Default::default()
            };
            let bc = if is_hovered {
                AURORA_MINT
            } else {
                MIDNIGHT_ABYSS
            };
            border.set_color_rgba8(bc[0], bc[1], bc[2], bc[3]);
            let stroke = Stroke {
                width: if is_hovered { 2.2 } else { 1.5 },
                line_join: LineJoin::Round,
                ..Default::default()
            };
            pixmap.stroke_path(&wedge, &border, &stroke, transform, None);
        }

        let mid = (start + end) * 0.5;
        let icon_r = (WHEEL_INNER_RADIUS + WHEEL_OUTER_RADIUS) * 0.5 - 3.0;
        let ix = WHEEL_CENTER_X + icon_r * mid.cos();
        let iy = WHEEL_CENTER_Y + icon_r * mid.sin();
        let fg = if is_hovered {
            AURORA_MINT
        } else {
            ICE_MINT_MIST
        };

        draw_action_icon(pixmap, action, ix, iy - 4.0, fg, transform);
        glyphs::draw_text_centered(
            pixmap,
            action.label(),
            ix,
            iy + 6.5,
            5.2,
            1.0,
            fg,
            transform,
        );
    }
}

fn build_wedge_path(cx: f32, cy: f32, r_in: f32, r_out: f32, start: f32, end: f32) -> Option<Path> {
    let steps = 16usize;
    let mut pb = PathBuilder::new();

    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let a = start + (end - start) * t;
        let x = cx + r_out * a.cos();
        let y = cy + r_out * a.sin();
        if s == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }

    for s in (0..=steps).rev() {
        let t = s as f32 / steps as f32;
        let a = start + (end - start) * t;
        let x = cx + r_in * a.cos();
        let y = cy + r_in * a.sin();
        pb.line_to(x, y);
    }

    pb.close();
    pb.finish()
}

fn draw_action_icon(
    pixmap: &mut Pixmap,
    action: WheelAction,
    cx: f32,
    cy: f32,
    color: [u8; 4],
    transform: Transform,
) {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(color[0], color[1], color[2], color[3]);
    let stroke = Stroke {
        width: 1.4,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    let mut pb = PathBuilder::new();

    match action {
        WheelAction::Focus => {
            // Simple clock icon.
            let r = 5.5;
            for s in 0..=12 {
                let a = s as f32 / 12.0 * TAU;
                let (x, y) = (cx + r * a.cos(), cy + r * a.sin());
                if s == 0 {
                    pb.move_to(x, y);
                } else {
                    pb.line_to(x, y);
                }
            }
            pb.move_to(cx, cy - 3.2);
            pb.line_to(cx, cy);
            pb.line_to(cx + 2.5, cy + 1.5);
        }
        WheelAction::Tasks => {
            // Checkmark icon.
            pb.move_to(cx - 4.8, cy + 0.2);
            pb.line_to(cx - 1.2, cy + 3.8);
            pb.line_to(cx + 5.0, cy - 3.4);
        }
        WheelAction::Notes => {
            // Three stacked lines.
            pb.move_to(cx - 4.8, cy - 3.5);
            pb.line_to(cx + 4.8, cy - 3.5);
            pb.move_to(cx - 4.8, cy);
            pb.line_to(cx + 4.8, cy);
            pb.move_to(cx - 4.8, cy + 3.5);
            pb.line_to(cx + 1.8, cy + 3.5);
        }
        WheelAction::Reminders => {
            // Minimal bell silhouette.
            pb.move_to(cx - 4.5, cy + 2.8);
            pb.line_to(cx + 4.5, cy + 2.8);
            pb.move_to(cx - 3.5, cy + 2.5);
            pb.quad_to(cx - 3.5, cy - 4.5, cx, cy - 4.5);
            pb.quad_to(cx + 3.5, cy - 4.5, cx + 3.5, cy + 2.5);
            pb.move_to(cx - 1.0, cy + 4.8);
            pb.line_to(cx + 1.0, cy + 4.8);
        }
        WheelAction::Stats => {
            // Three bar-chart columns.
            pb.move_to(cx - 4.0, cy + 4.2);
            pb.line_to(cx - 4.0, cy - 0.5);
            pb.move_to(cx, cy + 4.2);
            pb.line_to(cx, cy - 4.5);
            pb.move_to(cx + 4.0, cy + 4.2);
            pb.line_to(cx + 4.0, cy - 2.0);
        }
        WheelAction::Sleep => {
            // Crescent moon.
            pb.move_to(cx + 1.5, cy - 4.8);
            pb.quad_to(cx - 5.5, cy, cx + 1.5, cy + 4.8);
            pb.quad_to(cx - 1.8, cy, cx + 1.5, cy - 4.8);
        }
    }

    if let Some(path) = pb.finish() {
        pixmap.stroke_path(&path, &paint, &stroke, transform, None);
    }
}
