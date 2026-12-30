//! Quiet Dark Glass reminder toast pill drawn above/below the mascot. Text is
//! rasterized from real system fonts via `render::text` (zero stroke glyphs).

use dexlet_core::palette::{ICE_MINT_MIST, MIDNIGHT_ABYSS};
use dexlet_core::ReminderKind;
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

use crate::render::mascot::{build_rounded_rect, solid_paint};
use crate::render::text::TextEngine;
use crate::toast::ToastAction;

/// Logical toast card width/height and canvas bounds.
pub const TOAST_W: f32 = 236.0;
pub const TOAST_H: f32 = 56.0;
pub const TOAST_X: f32 = 2.0;
pub const TOAST_Y_ABOVE: f32 = 80.0;
pub const TOAST_Y_BELOW: f32 = 222.0;
/// Overlay canvas height while a toast is visible (base height is 240).
pub const TOAST_CANVAS_LOGICAL_H: f32 = 280.0;

const BUTTON_H: f32 = 22.0;
const DISMISS_W: f32 = 20.0;
const SNOOZE_W: f32 = 30.0;
const DONE_W: f32 = 34.0;
const BUTTON_GAP: f32 = 3.0;

/// Which side of the mascot the toast sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPlacement {
    #[default]
    Above,
    Below,
}

/// Render-facing snapshot of the active toast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastVisual {
    pub title: String,
    pub subtitle: String,
    pub kind: ReminderKind,
    pub queued: u32,
    pub placement: ToastPlacement,
}

/// Card rectangle `(x, y, w, h)` in logical overlay coordinates.
pub fn toast_rect(placement: ToastPlacement) -> (f32, f32, f32, f32) {
    let y = match placement {
        ToastPlacement::Above => TOAST_Y_ABOVE,
        ToastPlacement::Below => TOAST_Y_BELOW,
    };
    (TOAST_X, y, TOAST_W, TOAST_H)
}

/// Button rectangles `(action, x, y, w, h)` in logical coordinates.
pub fn toast_button_rects(placement: ToastPlacement) -> [(ToastAction, f32, f32, f32, f32); 3] {
    let (cx, cy, cw, _) = toast_rect(placement);
    let y = cy + (TOAST_H - BUTTON_H) * 0.5;
    let dismiss_x = cx + cw - 8.0 - DISMISS_W;
    let snooze_x = dismiss_x - BUTTON_GAP - SNOOZE_W;
    let done_x = snooze_x - BUTTON_GAP - DONE_W;
    [
        (ToastAction::Done, done_x, y, DONE_W, BUTTON_H),
        (ToastAction::Snooze, snooze_x, y, SNOOZE_W, BUTTON_H),
        (ToastAction::Dismiss, dismiss_x, y, DISMISS_W, BUTTON_H),
    ]
}

/// Returns `true` when logical `(lx, ly)` lies anywhere on the toast card.
pub fn contains(placement: ToastPlacement, lx: f64, ly: f64) -> bool {
    let (x, y, w, h) = toast_rect(placement);
    lx >= f64::from(x) && lx <= f64::from(x + w) && ly >= f64::from(y) && ly <= f64::from(y + h)
}

/// Resolve which toast button (if any) logical `(lx, ly)` hits.
pub fn hit_action(placement: ToastPlacement, lx: f64, ly: f64) -> Option<ToastAction> {
    for (action, x, y, w, h) in toast_button_rects(placement) {
        if lx >= f64::from(x)
            && lx <= f64::from(x + w)
            && ly >= f64::from(y)
            && ly <= f64::from(y + h)
        {
            return Some(action);
        }
    }
    None
}

/// Draw the active toast pill into `pixmap`.
pub fn draw_toast(
    pixmap: &mut Pixmap,
    visual: &ToastVisual,
    text: &TextEngine,
    scale: f32,
    transform: Transform,
) {
    let (x, y, w, h) = toast_rect(visual.placement);
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let (accent, badge_bg) = match visual.kind {
        ReminderKind::Water => ([79, 227, 208, 255], [79, 227, 208, 46]),
        ReminderKind::Break => ([244, 228, 184, 255], [244, 228, 184, 44]),
        ReminderKind::General => ([42, 234, 185, 255], [42, 234, 185, 40]),
    };

    // Soft shadow under the card.
    if let Some(shadow) = build_rounded_rect(cx, cy + 2.0, w, h, 16.0) {
        pixmap.fill_path(
            &shadow,
            &solid_paint([0, 0, 0, 70]),
            FillRule::Winding,
            transform,
            None,
        );
    }

    // Deep midnight glass (#0A1622 at ~95 %) with a single specular rim.
    if let Some(card) = build_rounded_rect(cx, cy, w, h, 16.0) {
        pixmap.fill_path(
            &card,
            &solid_paint([10, 22, 34, 243]),
            FillRule::Winding,
            transform,
            None,
        );
        let mut rim = Paint {
            anti_alias: true,
            ..Default::default()
        };
        rim.set_color_rgba8(203, 239, 235, 36);
        let stroke = Stroke {
            width: 1.0,
            ..Default::default()
        };
        pixmap.stroke_path(&card, &rim, &stroke, transform, None);
    }
    // Subtle top sheen.
    if let Some(sheen) = build_rounded_rect(cx, y + 7.0, w - 20.0, 1.0, 0.5) {
        pixmap.fill_path(
            &sheen,
            &solid_paint([255, 255, 255, 16]),
            FillRule::Winding,
            transform,
            None,
        );
    }

    // Icon badge.
    let badge_cx = x + 22.0;
    let badge_cy = cy;
    if let Some(circle) = circle_path(badge_cx, badge_cy, 11.0) {
        pixmap.fill_path(
            &circle,
            &solid_paint(badge_bg),
            FillRule::Winding,
            transform,
            None,
        );
        let mut rim = Paint {
            anti_alias: true,
            ..Default::default()
        };
        rim.set_color_rgba8(accent[0], accent[1], accent[2], 90);
        let stroke = Stroke {
            width: 1.0,
            ..Default::default()
        };
        pixmap.stroke_path(&circle, &rim, &stroke, transform, None);
    }
    draw_kind_icon(pixmap, visual.kind, badge_cx, badge_cy, accent, transform);

    // Buttons layout.
    let rects = toast_button_rects(visual.placement);
    let text_x = x + 38.0;
    let done_left = rects[0].1;
    let text_w = (done_left - 6.0 - text_x).max(24.0);

    let title = text.truncate(&visual.title, text_w, 12.5, true);
    let subtitle = text.truncate(&visual.subtitle, text_w, 10.0, false);
    text.draw(
        pixmap,
        &title,
        text_x,
        y + 24.0,
        12.5,
        ICE_MINT_MIST,
        true,
        scale,
    );
    if !visual.subtitle.trim().is_empty() {
        text.draw(
            pixmap,
            &subtitle,
            text_x,
            y + 41.0,
            10.0,
            [142, 163, 176, 255],
            false,
            scale,
        );
    }

    // Buttons: Done, +5m, dismiss X.
    for (action, bx, by, bw, bh) in rects {
        let bcx = bx + bw * 0.5;
        let bcy = by + bh * 0.5;
        if let Some(bg) = build_rounded_rect(bcx, bcy, bw, bh, 8.0) {
            let fill = match action {
                ToastAction::Done => [accent[0], accent[1], accent[2], 34],
                _ => [255, 255, 255, 14],
            };
            pixmap.fill_path(&bg, &solid_paint(fill), FillRule::Winding, transform, None);
            if action == ToastAction::Done {
                let mut rim = Paint {
                    anti_alias: true,
                    ..Default::default()
                };
                rim.set_color_rgba8(accent[0], accent[1], accent[2], 120);
                let stroke = Stroke {
                    width: 1.0,
                    ..Default::default()
                };
                pixmap.stroke_path(&bg, &rim, &stroke, transform, None);
            }
        }
        match action {
            ToastAction::Done => {
                let label = "Done";
                let tw = text.measure(label, 10.0, true);
                text.draw(
                    pixmap,
                    label,
                    bcx - tw * 0.5,
                    bcy + 3.6,
                    10.0,
                    ICE_MINT_MIST,
                    true,
                    scale,
                );
            }
            ToastAction::Snooze => {
                let label = "+5m";
                let tw = text.measure(label, 10.0, false);
                text.draw(
                    pixmap,
                    label,
                    bcx - tw * 0.5,
                    bcy + 3.6,
                    10.0,
                    [203, 224, 226, 255],
                    false,
                    scale,
                );
            }
            ToastAction::Dismiss => {
                draw_x_icon(pixmap, bcx, bcy, 3.6, transform);
            }
        }
    }

    // Subtle queued badge `+N` on the top-right corner of the card.
    if visual.queued > 0 {
        let label = format!("+{}", visual.queued);
        let badge_w = 22.0;
        let badge_h = 14.0;
        let bx = x + w - badge_w - 4.0;
        let by = y - badge_h * 0.5;
        if let Some(bg) = build_rounded_rect(
            bx + badge_w * 0.5,
            by + badge_h * 0.5,
            badge_w,
            badge_h,
            7.0,
        ) {
            pixmap.fill_path(
                &bg,
                &solid_paint([42, 234, 185, 240]),
                FillRule::Winding,
                transform,
                None,
            );
        }
        let tw = text.measure(&label, 9.0, true);
        text.draw(
            pixmap,
            &label,
            bx + (badge_w - tw) * 0.5,
            by + badge_h * 0.5 + 3.2,
            9.0,
            MIDNIGHT_ABYSS,
            true,
            scale,
        );
    }
}

fn draw_kind_icon(
    pixmap: &mut Pixmap,
    kind: ReminderKind,
    cx: f32,
    cy: f32,
    accent: [u8; 4],
    transform: Transform,
) {
    let paint = solid_paint(accent);
    match kind {
        ReminderKind::Water => {
            // Water droplet.
            let mut pb = PathBuilder::new();
            pb.move_to(cx, cy - 6.0);
            pb.quad_to(cx + 5.2, cy + 0.5, cx, cy + 5.2);
            pb.quad_to(cx - 5.2, cy + 0.5, cx, cy - 6.0);
            pb.close();
            if let Some(drop) = pb.finish() {
                pixmap.fill_path(&drop, &paint, FillRule::Winding, transform, None);
            }
            if let Some(hl) = build_rounded_rect(cx - 1.4, cy + 0.4, 1.6, 2.6, 0.8) {
                pixmap.fill_path(
                    &hl,
                    &solid_paint([230, 255, 250, 190]),
                    FillRule::Winding,
                    transform,
                    None,
                );
            }
        }
        ReminderKind::Break => {
            // Steamy mug.
            if let Some(cup) = build_rounded_rect(cx - 0.5, cy + 2.2, 9.0, 7.6, 2.2) {
                pixmap.fill_path(&cup, &paint, FillRule::Winding, transform, None);
            }
            let mut handle = PathBuilder::new();
            handle.move_to(cx + 4.2, cy + 0.8);
            handle.quad_to(cx + 8.4, cy + 1.0, cx + 8.0, cy + 3.8);
            handle.quad_to(cx + 7.8, cy + 5.6, cx + 4.4, cy + 5.2);
            stroke(pixmap, handle.finish(), &paint, 1.5, transform);
            for i in 0..2 {
                let sx = cx - 2.6 + i as f32 * 4.2;
                let mut steam = PathBuilder::new();
                steam.move_to(sx, cy - 1.8);
                steam.quad_to(sx + 1.8, cy - 3.2, sx, cy - 4.6);
                steam.quad_to(sx - 1.6, cy - 5.8, sx + 0.4, cy - 7.0);
                stroke(
                    pixmap,
                    steam.finish(),
                    &solid_paint([230, 255, 250, 170]),
                    1.1,
                    transform,
                );
            }
        }
        ReminderKind::General => {
            // Bell.
            let mut pb = PathBuilder::new();
            pb.move_to(cx, cy - 6.2);
            pb.quad_to(cx + 5.0, cy - 5.6, cx + 4.6, cy + 0.2);
            pb.quad_to(cx + 5.2, cy + 3.6, cx + 6.4, cy + 4.6);
            pb.line_to(cx - 6.4, cy + 4.6);
            pb.quad_to(cx - 5.2, cy + 3.6, cx - 4.6, cy + 0.2);
            pb.quad_to(cx - 5.0, cy - 5.6, cx, cy - 6.2);
            pb.close();
            if let Some(bell) = pb.finish() {
                pixmap.fill_path(&bell, &paint, FillRule::Winding, transform, None);
            }
            if let Some(clapper) = circle_path(cx, cy + 6.0, 1.7) {
                pixmap.fill_path(&clapper, &paint, FillRule::Winding, transform, None);
            }
        }
    }
}

fn draw_x_icon(pixmap: &mut Pixmap, cx: f32, cy: f32, r: f32, transform: Transform) {
    let paint = solid_paint([203, 224, 226, 220]);
    let mut p1 = PathBuilder::new();
    p1.move_to(cx - r, cy - r);
    p1.line_to(cx + r, cy + r);
    stroke(pixmap, p1.finish(), &paint, 1.6, transform);
    let mut p2 = PathBuilder::new();
    p2.move_to(cx + r, cy - r);
    p2.line_to(cx - r, cy + r);
    stroke(pixmap, p2.finish(), &paint, 1.6, transform);
}

fn stroke(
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

fn circle_path(cx: f32, cy: f32, r: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.push_circle(cx, cy, r);
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_rects_stay_inside_card_and_do_not_overlap() {
        for placement in [ToastPlacement::Above, ToastPlacement::Below] {
            let (cx, cy, cw, ch) = toast_rect(placement);
            let rects = toast_button_rects(placement);
            let mut prev_right = f32::MIN;
            for (_, bx, by, bw, bh) in rects {
                assert!(bx >= cx && bx + bw <= cx + cw);
                assert!(by >= cy && by + bh <= cy + ch);
                assert!(bx >= prev_right, "buttons must not overlap");
                prev_right = bx + bw;
            }
        }
    }

    #[test]
    fn hit_action_distinguishes_buttons_and_card_body() {
        let p = ToastPlacement::Above;
        for (action, x, y, w, h) in toast_button_rects(p) {
            assert_eq!(
                hit_action(p, f64::from(x + w * 0.5), f64::from(y + h * 0.5)),
                Some(action)
            );
        }
        let (cx, cy, _, _) = toast_rect(p);
        assert_eq!(
            hit_action(p, f64::from(cx + 20.0), f64::from(cy + 20.0)),
            None
        );
        assert!(contains(p, f64::from(cx + 20.0), f64::from(cy + 20.0)));
        assert!(!contains(p, 120.0, 200.0));
    }

    #[test]
    fn toast_renders_card_glass_at_1x_and_1_5x_with_text() {
        let text = TextEngine::load_system();
        for scale in [1.0_f32, 1.5_f32] {
            let w = (240.0 * scale).round() as u32;
            let h = (TOAST_CANVAS_LOGICAL_H * scale).round() as u32;
            let mut pixmap = Pixmap::new(w, h).unwrap();
            pixmap.fill(tiny_skia::Color::TRANSPARENT);
            let visual = ToastVisual {
                title: "Drink water".to_owned(),
                subtitle: "Every 1 hr".to_owned(),
                kind: ReminderKind::Water,
                queued: 1,
                placement: ToastPlacement::Above,
            };
            draw_toast(
                &mut pixmap,
                &visual,
                &text,
                scale,
                Transform::from_scale(scale, scale),
            );
            let (cx, cy, cw, ch) = toast_rect(ToastPlacement::Above);
            let mid_x = ((cx + cw * 0.5) * scale) as u32;
            let mid_y = ((cy + ch - 6.0) * scale) as u32;
            let p = pixmap.pixel(mid_x, mid_y).unwrap();
            assert!(p.alpha() > 220, "glass card must be nearly opaque");
            assert!(p.red() < 40 && p.blue() < 60, "deep midnight glass");
            // Containers outside the card remain transparent (click-through).
            let corner = pixmap.pixel(1, 1).unwrap();
            assert_eq!(corner.alpha(), 0);
            if text.available() {
                let light = pixmap
                    .pixels()
                    .iter()
                    .filter(|p| p.alpha() > 80 && p.red() > 150 && p.green() > 180)
                    .count();
                assert!(light > 20, "expected crisp light text pixels at {scale}x");
            }
        }
    }
}
