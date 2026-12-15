//! Procedural renderer for the first-run `"Name your Dexlet:"` prompt card.

use dexlet_core::palette::{AURORA_MINT, ICE_MINT_MIST, MIDNIGHT_ABYSS, OCEANIC_SLATE};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::onboarding::OnboardingState;
use crate::render::glyphs;
use crate::render::mascot::build_rounded_rect;

/// Render the floating onboarding card centered above the mascot.
pub fn draw_onboarding_card(pixmap: &mut Pixmap, state: &OnboardingState, transform: Transform) {
    if !state.active {
        return;
    }

    let cx = 120.0;
    let cy = 88.0;
    let card_w = 196.0;
    let card_h = 74.0;

    // Outer card: Midnight Abyss fill + 1.5 logical px Aurora Mint border.
    if let Some(card) = build_rounded_rect(cx, cy, card_w, card_h, 10.0) {
        let mut fill = Paint {
            anti_alias: true,
            ..Default::default()
        };
        fill.set_color_rgba8(MIDNIGHT_ABYSS[0], MIDNIGHT_ABYSS[1], MIDNIGHT_ABYSS[2], 246);
        pixmap.fill_path(&card, &fill, FillRule::Winding, transform, None);

        let mut border = Paint {
            anti_alias: true,
            ..Default::default()
        };
        border.set_color_rgba8(
            AURORA_MINT[0],
            AURORA_MINT[1],
            AURORA_MINT[2],
            AURORA_MINT[3],
        );
        let stroke = Stroke {
            width: 1.5,
            ..Default::default()
        };
        pixmap.stroke_path(&card, &border, &stroke, transform, None);
    }

    // Header label.
    glyphs::draw_text_centered(
        pixmap,
        "NAME YOUR DEXLET:",
        cx,
        cy - 22.0,
        7.5,
        1.25,
        ICE_MINT_MIST,
        transform,
    );

    // Input box (#173247).
    let input_w = 172.0;
    let input_h = 26.0;
    let input_cy = cy + 12.0;
    if let Some(box_path) = build_rounded_rect(cx, input_cy, input_w, input_h, 5.0) {
        let mut fill = Paint {
            anti_alias: true,
            ..Default::default()
        };
        fill.set_color_rgba8(
            OCEANIC_SLATE[0],
            OCEANIC_SLATE[1],
            OCEANIC_SLATE[2],
            OCEANIC_SLATE[3],
        );
        pixmap.fill_path(&box_path, &fill, FillRule::Winding, transform, None);
    }

    // Show the last 16 chars if long so the active cursor stays inside the box.
    let display: String = if state.input.chars().count() > 16 {
        let skip = state.input.chars().count() - 16;
        state.input.chars().skip(skip).collect()
    } else {
        state.input.clone()
    };

    let cap_h = 8.0;
    let text_x = cx - input_w * 0.5 + 8.0;
    let text_y = input_cy - cap_h * 0.5;
    glyphs::draw_text(
        pixmap,
        &display,
        text_x,
        text_y,
        cap_h,
        1.3,
        ICE_MINT_MIST,
        transform,
    );

    if state.cursor_visible {
        let tw = glyphs::measure_text_width(&display, cap_h);
        let cursor_x = text_x + tw + (if display.is_empty() { 0.0 } else { 2.5 });
        if let Some(rect) = Rect::from_xywh(cursor_x, text_y - 1.5, 1.8, cap_h + 3.0) {
            let path = PathBuilder::from_rect(rect);
            let mut paint = Paint {
                anti_alias: false,
                ..Default::default()
            };
            paint.set_color_rgba8(
                AURORA_MINT[0],
                AURORA_MINT[1],
                AURORA_MINT[2],
                AURORA_MINT[3],
            );
            pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
        }
    }
}
