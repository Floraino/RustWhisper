use super::{
    Hit, Rect,
    art::Art,
    draw::{Canvas, fade, grey, wrap},
};
use ab_glyph::FontArc;
use std::time::Duration;

// helpers/toastPresentation.js mede o texto em unidades UTF-16.
pub fn duration(message: &str) -> Duration {
    Duration::from_secs(match message.trim().encode_utf16().count() {
        0..=90 => 3,
        91..=180 => 4,
        _ => 5,
    })
}

pub fn rows(font: &FontArc, text: &str) -> Vec<String> {
    wrap(font, text.trim(), 18., 296., 6)
}

pub fn bounds([w, h]: [i32; 2], pos: [f32; 2], scale: f32, lines: usize) -> Rect {
    let width = (440. * scale).round() as i32;
    let height = ((56. + lines as f32 * 20.) * scale).round() as i32;
    Rect {
        x: (((w as f32 - 64. * scale) * pos[0] - if pos[0] < 0.5 { 0. } else { 376. * scale })
            .round() as i32)
            .clamp(0, w - width),
        y: ((h - height) as f32 * pos[1]).round() as i32,
        w: width,
        h: height,
    }
}

// Mantém a bolinha no mesmo ponto durante um aviso, inclusive no alto da tela.
fn anchors(pos: [f32; 2], h: f32) -> (f32, f32, f32) {
    if pos[0] < 0.5 {
        (32., 32. + (h - 64.) * pos[1], 68.)
    } else {
        (408., 32. + (h - 64.) * pos[1], 12.)
    }
}

pub fn hit(x: f32, y: f32, pos: [f32; 2], h: f32) -> Option<Hit> {
    let (ox, oy, card) = anchors(pos, h);
    if (x - ox).hypot(y - oy) <= 20. {
        Some(Hit::Orb)
    } else if (x - card - 4.).hypot(y - 16.) <= 12. {
        Some(Hit::Fold)
    } else {
        None
    }
}

impl Art<'_> {
    pub fn toast(
        &self,
        c: &mut Canvas<'_>,
        rows: &[String],
        pos: [f32; 2],
        remaining: f32,
        alpha: f32,
    ) {
        let h = 56. + rows.len() as f32 * 20.;
        let (ox, oy, x) = anchors(pos, h);
        self.orb(c, ox, oy);
        let dark = self.live.settings.dark;
        let surface = fade(grey(if dark { 15 } else { 255 }), alpha);
        let border = fade(grey(if dark { 48 } else { 215 }), alpha);
        let text = fade(grey(if dark { 255 } else { 0 }), alpha);
        let r = [x, 12., 360., h - 24.];
        c.rect(r, 16., surface, 0.);
        c.rect(r, 16., border, 1.);
        c.line(
            &[(x + 16., 13.), (x + 16. + 328. * remaining, 13.)],
            text,
            2.,
        );
        if self.live.alert {
            let red = fade([222, 59, 61, 255], alpha);
            c.circle(x + 26., 38., 8., red, 1.5);
            c.line(&[(x + 26., 34.5), (x + 26., 38.5)], red, 1.5);
            c.circle(x + 26., 41.5, 1., red, 0.);
        } else {
            c.brand(x + 26., 38., 0.82, text);
        }
        for (i, row) in rows.iter().enumerate() {
            c.text(row, x + 48., 43. + i as f32 * 20., 18., text);
        }
        c.circle(x + 4., 16., 12., surface, 0.);
        c.circle(x + 4., 16., 12., border, 1.);
        for d in [-3., 3.] {
            c.line(&[(x + 1., 16. - d), (x + 7., 16. + d)], text, 1.4);
        }
    }
}
