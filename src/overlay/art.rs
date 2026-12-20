use super::{
    Hit,
    draw::{CHARCOAL, Canvas, Ink, MINT, WHITE, fade},
};
use crate::{controller::Live, session::Stage};

pub struct Art<'a> {
    pub live: &'a Live,
    pub open: f32,
    pub hover: f32,
    pub hovered: Option<Hit>,
    pub hint: bool,
    pub pressed: Option<Hit>,
    pub time: f32,
    pub reveal: f32,
}

impl Art<'_> {
    pub fn paint(&self, canvas: &mut Canvas<'_>, w: f32, h: f32) {
        let k = self.open;
        let pulse = self.live.stage == Stage::Recording;
        let glow = if pulse {
            0.72 + 0.23 * (self.time * 4.).cos()
        } else {
            self.hover
        };
        if k < 0.1 && glow > 0. {
            for n in 0..11 {
                canvas.circle(
                    w / 2.,
                    h / 2.,
                    22. + n as f32,
                    fade([91, 174, 255, 45], glow * (1. - n as f32 / 11.)),
                    2.,
                );
            }
        }
        let r = 23. - 4. * k;
        let shape = [11., 11., w - 22., h - 22.];
        for i in 1..6 {
            let a = i as f32;
            canvas.rect(
                [11. - a, 14. - a, w - 22. + 2. * a, h - 22. + 2. * a],
                r + a,
                [8, 12, 19, 8],
                0.,
            );
        }
        canvas.rect(shape, r, [29, 34, 42, (211. + 30. * k) as u8], 0.);
        canvas.rect(shape, r, [220, 235, 255, 98], 1.);
        if k < 0.93 {
            let opacity = 1. - (k / 0.93).powi(3);
            let ink = if pulse { MINT } else { WHITE };
            canvas.brand(w / 2., h / 2., 1. + self.hover * 0.1, fade(ink, opacity));
            if glow > 0. {
                let x = w / 2.;
                let color = fade([116, 216, 255, 255], glow * opacity);
                canvas.circle(x, h / 2., 22., color, 1.5);
                canvas.line(
                    &[
                        (x - 7., h / 2. - 21.2),
                        (x, h / 2. - 22.4),
                        (x + 7., h / 2. - 21.2),
                    ],
                    fade(WHITE, glow * opacity),
                    1.3,
                );
            }
        }
        if k < 0.9 {
            return;
        }
        let a = ((k - 0.9) * 10.).clamp(0., 1.);
        let ink = fade(WHITE, a);
        let y = h - 36.;
        if self.live.text.is_empty() {
            let msg = match self.live.stage {
                Stage::Recording => "Ouvindo…",
                Stage::Transcribing => "Finalizando…",
                _ => &self.live.notice,
            };
            canvas.paragraph(msg, w - 60., a, false);
        } else {
            canvas.paragraph(
                &self.live.text,
                w - 60.,
                a * (0.76 + 0.24 * self.reveal),
                self.live.stage == Stage::Review,
            );
        }
        if self.live.stage == Stage::Idle {
            canvas.brand(42., y, 0.83, fade(MINT, a));
            canvas.text("RustWhisper", 62., y + 5., 16., ink);
            self.fold(canvas, w, y, ink);
            return;
        }
        let waiting = self.live.stage == Stage::Transcribing;
        let review = self.live.stage == Stage::Review;
        let color = |id| {
            if self.hovered == Some(id) {
                fade(MINT, a)
            } else {
                ink
            }
        };
        if !waiting {
            self.button(canvas, Hit::Stop, 42., y, 17., a);
            if review {
                canvas.line(
                    &[(36., y), (40., y + 4.), (49., y - 5.)],
                    color(Hit::Stop),
                    2.,
                );
            } else {
                canvas.rect([37., y - 5., 10., 10.], 2., color(Hit::Stop), 0.);
            }
        }
        if pulse {
            for (i, v) in self.live.levels.iter().enumerate() {
                let x = 66. + i as f32 * 3.3;
                let amp = 1.4 + v.sqrt() * 9.;
                canvas.line(&[(x, y - amp), (x, y + amp)], ink, 2.1);
            }
        } else {
            canvas.text(
                if review { "Salvar" } else { "Aguarde…" },
                if review { 64. } else { 30. },
                y + 5.,
                16.,
                ink,
            );
        }
        self.button(canvas, Hit::Cancel, 155., y, 16., a);
        for d in [-1., 1.] {
            canvas.line(
                &[(150., y - 5. * d), (160., y + 5. * d)],
                color(Hit::Cancel),
                1.9,
            );
        }
        if !waiting {
            let x = w - 240.;
            self.button(canvas, Hit::Copy, x, y, 17., a);
            canvas.rect([x - 7., y - 7., 10., 11.], 2., color(Hit::Copy), 1.5);
            canvas.rect(
                [x - 3., y - 3., 10., 11.],
                2.,
                fade([53, 60, 66, 255], a),
                0.,
            );
            canvas.rect([x - 3., y - 3., 10., 11.], 2., color(Hit::Copy), 1.5);
            let enabled = if self.live.can_insert { 1. } else { 0.41 };
            let label = fade(ink, enabled);
            let x = w - 184.;
            canvas.rect(
                [x - 32., y - 16., 64., 32.],
                16.,
                fade(
                    [
                        221,
                        237,
                        255,
                        if self.hovered == Some(Hit::Paste) {
                            58
                        } else {
                            27
                        },
                    ],
                    a,
                ),
                0.,
            );
            canvas.text("Colar", x - 17., y + 5.5, 16.5, label);
            let x = w - 104.;
            let fill = if self.hovered == Some(Hit::Send) {
                WHITE
            } else {
                MINT
            };
            canvas.rect(
                [x - 43., y - 16., 86., 32.],
                16.,
                fade(fill, a * enabled),
                0.,
            );
            let ink = fade(CHARCOAL, a);
            canvas.text("Enviar", x - 30., y + 5.5, 16.5, ink);
            canvas.line(
                &[(x + 29., y - 5.), (x + 29., y + 1.), (x + 17., y + 1.)],
                ink,
                1.7,
            );
            canvas.line(
                &[(x + 21., y - 3.), (x + 17., y + 1.), (x + 21., y + 5.)],
                ink,
                1.7,
            );
        }
        self.fold(canvas, w, y, ink);
        let hint = match self.hovered {
            Some(Hit::Stop) if review => "Salvar no histórico",
            Some(Hit::Stop) => "Parar e revisar",
            Some(Hit::Cancel) => "Cancelar",
            Some(Hit::Copy) => "Copiar",
            Some(Hit::Send) if self.live.can_insert => "Enviar com Enter",
            Some(Hit::Send | Hit::Paste) if !self.live.can_insert => "Sem destino • use Copiar",
            Some(Hit::Fold) => "Recolher",
            _ => "",
        };
        if self.hint && !hint.is_empty() {
            let x = (w - 226.).max(22.);
            canvas.rect([x, y - 46., 202., 23.], 6., [17, 21, 28, 252], 0.);
            canvas.text(hint, x + 10., y - 30., 15., ink);
        }
    }

    fn button(&self, c: &mut Canvas<'_>, id: Hit, x: f32, y: f32, r: f32, a: f32) {
        let active = self.hovered == Some(id);
        let r = if self.pressed == Some(id) { r - 1.5 } else { r };
        c.circle(
            x,
            y,
            r,
            fade([231, 244, 253, if active { 58 } else { 26 }], a),
            0.,
        );
        c.circle(x, y, r, fade([231, 244, 253, 58], a), 1.);
    }

    fn fold(&self, c: &mut Canvas<'_>, w: f32, y: f32, ink: Ink) {
        let x = w - 42.;
        self.button(c, Hit::Fold, x, y, 15., ink[3] as f32 / 255.);
        c.line(&[(x - 5., y - 2.), (x, y + 3.), (x + 5., y - 2.)], ink, 2.);
    }
}
