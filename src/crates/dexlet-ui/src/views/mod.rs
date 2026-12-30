//! Compact popover views for all six Dexlet tabs.

pub mod focus;
pub mod notes;
pub mod reminders;
pub mod settings;
pub mod stats;
pub mod tasks;

use cpui::{Font, LineCap, Path, Sizing, StrokeStyle, Style, Ui};

use crate::theme::{MINT, MIST, ROW_TINT, SLATE_TEXT, TRACK};

/// Height available to each tab's content inside the 368 × 528 glass panel.
pub const CONTENT_HEIGHT: f32 = 398.0;

/// Quiet glass row style: a flat tonal fill, never a nested bordered card.
pub fn row_style() -> Style {
    Style::row()
        .w_fill()
        .px(10)
        .py(8)
        .gap(8)
        .items_center()
        .rounded(11)
        .bg(ROW_TINT)
}

/// Small uppercase-ish section label (kept sentence case, calm slate).
pub fn section_label(ui: &mut Ui<'_>, text: &str) {
    ui.text(text).text_sm().text_color(SLATE_TEXT);
}

/// Circular arc gauge with a big centered label and optional caption.
///
/// Drawn with `cpui`'s vector canvas for crisp antialiased arcs.
pub fn ring_gauge(
    ui: &mut Ui<'_>,
    diameter: f32,
    stroke: f32,
    progress: f32,
    label: &str,
    caption: Option<&str>,
) {
    let progress = progress.clamp(0.0, 1.0);
    let label = label.to_owned();
    let caption = caption.map(str::to_owned);
    ui.canvas(diameter, diameter)
        .pointer_events_none()
        .aria_label(label.clone())
        .paint(move |paint| {
            let (w, h) = paint.size();
            let center = (w * 0.5, h * 0.5);
            let radius = ((w.min(h) - stroke) * 0.5 - 1.5).max(1.0);

            paint.circle(center, radius, stroke, TRACK);

            if progress > 0.002 {
                let start = -std::f32::consts::FRAC_PI_2;
                let sweep = if progress >= 0.999 {
                    std::f32::consts::TAU - 0.02
                } else {
                    std::f32::consts::TAU * progress
                };
                let mut path = Path::new();
                path.arc(center, radius, start, start + sweep);
                paint.stroke_path(
                    &path,
                    StrokeStyle::new(stroke).cap(LineCap::Round),
                    paint.theme().accent,
                );
            }

            let main_size = if diameter >= 140.0 { 30.0 } else { 19.0 };
            let font = Font::ui(main_size).bold();
            let tw = paint.measure(font, &label);
            let label_y = if caption.is_some() {
                (h - main_size) * 0.5 - 7.0
            } else {
                (h - main_size) * 0.5 - 1.0
            };
            paint.text(font, ((w - tw) * 0.5, label_y), &label, MIST);

            if let Some(cap) = caption {
                let cap_font = Font::ui(10.5);
                let cw = paint.measure(cap_font, &cap);
                paint.text(
                    cap_font,
                    ((w - cw) * 0.5, label_y + main_size + 2.0),
                    &cap,
                    paint.theme().muted_foreground,
                );
            }
        });
}

/// Slim rounded capsule progress bar (6 px tall) used for app usage.
pub fn slim_bar(ui: &mut Ui<'_>, ratio: f32) {
    let ratio = ratio.clamp(0.0, 1.0);
    ui.canvas(Sizing::FILL, 6)
        .pointer_events_none()
        .rounded(3.0)
        .paint(move |p| {
            let (w, h) = p.size();
            p.rounded(cpui::Rect::new(0.0, 0.0, w, h), h * 0.5, TRACK);
            if ratio > 0.002 {
                let fill_w = (w * ratio).max(h);
                p.rounded(cpui::Rect::new(0.0, 0.0, fill_w.min(w), h), h * 0.5, MINT);
            }
        });
}

/// Soft pulsing-free status dot drawn as a small filled circle canvas.
pub fn status_dot(ui: &mut Ui<'_>, color: cpui::Color) {
    ui.canvas(8, 8).pointer_events_none().paint(move |p| {
        p.rounded(cpui::Rect::new(0.0, 0.0, 8.0, 8.0), 4.0, color);
    });
}

/// Tinted status dot (kept simple: color itself carries the tint).
pub fn dot(ui: &mut Ui<'_>, color: cpui::Color) {
    status_dot(ui, color);
}
