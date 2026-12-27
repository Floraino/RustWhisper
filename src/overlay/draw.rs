use ab_glyph::{Font, FontArc, ScaleFont, point};
use rustwhisper::float_window::Icon;
use tiny_skia::{
    FillRule, FilterQuality, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint,
    PixmapRef, Stroke, Transform,
};

pub type Ink = [u8; 4];
pub const WHITE: Ink = [255; 4];
pub const BLUE: Ink = [69, 119, 233, 255];

pub fn grey(value: u8) -> Ink {
    [value, value, value, 255]
}

pub fn fade(mut c: Ink, opacity: f32) -> Ink {
    c[3] = (c[3] as f32 * opacity.clamp(0., 1.)) as u8;
    c
}

pub struct Canvas<'a> {
    pub pixels: Pixmap,
    pub scale: f32,
    pub font: &'a FontArc,
    pub scroll: &'a mut usize,
}

impl Canvas<'_> {
    fn paint(&mut self, path: &Path, [r, g, b, a]: Ink, line: f32) {
        let mut brush = Paint::default();
        brush.set_color_rgba8(r, g, b, a);
        let transform = Transform::from_scale(self.scale, self.scale);
        if line > 0. {
            let stroke = Stroke {
                width: line,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            self.pixels
                .stroke_path(path, &brush, &stroke, transform, None);
        } else {
            self.pixels
                .fill_path(path, &brush, FillRule::Winding, transform, None);
        }
    }

    pub fn circle(&mut self, x: f32, y: f32, r: f32, ink: Ink, line: f32) {
        if let Some(p) = PathBuilder::from_circle(x, y, r) {
            self.paint(&p, ink, line);
        }
    }

    pub fn rect(&mut self, [x, y, w, h]: [f32; 4], r: f32, ink: Ink, line: f32) {
        let mut p = PathBuilder::new();
        let (right, bottom) = (x + w, y + h);
        let d = r * 0.448;
        p.move_to(x + r, y);
        p.line_to(right - r, y);
        p.cubic_to(right - d, y, right, y + d, right, y + r);
        p.line_to(right, bottom - r);
        p.cubic_to(right, bottom - d, right - d, bottom, right - r, bottom);
        p.line_to(x + r, bottom);
        p.cubic_to(x + d, bottom, x, bottom - d, x, bottom - r);
        p.line_to(x, y + r);
        p.cubic_to(x, y + d, x + d, y, x + r, y);
        if let Some(path) = p.finish() {
            self.paint(&path, ink, line);
        }
    }

    pub fn line(&mut self, points: &[(f32, f32)], ink: Ink, width: f32) {
        let mut path = PathBuilder::new();
        path.move_to(points[0].0, points[0].1);
        for &(x, y) in &points[1..] {
            path.line_to(x, y);
        }
        if let Some(p) = path.finish() {
            self.paint(&p, ink, width);
        }
    }

    pub fn brand(&mut self, x: f32, y: f32, size: f32, ink: Ink) {
        self.circle(x, y, 10. * size, ink, 2. * size);
        for (i, dy) in [1.5, 4., 1.5].iter().enumerate() {
            let xx = x + (i as f32 - 1.) * 3.25 * size;
            self.line(&[(xx, y - dy * size), (xx, y + dy * size)], ink, 2. * size);
        }
    }

    pub fn icon(&mut self, icon: &Icon, x: f32, y: f32, size: f32, opacity: f32) {
        let Some(image) = PixmapRef::from_bytes(&icon.rgba, icon.size, icon.size) else {
            return;
        };
        let paint = PixmapPaint {
            opacity,
            quality: FilterQuality::Bicubic,
            ..Default::default()
        };
        let scale = size * self.scale / icon.size as f32;
        let corner = |v: f32| (v - size / 2.) * self.scale;
        let place = Transform::from_row(scale, 0., 0., scale, corner(x), corner(y));
        self.pixels.draw_pixmap(0, 0, image, &paint, place, None);
    }

    // A escrita usa a mesma cobertura de alfa pré-multiplicado da janela do Windows.
    pub fn text(&mut self, text: &str, x: f32, baseline: f32, size: f32, color: Ink) {
        let font = self.font.as_scaled(size * self.scale);
        let mut cursor = x * self.scale;
        let width = self.pixels.width() as i32;
        let height = self.pixels.height() as i32;
        let buf = self.pixels.data_mut();
        for c in text.chars() {
            let mut glyph = font.scaled_glyph(c);
            glyph.position = point(cursor, (baseline * self.scale).round());
            cursor += font.h_advance(glyph.id);
            if let Some(outline) = font.outline_glyph(glyph) {
                let b = outline.px_bounds();
                outline.draw(|gx, gy, v| {
                    let (px, py) = (gx as i32 + b.min.x as i32, gy as i32 + b.min.y as i32);
                    if px < 0 || py < 0 || px >= width || py >= height {
                        return;
                    }
                    let i = ((py * width + px) * 4) as usize;
                    let alpha = v * color[3] as f32 / 255.;
                    for (channel, src) in [color[0], color[1], color[2], 255].iter().enumerate() {
                        buf[i + channel] = (*src as f32 * alpha
                            + buf[i + channel] as f32 * (1. - alpha))
                            .round() as u8;
                    }
                });
            }
        }
    }

    pub fn paragraph(&mut self, text: &str, max_width: f32, ink: Ink, review: bool, shimmer: f32) {
        let font = self.font.as_scaled(21.);
        let start = if review {
            0
        } else {
            text.floor_char_boundary(text.len().saturating_sub(1024))
        };
        let rows = wrap(self.font, &text[start..], 21., max_width, usize::MAX);
        let max = rows.len().saturating_sub(4);
        *self.scroll = (*self.scroll).min(max);
        if review && max > 0 {
            let thumb = (90. * 4. / rows.len() as f32).max(10.);
            let top = 30. + (90. - thumb) * (*self.scroll as f32 / max as f32);
            self.rect([max_width + 37., 30., 3., 90.], 1.5, fade(ink, 0.15), 0.);
            self.rect(
                [max_width + 37., top, 3., thumb],
                1.5,
                fade(BLUE, ink[3] as f32 / 255.),
                0.,
            );
        }
        let mut active = 6;
        let first = if review { *self.scroll } else { max };
        for (i, line) in rows.iter().skip(first).take(4).enumerate().rev() {
            let mut split = line.len();
            for word in line.split_whitespace().rev().take(active) {
                split = line[..split].rfind(word).unwrap_or(0);
                active -= 1;
            }
            let (settled, tail) = line.split_at(split);
            let y = 46. + i as f32 * 24.;
            self.text(settled, 32., y, 21., ink);
            let x = settled
                .chars()
                .fold(32., |x, c| x + font.h_advance(font.glyph_id(c)));
            self.text(tail, x, y, 21., fade(ink, shimmer));
        }
    }
}
pub fn wrap(font: &FontArc, text: &str, size: f32, max_width: f32, limit: usize) -> Vec<String> {
    let font = font.as_scaled(size);
    let mut rows = Vec::new();
    let mut row = String::new();
    let mut length = 0.;
    for c in text.chars() {
        let size = font.h_advance(font.glyph_id(c));
        if length + size > max_width || c == '\n' {
            if rows.len() + 1 == limit {
                row.push('…');
                break;
            }
            let tail = match row.rfind(' ') {
                Some(i) if i > 0 && c != '\n' => row.split_off(i + 1),
                _ => String::new(),
            };
            rows.push(row);
            row = tail;
            length = row.chars().map(|v| font.h_advance(font.glyph_id(v))).sum();
        }
        if c != '\n' {
            row.push(c);
            length += size;
        }
    }
    if !row.is_empty() {
        rows.push(row);
    }

    rows
}
