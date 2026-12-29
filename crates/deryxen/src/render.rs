//! Software rasterizer for the dock surface.
//!
//! Everything is drawn into a `tiny_skia::Pixmap` and handed to the window as
//! premultiplied BGRA, which is what a `WS_EX_LAYERED` window wants.

use tiny_skia::{
    Color, FillRule, Font, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect as SkRect, Stroke,
    Transform,
};

use crate::config::Theme;

/// Text renderer with a bundled system font, cached glyphs via `fontdue`.
pub struct TextRenderer {
    font: Font,
    rasterizer: fontdue::Font,
}

impl TextRenderer {
    pub fn new() -> Self {
        // Prefer a UI font that ships with Windows.
        let candidates = [
            "C:\\Windows\\Fonts\\segoeui.ttf",
            "C:\\Windows\\Fonts\\tahoma.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
        ];

        let bytes = candidates
            .iter()
            .find_map(|p| std::fs::read(p).ok())
            .unwrap_or_default();

        let font = Font::from_data(&bytes, 0).unwrap_or_else(|| Font::default());
        let rasterizer = fontdue::Font::from_bytes(&bytes[..], fontdue::FontSettings::default())
            .unwrap_or_else(|_| {
                fontdue::Font::from_bytes(
                    std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf").unwrap_or_default(),
                    fontdue::FontSettings::default(),
                )
                .expect("a usable system font")
            });

        Self { font, rasterizer }
    }

    /// Draws `text` with its baseline at `y`, clipped to `max_width`.
    pub fn draw(
        &self,
        pixmap: &mut Pixmap,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        max_width: f32,
    ) {
        let mut pen = x;
        let alpha = color.alpha();

        for ch in text.chars() {
            if pen >= x + max_width {
                break;
            }
            let (metrics, bitmap) = self.rasterizer.rasterize(ch, size);
            if metrics.width == 0 || metrics.height == 0 {
                pen += metrics.advance_width;
                continue;
            }

            let gx = pen as i32 + metrics.xmin;
            let gy = (y - metrics.height as f32 - metrics.ymin as f32) as i32;

            for row in 0..metrics.height {
                for col in 0..metrics.width {
                    let coverage = bitmap[row * metrics.width + col];
                    if coverage == 0 {
                        continue;
                    }
                    let px = gx + col as i32;
                    let py = gy + row as i32;
                    if px < 0 || py < 0 {
                        continue;
                    }
                    let (pw, ph) = (pixmap.width() as i32, pixmap.height() as i32);
                    if px >= pw || py >= ph {
                        continue;
                    }
                    let a = (coverage as f32 / 255.0) * alpha;
                    blend(pixmap, px as u32, py as u32, color.red(), color.green(), color.blue(), a);
                }
            }

            pen += metrics.advance_width;
        }

        let _ = self.font;
    }

    /// Width in pixels of `text` at `size`.
    pub fn measure(&self, text: &str, size: f32) -> f32 {
        text.chars()
            .map(|c| self.rasterizer.metrics(c, size).advance_width)
            .sum()
    }
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

fn blend(pixmap: &mut Pixmap, x: u32, y: u32, r: f32, g: f32, b: f32, a: f32) {
    if x >= pixmap.width() || y >= pixmap.height() {
        return;
    }
    let idx = ((y * pixmap.width() + x) * 4) as usize;
    let data = pixmap.data_mut();
    let dst_a = data[idx + 3] as f32 / 255.0;
    let out_a = a + dst_a * (1.0 - a);
    if out_a <= 0.0 {
        return;
    }
    for (i, src) in [r, g, b].iter().enumerate() {
        let dst = data[idx + i] as f32 / 255.0;
        let v = (src * a + dst * dst_a * (1.0 - a)) / out_a;
        data[idx + i] = (v.clamp(0.0, 1.0) * 255.0) as u8;
    }
    data[idx + 3] = (out_a.clamp(0.0, 1.0) * 255.0) as u8;
}

fn rr_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<tiny_skia::Path> {
    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Draws a rounded, fading backdrop behind the dock.
pub fn paint_background(pixmap: &mut Pixmap, theme: &Theme, radius: f32) {
    let w = pixmap.width() as f32;
    let h = pixmap.height() as f32;
    // Leave room for the rounded corners; the window is a few px taller.
    let (bg, border) = match theme {
        Theme::Dark => (Color::from_rgba8(18, 20, 26, 235), Color::from_rgba8(70, 78, 96, 140)),
        Theme::Light => (Color::from_rgba8(246, 248, 252, 240), Color::from_rgba8(190, 198, 214, 180)),
        Theme::Midnight => (Color::from_rgba8(8, 10, 18, 240), Color::from_rgba8(48, 60, 92, 150)),
    };

    if let Some(path) = rr_path(0.5, 0.5, w - 1.0, h - 1.0, radius) {
        let mut paint = Paint::default();
        paint.set_color(bg);
        paint.anti_alias = true;
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);

        let mut stroke_paint = Paint::default();
        stroke_paint.set_color(border);
        stroke_paint.anti_alias = true;
        let stroke = Stroke {
            width: 1.0,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&path, &stroke_paint, &stroke, Transform::identity(), None);
    }
}

/// Draws one dock item (icon box + label).
#[allow(clippy::too_many_arguments)]
pub fn paint_item(
    pixmap: &mut Pixmap,
    text: &TextRenderer,
    label: &str,
    accent: Color,
    x: f32,
    y: f32,
    size: f32,
    hovered: bool,
    running: bool,
) {
    let glyph_radius = size * 0.26;

    let mut paint = Paint::default();
    paint.anti_alias = true;
    if hovered {
        let lifted = Color::from_rgba8(
            (accent.red() * 255.0) as u8,
            (accent.green() * 255.0) as u8,
            (accent.blue() * 255.0) as u8,
            235,
        );
        paint.set_color(lifted);
    } else {
        paint.set_color(Color::from_rgba8(120, 130, 150, 60));
    }

    let offset = if hovered { -2.0 } else { 0.0 };
    if let Some(path) = rr_path(x, y + offset, size, size, glyph_radius) {
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);

        // First letter of the label as a stand-in glyph.
        let mut chars = label.chars();
        if let Some(first) = chars.next() {
            let letter = first.to_uppercase().to_string();
            let font_size = size * 0.52;
            let tw = text.measure(&letter, font_size);
            let tx = x + (size - tw) / 2.0;
            let ty = y + offset + size / 2.0 + font_size * 0.36;
            let fg = if hovered {
                Color::from_rgba8(14, 16, 20, 255)
            } else {
                Color::from_rgba8(210, 216, 228, 255)
            };
            text.draw(pixmap, &letter, tx, ty, font_size, fg, size);
        }
    }

    if running {
        let mut dot = Paint::default();
        dot.set_color(accent);
        dot.anti_alias = true;
        if let Some(path) = tiny_skia::PathBuilder::from_circle(x + size / 2.0, y + size + 3.0, 1.6)
        {
            pixmap.fill_path(&path, &dot, FillRule::Winding, Transform::identity(), None);
        }
    }
}

/// Converts the pixmap to premultiplied BGRA suitable for `UpdateLayeredWindow`.
pub fn to_bgra_premultiplied(pixmap: &Pixmap) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixmap.data().len());
    for px in pixmap.data().chunks_exact(4) {
        // tiny-skia stores premultiplied RGBA.
        let (r, g, b, a) = (px[0], px[1], px[2], px[3]);
        out.extend_from_slice(&[b, g, r, a]);
    }
    out
}

/// Accent colour used to highlight the hovered item.
pub fn accent_for(palette: u32) -> Color {
    let (r, g, b) = match palette % 6 {
        0 => (0x4f, 0x8e, 0xf7),
        1 => (0x7c, 0x5c, 0xfa),
        2 => (0x10, 0xb9, 0x81),
        3 => (0xf5, 0x9e, 0x0b),
        4 => (0xef, 0x44, 0x44),
        _ => (0x06, 0xb6, 0xd4),
    };
    Color::from_rgba8(r, g, b, 255)
}

/// Empty-rect helper so layout code can express gaps without magic numbers.
pub fn gap(_: f32) -> SkRect {
    SkRect::from_xywh(0.0, 0.0, 0.0, 0.0).unwrap_or(SkRect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap())
}
