//! Zero-GPU `tiny-skia` drawing primitives, vector glyphs, and `softbuffer` blitter.

use dexlet_core::DashboardTab;
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

use crate::input::wrap_text;

/// Interactive actions bound to rendered hit-boxes on the dashboard canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    SelectTab(DashboardTab),
    StatsToday,
    StatsSevenDays,
    FocusStart,
    FocusPauseResume,
    FocusSkip,
    FocusReset,
    // Tasks
    TaskFocusInput,
    TaskAdd,
    TaskFilter(u8),
    TaskToggle(i64),
    TaskMoveUp(i64),
    TaskMoveDown(i64),
    TaskDelete(i64),
    // Notes
    NoteNew,
    NoteSelect(i64),
    NoteDelete,
    NoteFocusTitle,
    NoteFocusBody,
    // Reminders
    ReminderFocusTitle,
    ReminderPreset(u8),
    ReminderRepeat(u8),
    ReminderAdd,
    ReminderToggle(i64),
    ReminderDelete(i64),
    // Settings
    SettingsFocusPetName,
    SettingsSavePetName,
    SettingsToggleFullscreen,
    SettingsIdleThreshold(u64),
    SettingsPomodoroPreset(u8),
    SettingsBreakNudge(u64),
    SettingsToggleAutostart,
}

/// Logical hit-box registered during a frame render pass.
#[derive(Debug, Clone, Copy)]
pub struct HitRect {
    pub action: UiAction,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl HitRect {
    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

/// Canvas wrapper carrying the current `tiny-skia` pixmap, DPI transform, and hit list.
pub struct UiCanvas<'a> {
    pub pixmap: &'a mut Pixmap,
    pub transform: Transform,
    pub hits: Vec<HitRect>,
}

impl<'a> UiCanvas<'a> {
    pub fn new(pixmap: &'a mut Pixmap, scale_factor: f64) -> Self {
        let s = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor as f32
        } else {
            1.0
        };
        Self {
            pixmap,
            transform: Transform::from_scale(s, s),
            hits: Vec::new(),
        }
    }

    pub fn fill_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: [u8; 4]) {
        if let Some(path) = rounded_rect_path(x, y, w, h, r) {
            let paint = solid_paint(color);
            self.pixmap
                .fill_path(&path, &paint, FillRule::Winding, self.transform, None);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        width: f32,
        color: [u8; 4],
    ) {
        if let Some(path) = rounded_rect_path(x, y, w, h, r) {
            let paint = solid_paint(color);
            let stroke = Stroke {
                width,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            self.pixmap
                .stroke_path(&path, &paint, &stroke, self.transform, None);
        }
    }

    pub fn draw_card(&mut self, x: f32, y: f32, w: f32, h: f32, fill: [u8; 4], border: [u8; 4]) {
        self.fill_rounded_rect(x, y, w, h, 8.0, fill);
        self.stroke_rounded_rect(x, y, w, h, 8.0, 1.0, border);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_button(
        &mut self,
        action: UiAction,
        label: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bg: [u8; 4],
        fg: [u8; 4],
        border: [u8; 4],
    ) {
        self.fill_rounded_rect(x, y, w, h, 6.0, bg);
        self.stroke_rounded_rect(x, y, w, h, 6.0, 1.0, border);
        self.draw_text_centered(label, x + w * 0.5, y + (h - 9.0) * 0.5, 9.0, 1.35, fg);
        self.hits.push(HitRect { action, x, y, w, h });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_progress_bar(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        ratio: f32,
        track: [u8; 4],
        fill: [u8; 4],
    ) {
        let r = h * 0.5;
        self.fill_rounded_rect(x, y, w, h, r, track);
        let fill_w = (w * ratio.clamp(0.0, 1.0)).max(0.0);
        if fill_w >= 2.0 {
            self.fill_rounded_rect(x, y, fill_w, h, r, fill);
        }
    }

    pub fn draw_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        cap_height: f32,
        stroke_width: f32,
        color: [u8; 4],
    ) {
        let char_w = cap_height * 0.60;
        let advance = char_w + cap_height * 0.24;
        let paint = solid_paint(color);
        let stroke = Stroke {
            width: stroke_width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };

        let mut pb = PathBuilder::new();
        for (i, raw_ch) in text.chars().enumerate() {
            let ch = raw_ch.to_ascii_uppercase();
            append_glyph(&mut pb, ch, x + i as f32 * advance, y, char_w, cap_height);
        }
        if let Some(path) = pb.finish() {
            self.pixmap
                .stroke_path(&path, &paint, &stroke, self.transform, None);
        }
    }

    pub fn draw_text_centered(
        &mut self,
        text: &str,
        cx: f32,
        y: f32,
        cap_height: f32,
        stroke_width: f32,
        color: [u8; 4],
    ) {
        let w = measure_text(text, cap_height);
        self.draw_text(text, cx - w * 0.5, y, cap_height, stroke_width, color);
    }

    pub fn draw_text_right(
        &mut self,
        text: &str,
        right_x: f32,
        y: f32,
        cap_height: f32,
        stroke_width: f32,
        color: [u8; 4],
    ) {
        let w = measure_text(text, cap_height);
        self.draw_text(text, right_x - w, y, cap_height, stroke_width, color);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_wrapped_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        cap_height: f32,
        line_height: f32,
        stroke_width: f32,
        max_chars: usize,
        max_lines: usize,
        color: [u8; 4],
    ) {
        for (i, line) in wrap_text(text, max_chars)
            .into_iter()
            .take(max_lines)
            .enumerate()
        {
            self.draw_text(
                &line,
                x,
                y + i as f32 * line_height,
                cap_height,
                stroke_width,
                color,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_input_box(
        &mut self,
        action: UiAction,
        text: &str,
        placeholder: &str,
        focused: bool,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bg: [u8; 4],
        fg: [u8; 4],
        muted: [u8; 4],
        border: [u8; 4],
        accent: [u8; 4],
    ) {
        let stroke_color = if focused { accent } else { border };
        self.fill_rounded_rect(x, y, w, h, 6.0, bg);
        self.stroke_rounded_rect(
            x,
            y,
            w,
            h,
            6.0,
            if focused { 1.5 } else { 1.0 },
            stroke_color,
        );

        let cap_h = 8.5;
        let max_visible = ((w - 22.0) / (cap_h * 0.84)).floor().max(4.0) as usize;
        let shown: String = if text.is_empty() {
            placeholder.to_owned()
        } else if text.chars().count() > max_visible {
            let skip = text.chars().count() - max_visible;
            text.chars().skip(skip).collect()
        } else {
            text.to_owned()
        };
        let color = if text.is_empty() { muted } else { fg };
        let ty = y + (h - cap_h) * 0.5;
        self.draw_text(&shown, x + 10.0, ty, cap_h, 1.25, color);
        if focused {
            let tw = if text.is_empty() {
                0.0
            } else {
                measure_text(&shown, cap_h) + 2.0
            };
            self.fill_rounded_rect(x + 10.0 + tw, ty - 1.5, 2.0, cap_h + 3.0, 0.5, accent);
        }
        self.hits.push(HitRect { action, x, y, w, h });
    }
}

pub fn measure_text(text: &str, cap_height: f32) -> f32 {
    let char_w = cap_height * 0.60;
    let gap = cap_height * 0.24;
    let count = text.chars().count();
    if count == 0 {
        0.0
    } else {
        count as f32 * char_w + (count - 1) as f32 * gap
    }
}

/// Blit premultiplied RGBA pixels from `pixmap` into a `softbuffer` `0xAARRGGBB` buffer.
pub fn blit_pixmap_to_buffer(pixmap: &Pixmap, buffer: &mut [u32]) {
    for (dst, src) in buffer.iter_mut().zip(pixmap.pixels().iter()) {
        *dst = (u32::from(src.alpha()) << 24)
            | (u32::from(src.red()) << 16)
            | (u32::from(src.green()) << 8)
            | u32::from(src.blue());
    }
}

fn solid_paint(rgba: [u8; 4]) -> Paint<'static> {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    paint.set_color_rgba8(rgba[0], rgba[1], rgba[2], rgba[3]);
    paint
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let r = r.min(w * 0.5).min(h * 0.5);
    let right = x + w;
    let bottom = y + h;

    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(right - r, y);
    pb.quad_to(right, y, right, y + r);
    pb.line_to(right, bottom - r);
    pb.quad_to(right, bottom, right - r, bottom);
    pb.line_to(x + r, bottom);
    pb.quad_to(x, bottom, x, bottom - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

fn seg(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, pts: &[(f32, f32)]) {
    if let Some((first, rest)) = pts.split_first() {
        pb.move_to(x + first.0 * w, y + first.1 * h);
        for &(px, py) in rest {
            pb.line_to(x + px * w, y + py * h);
        }
    }
}

fn append_glyph(pb: &mut PathBuilder, ch: char, x: f32, y: f32, w: f32, h: f32) {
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
                    (0.95, 0.2),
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
            append_glyph(pb, 'O', x, y, w, h);
            seg(pb, x, y, w, h, &[(0.58, 0.68), (1.0, 1.05)]);
        }
        'R' => {
            append_glyph(pb, 'P', x, y, w, h);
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
        '4' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[(0.8, 1.0), (0.8, 0.0), (0.0, 0.65), (1.0, 0.65)],
        ),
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
            append_glyph(pb, 'O', x, y, w, h);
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
            seg(pb, x, y, w, h, &[(0.5, 0.28), (0.5, 0.34)]);
            seg(pb, x, y, w, h, &[(0.5, 0.72), (0.5, 0.78)]);
        }
        '%' => {
            seg(pb, x, y, w, h, &[(0.0, 1.0), (1.0, 0.0)]);
            seg(pb, x, y, w, h, &[(0.12, 0.12), (0.28, 0.12)]);
            seg(pb, x, y, w, h, &[(0.72, 0.88), (0.88, 0.88)]);
        }
        '/' => seg(pb, x, y, w, h, &[(0.1, 1.0), (0.9, 0.0)]),
        '-' => seg(pb, x, y, w, h, &[(0.1, 0.5), (0.9, 0.5)]),
        '_' => seg(pb, x, y, w, h, &[(0.0, 1.0), (1.0, 1.0)]),
        '.' => seg(pb, x, y, w, h, &[(0.5, 0.92), (0.5, 0.98)]),
        ',' => seg(pb, x, y, w, h, &[(0.5, 0.88), (0.35, 1.1)]),
        '!' => {
            seg(pb, x, y, w, h, &[(0.5, 0.0), (0.5, 0.68)]);
            seg(pb, x, y, w, h, &[(0.5, 0.92), (0.5, 0.98)]);
        }
        '(' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[(0.75, 0.0), (0.3, 0.25), (0.3, 0.75), (0.75, 1.0)],
        ),
        ')' => seg(
            pb,
            x,
            y,
            w,
            h,
            &[(0.25, 0.0), (0.7, 0.25), (0.7, 0.75), (0.25, 1.0)],
        ),
        ' ' => {}
        _ => {}
    }
}
