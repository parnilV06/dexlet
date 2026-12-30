//! Pure-CPU text rasterization for overlay toasts using `ab_glyph` + Windows'
//! built-in Segoe UI fonts. Zero GPU, zero stroke-glyph text.

use std::path::{Path, PathBuf};

use ab_glyph::{Font, FontArc, FontVec, PxScale, ScaleFont};
use tiny_skia::{Pixmap, PremultipliedColorU8};

/// Loaded regular/bold fonts, or `None` when the system font is missing.
pub struct TextEngine {
    regular: Option<FontArc>,
    bold: Option<FontArc>,
}

impl TextEngine {
    /// Load Segoe UI from `%WINDIR%\Fonts` (fallback `C:\Windows\Fonts`).
    /// Missing fonts degrade gracefully: text drawing becomes a no-op.
    pub fn load_system() -> Self {
        let windir = std::env::var_os("WINDIR")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let fonts = windir.join("Fonts");
        let regular = load_font(&fonts.join("segoeui.ttf"));
        let bold = load_font(&fonts.join("segoeuib.ttf")).or_else(|| regular.clone());
        Self { regular, bold }
    }

    /// Returns `true` when at least the regular face loaded.
    #[cfg(test)]
    pub fn available(&self) -> bool {
        self.regular.is_some()
    }

    fn font(&self, bold: bool) -> Option<&FontArc> {
        if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        }
    }

    /// Measure logical text width in pixels.
    pub fn measure(&self, text: &str, size: f32, bold: bool) -> f32 {
        let Some(font) = self.font(bold) else {
            return text.chars().count() as f32 * size * 0.55;
        };
        let scaled = font.as_scaled(PxScale::from(size));
        text.chars()
            .filter(|c| !c.is_control())
            .map(|ch| {
                let id = scaled.scaled_glyph(ch).id;
                scaled.h_advance(id)
            })
            .sum()
    }

    /// Shorten `text` with a trailing ellipsis so it fits `max_width`.
    pub fn truncate(&self, text: &str, max_width: f32, size: f32, bold: bool) -> String {
        if max_width <= 0.0 {
            return String::new();
        }
        if self.measure(text, size, bold) <= max_width {
            return text.to_owned();
        }
        let ellipsis = "…";
        let ell_w = self.measure(ellipsis, size, bold);
        if ell_w >= max_width {
            return ellipsis.to_owned();
        }
        let mut out = String::new();
        for ch in text.chars() {
            let mut probe = out.clone();
            probe.push(ch);
            probe.push_str(ellipsis);
            if self.measure(&probe, size, bold) > max_width {
                break;
            }
            out.push(ch);
        }
        out.push_str(ellipsis);
        out
    }

    /// Draw anti-aliased mixed-case text into `pixmap`. Coordinates are logical;
    /// `scale` converts them to physical pixels. `baseline_y` is the glyph baseline.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        baseline_y: f32,
        size: f32,
        rgba: [u8; 4],
        bold: bool,
        scale: f32,
    ) {
        let Some(font) = self.font(bold) else {
            return;
        };
        if scale <= 0.0 || !scale.is_finite() || rgba[3] == 0 {
            return;
        }
        let scaled = font.as_scaled(PxScale::from(size * scale));
        let mut cursor_x = x * scale;
        let baseline = baseline_y * scale;

        for ch in text.chars() {
            if ch.is_control() {
                continue;
            }
            let id = scaled.scaled_glyph(ch).id;
            let mut glyph = scaled.scaled_glyph(ch);
            glyph.position = ab_glyph::point(cursor_x, baseline);
            if let Some(outlined) = font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                let px0 = bounds.min.x.floor() as i32;
                let py0 = bounds.min.y.floor() as i32;
                outlined.draw(|gx, gy, coverage| {
                    let px = px0 + gx as i32;
                    let py = py0 + gy as i32;
                    blend_coverage(pixmap, px, py, coverage, rgba);
                });
            }
            cursor_x += scaled.h_advance(id);
        }
    }
}

fn load_font(path: &Path) -> Option<FontArc> {
    let bytes = std::fs::read(path).ok()?;
    FontVec::try_from_vec(bytes).ok().map(FontArc::new)
}

fn blend_coverage(pixmap: &mut Pixmap, px: i32, py: i32, coverage: f32, rgba: [u8; 4]) {
    if px < 0 || py < 0 {
        return;
    }
    let ux = px as u32;
    let uy = py as u32;
    let width = pixmap.width();
    let height = pixmap.height();
    if ux >= width || uy >= height {
        return;
    }
    let a = (coverage.clamp(0.0, 1.0) * f32::from(rgba[3])).round() as u8;
    if a == 0 {
        return;
    }
    let idx = (uy as usize) * (width as usize) + (ux as usize);
    let pixels = pixmap.pixels_mut();
    let dst = pixels[idx];
    let inv = 255u16 - u16::from(a);
    let a16 = u16::from(a);
    let blend = |src: u8, dst_c: u8| -> u8 {
        let s = u16::from(src) * a16 / 255;
        let d = u16::from(dst_c) * inv / 255;
        (s + d).min(255) as u8
    };
    let r = blend(rgba[0], dst.red());
    let g = blend(rgba[1], dst.green());
    let b = blend(rgba[2], dst.blue());
    let out_a = (a16 + (u16::from(dst.alpha()) * inv / 255)).min(255) as u8;
    if let Some(color) = PremultipliedColorU8::from_rgba(r, g, b, out_a) {
        pixels[idx] = color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncation_respects_width_budget() {
        let engine = TextEngine::load_system();
        let long = "This is a very long reminder title that must be truncated";
        let max_w = 90.0;
        let cut = engine.truncate(long, max_w, 12.5, true);
        assert!(cut.ends_with('…'));
        assert!(engine.measure(&cut, 12.5, true) <= max_w + 0.5);
        assert_eq!(engine.truncate("One", 200.0, 12.5, true), "One");
    }

    #[test]
    fn system_font_renders_anti_aliased_glyph_pixels() {
        let engine = TextEngine::load_system();
        if !engine.available() {
            return; // graceful degrade when the font is missing
        }
        let mut pixmap = Pixmap::new(200, 60).unwrap();
        pixmap.fill(tiny_skia::Color::TRANSPARENT);
        engine.draw(
            &mut pixmap,
            "Drink water",
            4.0,
            20.0,
            14.0,
            [230, 244, 241, 255],
            true,
            1.0,
        );
        let painted = pixmap.pixels().iter().filter(|p| p.alpha() > 0).count();
        assert!(painted > 40, "expected glyph pixels, got {painted}");
        // Anti-aliased edges include partial alpha pixels.
        assert!(pixmap
            .pixels()
            .iter()
            .any(|p| p.alpha() > 20 && p.alpha() < 240));
    }
}
