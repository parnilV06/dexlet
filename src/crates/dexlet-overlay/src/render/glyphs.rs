//! Procedural stroke-based vector glyph renderer (`tiny-skia`).
//!
//! Eliminates external `.ttf` assets and third-party font crates while keeping
//! wheel labels and onboarding text razor-sharp at any HiDPI scale factor.

use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Return the approximate width of `text` in logical pixels at `cap_height`.
pub fn measure_text_width(text: &str, cap_height: f32) -> f32 {
    let char_w = cap_height * 0.62;
    let gap = cap_height * 0.24;
    let count = text.chars().count();
    if count == 0 {
        0.0
    } else {
        count as f32 * char_w + (count - 1) as f32 * gap
    }
}

/// Draw `text` left-aligned at logical `(x, y)` (top-left of cap height).
#[allow(clippy::too_many_arguments)]
pub fn draw_text(
    pixmap: &mut Pixmap,
    text: &str,
    x: f32,
    y: f32,
    cap_height: f32,
    stroke_width: f32,
    color: [u8; 4],
    transform: Transform,
) {
    let char_w = cap_height * 0.62;
    let advance = char_w + cap_height * 0.24;
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(color[0], color[1], color[2], color[3]);
    let stroke = Stroke {
        width: stroke_width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };

    let mut pb = PathBuilder::new();
    for (i, raw_ch) in text.chars().enumerate() {
        let ch = raw_ch.to_ascii_uppercase();
        let gx = x + i as f32 * advance;
        append_glyph_strokes(&mut pb, ch, gx, y, char_w, cap_height);
    }

    if let Some(path) = pb.finish() {
        pixmap.stroke_path(&path, &paint, &stroke, transform, None);
    }
}

/// Draw `text` horizontally centered around `cx`.
#[allow(clippy::too_many_arguments)]
pub fn draw_text_centered(
    pixmap: &mut Pixmap,
    text: &str,
    cx: f32,
    y: f32,
    cap_height: f32,
    stroke_width: f32,
    color: [u8; 4],
    transform: Transform,
) {
    let w = measure_text_width(text, cap_height);
    draw_text(
        pixmap,
        text,
        cx - w * 0.5,
        y,
        cap_height,
        stroke_width,
        color,
        transform,
    );
}

fn seg(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, pts: &[(f32, f32)]) {
    if let Some((first, rest)) = pts.split_first() {
        pb.move_to(x + first.0 * w, y + first.1 * h);
        for &(px, py) in rest {
            pb.line_to(x + px * w, y + py * h);
        }
    }
}

fn append_glyph_strokes(pb: &mut PathBuilder, ch: char, x: f32, y: f32, w: f32, h: f32) {
    match ch {
        'A' => {
            seg(pb, x, y, w, h, &[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)]);
            seg(pb, x, y, w, h, &[(0.18, 0.62), (0.82, 0.62)]);
        }
        'B' => {
            seg(
                pb,
                x,
                y,
                w,
                h,
                &[
                    (0.0, 0.0),
                    (0.7, 0.0),
                    (0.95, 0.18),
                    (0.7, 0.48),
                    (0.0, 0.48),
                ],
            );
            seg(
                pb,
                x,
                y,
                w,
                h,
                &[
                    (0.7, 0.48),
                    (1.0, 0.72),
                    (0.75, 1.0),
                    (0.0, 1.0),
                    (0.0, 0.0),
                ],
            );
        }
        'C' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (1.0, 0.2),
                (0.65, 0.0),
                (0.25, 0.0),
                (0.0, 0.25),
                (0.0, 0.75),
                (0.25, 1.0),
                (0.65, 1.0),
                (1.0, 0.8),
            ],
        ),
        'D' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.0, 0.0),
                (0.6, 0.0),
                (1.0, 0.3),
                (1.0, 0.7),
                (0.6, 1.0),
                (0.0, 1.0),
                (0.0, 0.0),
            ],
        ),
        'E' => {
            seg(
                pb,
                x,
                y,
                w,
                h,
                &[(0.95, 0.0), (0.0, 0.0), (0.0, 1.0), (0.95, 1.0)],
            );
            seg(pb, x, y, w, h, &[(0.0, 0.5), (0.75, 0.5)]);
        }
        'F' => {
            seg(pb, x, y, w, h, &[(0.95, 0.0), (0.0, 0.0), (0.0, 1.0)]);
            seg(pb, x, y, w, h, &[(0.0, 0.5), (0.75, 0.5)]);
        }
        'G' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (1.0, 0.2),
                (0.65, 0.0),
                (0.25, 0.0),
                (0.0, 0.25),
                (0.0, 0.75),
                (0.25, 1.0),
                (0.85, 1.0),
                (1.0, 0.75),
                (1.0, 0.52),
                (0.52, 0.52),
            ],
        ),
        'H' => {
            seg(pb, x, y, w, h, &[(0.0, 0.0), (0.0, 1.0)]);
            seg(pb, x, y, w, h, &[(1.0, 0.0), (1.0, 1.0)]);
            seg(pb, x, y, w, h, &[(0.0, 0.5), (1.0, 0.5)]);
        }
        'I' => {
            seg(pb, x, y, w, h, &[(0.15, 0.0), (0.85, 0.0)]);
            seg(pb, x, y, w, h, &[(0.5, 0.0), (0.5, 1.0)]);
            seg(pb, x, y, w, h, &[(0.15, 1.0), (0.85, 1.0)]);
        }
        'J' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.9, 0.0),
                (0.9, 0.75),
                (0.65, 1.0),
                (0.25, 1.0),
                (0.0, 0.78),
            ],
        ),
        'K' => {
            seg(pb, x, y, w, h, &[(0.0, 0.0), (0.0, 1.0)]);
            seg(pb, x, y, w, h, &[(1.0, 0.0), (0.0, 0.55), (1.0, 1.0)]);
        }
        'L' => seg(pb, x, y, w, h, &[(0.0, 0.0), (0.0, 1.0), (0.95, 1.0)]),
        'M' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[(0.0, 1.0), (0.0, 0.0), (0.5, 0.55), (1.0, 0.0), (1.0, 1.0)],
        ),
        'N' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[(0.0, 1.0), (0.0, 0.0), (1.0, 1.0), (1.0, 0.0)],
        ),
        'O' | '0' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.25, 0.0),
                (0.75, 0.0),
                (1.0, 0.25),
                (1.0, 0.75),
                (0.75, 1.0),
                (0.25, 1.0),
                (0.0, 0.75),
                (0.0, 0.25),
                (0.25, 0.0),
            ],
        ),
        'P' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.0, 1.0),
                (0.0, 0.0),
                (0.75, 0.0),
                (1.0, 0.2),
                (1.0, 0.35),
                (0.75, 0.52),
                (0.0, 0.52),
            ],
        ),
        'Q' => {
            append_glyph_strokes(pb, 'O', x, y, w, h);
            seg(pb, x, y, w, h, &[(0.58, 0.68), (1.0, 1.05)]);
        }
        'R' => {
            append_glyph_strokes(pb, 'P', x, y, w, h);
            seg(pb, x, y, w, h, &[(0.55, 0.52), (1.0, 1.0)]);
        }
        'S' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.95, 0.16),
                (0.72, 0.0),
                (0.25, 0.0),
                (0.0, 0.2),
                (0.0, 0.36),
                (0.25, 0.5),
                (0.75, 0.5),
                (1.0, 0.66),
                (1.0, 0.82),
                (0.75, 1.0),
                (0.25, 1.0),
                (0.0, 0.84),
            ],
        ),
        'T' => {
            seg(pb, x, y, w, h, &[(0.0, 0.0), (1.0, 0.0)]);
            seg(pb, x, y, w, h, &[(0.5, 0.0), (0.5, 1.0)]);
        }
        'U' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.0, 0.0),
                (0.0, 0.78),
                (0.25, 1.0),
                (0.75, 1.0),
                (1.0, 0.78),
                (1.0, 0.0),
            ],
        ),
        'V' => seg(pb, x, y, w, h, &[(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)]),
        'W' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[(0.0, 0.0), (0.2, 1.0), (0.5, 0.45), (0.8, 1.0), (1.0, 0.0)],
        ),
        'X' => {
            seg(pb, x, y, w, h, &[(0.0, 0.0), (1.0, 1.0)]);
            seg(pb, x, y, w, h, &[(1.0, 0.0), (0.0, 1.0)]);
        }
        'Y' => {
            seg(pb, x, y, w, h, &[(0.0, 0.0), (0.5, 0.52), (1.0, 0.0)]);
            seg(pb, x, y, w, h, &[(0.5, 0.52), (0.5, 1.0)]);
        }
        'Z' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)],
        ),
        '1' => seg(pb, x, y, w, h, &[(0.2, 0.2), (0.5, 0.0), (0.5, 1.0)]),
        '2' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.0, 0.22),
                (0.3, 0.0),
                (0.75, 0.0),
                (1.0, 0.25),
                (0.0, 1.0),
                (1.0, 1.0),
            ],
        ),
        '3' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.0, 0.0),
                (0.85, 0.0),
                (1.0, 0.24),
                (0.5, 0.48),
                (1.0, 0.72),
                (0.8, 1.0),
                (0.0, 1.0),
            ],
        ),
        '4' => {
            seg(
                pb,
                x,
                y,
                w,
                h,
                &[(0.8, 1.0), (0.8, 0.0), (0.0, 0.65), (1.0, 0.65)],
            );
        }
        '5' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (1.0, 0.0),
                (0.0, 0.0),
                (0.0, 0.46),
                (0.78, 0.46),
                (1.0, 0.68),
                (0.8, 1.0),
                (0.0, 1.0),
            ],
        ),
        '6' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.85, 0.0),
                (0.2, 0.0),
                (0.0, 0.35),
                (0.0, 0.8),
                (0.25, 1.0),
                (0.8, 1.0),
                (1.0, 0.75),
                (0.78, 0.5),
                (0.0, 0.5),
            ],
        ),
        '7' => seg(pb, x, y, w, h, &[(0.0, 0.0), (1.0, 0.0), (0.3, 1.0)]),
        '8' => {
            append_glyph_strokes(pb, 'O', x, y, w, h);
            seg(pb, x, y, w, h, &[(0.05, 0.5), (0.95, 0.5)]);
        }
        '9' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[
                (0.0, 1.0),
                (0.75, 1.0),
                (1.0, 0.65),
                (1.0, 0.2),
                (0.75, 0.0),
                (0.2, 0.0),
                (0.0, 0.25),
                (0.25, 0.5),
                (1.0, 0.5),
            ],
        ),
        ':' => {
            seg(pb, x, y, w, h, &[(0.5, 0.28), (0.5, 0.33)]);
            seg(pb, x, y, w, h, &[(0.5, 0.74), (0.5, 0.79)]);
        }
        '-' => seg(pb, x, y, w, h, &[(0.1, 0.5), (0.9, 0.5)]),
        '_' => seg(pb, x, y, w, h, &[(0.0, 1.0), (1.0, 1.0)]),
        '.' => seg(pb, x, y, w, h, &[(0.5, 0.92), (0.5, 0.98)]),
        '!' => {
            seg(pb, x, y, w, h, &[(0.5, 0.0), (0.5, 0.68)]);
            seg(pb, x, y, w, h, &[(0.5, 0.92), (0.5, 0.98)]);
        }
        ' ' => {}
        _ => {}
    }
}
