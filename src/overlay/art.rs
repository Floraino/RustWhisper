use super::{
    Hit,
    draw::{BLUE, Canvas, Ink, WHITE, fade, grey},
    layout::phase,
    wave::Wave,
};
use crate::{controller::Live, session::Stage};

pub struct Art<'a> {
    pub live: &'a Live,
    pub wave: &'a Wave,
    pub open: f32,
    pub hover: f32,
    pub hovered: Option<Hit>,
    pub hint: bool,
    pub pressed: Option<Hit>,
    pub time: f32,
    pub reveal: f32,
}

impl Art<'_> {
    fn neutral(&self, dark: u8, light: u8) -> Ink {
        grey(if self.live.settings.dark { dark } else { light })
    }

    pub fn orb(&self, c: &mut Canvas<'_>, x: f32, y: f32) {
        let waiting = self.live.stage == Stage::Transcribing;
        let active = self.live.stage == Stage::Recording;
        let light = if waiting || active {
            0.75 + 0.25 * (self.time * std::f32::consts::TAU / 1.9).cos()
        } else {
            self.hover
        };
        if light > 0. {
            for i in 0..10 {
                c.circle(
                    x,
                    y,
                    21. + i as f32,
                    fade([56, 189, 248, 50], light * (1. - i as f32 / 10.)),
                    2.,
                );
            }
            let start = if waiting || active {
                self.time * std::f32::consts::TAU / 1.6
            } else {
                0.
            };
            for (i, color) in [
                [99, 102, 241, 255],
                [37, 99, 235, 255],
                [56, 189, 248, 255],
                [234, 246, 255, 255],
            ]
            .into_iter()
            .enumerate()
            {
                let points: [_; 9] = std::array::from_fn(|j| {
                    let angle = start + (i as f32 + j as f32 / 8. - 3.5) * 0.48;
                    (x + 21. * angle.sin(), y - 21. * angle.cos())
                });
                c.line(&points, fade(color, light), 2.5);
            }
        }
        c.circle(x, y + 2., 21., [0, 0, 0, 32], 0.);
        c.circle(x, y, 20., self.neutral(26, 247), 0.);
        c.circle(x, y, 20., fade(self.neutral(38, 230), self.hover), 0.);
        c.circle(x, y, 20., self.neutral(61, 212), 1.);
        let ink = if light > 0. {
            self.neutral(255, 0)
        } else {
            self.neutral(163, 101)
        };
        self.mark(c, x, y, 1., ink);
    }

    fn mark(&self, c: &mut Canvas<'_>, x: f32, y: f32, size: f32, ink: Ink) {
        match &self.live.icon {
            Some(icon) => {
                let alpha = f32::from(ink[3]) / 255.;
                let light = icon.brightness();
                let hidden = if self.live.settings.dark {
                    light < 135
                } else {
                    light > 195
                };
                if hidden {
                    c.circle(x, y, 14. * size, fade(self.neutral(240, 40), alpha), 0.);
                }
                let side = if hidden { 20. } else { 24. };
                c.icon(icon, x, y, side * size, alpha);
            }
            None => c.brand(x, y, size, ink),
        }
    }

    pub fn paint(&self, canvas: &mut Canvas<'_>, w: f32, h: f32) {
        if self.open == 0. {
            self.orb(canvas, w / 2., h / 2.);
            return;
        }
        let ms = self.open * 645.;
        let shell = phase(ms, 0., 90.);
        let a = phase(ms, 275., 150.);
        let content = phase(ms, 495., 150.);
        let pulse = self.live.stage == Stage::Recording;
        let r = 20. + 4. * shell;
        let shape = [12., 12., w - 24., h - 24.];
        for i in 1..6 {
            let d = i as f32;
            canvas.rect(
                [12. - d, 15. - d, w - 24. + 2. * d, h - 24. + 2. * d],
                r + d,
                [0, 0, 0, 8],
                0.,
            );
        }
        canvas.rect(shape, r, self.neutral(15, 255), 0.);
        canvas.rect(shape, r, self.neutral(51, 212), 1.);
        let primary = self.neutral(255, 0);
        let y = h / 2. + (h - 88.).max(0.) * 0.5 + 8. * a;
        let x = 32. + 10. * shell;
        if pulse || a < 1. {
            let tint = fade(primary, if pulse { 1. } else { 1. - a });
            self.mark(canvas, x, y, 0.92, tint);
            if w >= 148. {
                self.wave
                    .draw(canvas, 62., y, fade(tint, ((w - 148.) / 28.).clamp(0., 1.)));
            }
        }
        if a == 0. {
            return;
        }
        let ink = fade(primary, a);
        if content > 0. {
            if self.live.text.is_empty() {
                let stage = if pulse {
                    "Ouvindo…"
                } else {
                    "Finalizando…"
                };
                let msg = if self.live.nemotron {
                    format!("{stage}   ·   Nemotron")
                } else {
                    self.live.voice_settings().provider.map_or_else(
                        || stage.to_owned(),
                        |p| format!("{stage}   ·   {}", p.name()),
                    )
                };
                canvas.paragraph(
                    &msg,
                    w - 64.,
                    fade(self.neutral(163, 101), content * 0.75),
                    false,
                    1.,
                );
            } else {
                let shimmer = if self.time > 0. && self.live.stage != Stage::Review {
                    0.81 + 0.19 * (self.time * std::f32::consts::TAU / 2.2).cos()
                } else {
                    1.
                };
                canvas.paragraph(
                    &self.live.text,
                    w - 64.,
                    fade(primary, content),
                    self.live.stage == Stage::Review,
                    shimmer * (0.76 + 0.24 * self.reveal),
                );
            }
        }
        let waiting = self.live.stage == Stage::Transcribing;
        let review = self.live.stage == Stage::Review;
        let color = |id| {
            if self.hovered == Some(id) {
                fade(BLUE, a)
            } else {
                ink
            }
        };
        if !waiting && (review || self.hovered == Some(Hit::Stop)) {
            self.button(canvas, Hit::Stop, 42., y, 17., a);
            if review {
                canvas.line(
                    &[(36., y), (40., y + 4.), (49., y - 5.)],
                    color(Hit::Stop),
                    2.,
                );
            } else {
                canvas.circle(42., y, 13., self.neutral(38, 230), 0.);
                canvas.rect([37., y - 5., 10., 10.], 2., color(Hit::Stop), 0.);
            }
        }
        if !pulse {
            canvas.text(
                if review { "Salvar" } else { "Aguarde…" },
                if review { 64. } else { 30. },
                y + 5.,
                16.,
                ink,
            );
        }
        self.button(canvas, Hit::Cancel, 155., y, 14., a);
        for d in [-1., 1.] {
            canvas.line(
                &[(150., y - 5. * d), (160., y + 5. * d)],
                color(Hit::Cancel),
                1.9,
            );
        }
        if !waiting {
            if self.live.question.is_none() {
                let x = w - 240.;
                self.button(canvas, Hit::Copy, x, y, 18., a);
                canvas.rect([x - 7., y - 7., 10., 11.], 2., color(Hit::Copy), 1.5);
                canvas.rect(
                    [x - 3., y - 3., 10., 11.],
                    2.,
                    fade(self.neutral(26, 247), a),
                    0.,
                );
                canvas.rect([x - 3., y - 3., 10., 11.], 2., color(Hit::Copy), 1.5);
            }
            if self.live.note.is_some() || self.live.question.is_some() {
                canvas.rect(
                    [w - 214., y - 16., 154., 32.],
                    16.,
                    fade([52, 100, 214, 255], a),
                    0.,
                );
                canvas.text(
                    if self.live.question.is_some() {
                        "Usar pergunta"
                    } else {
                        "Inserir na nota"
                    },
                    w - 193.,
                    y + 5.5,
                    16.,
                    fade(WHITE, a),
                );
            } else if review && !self.live.can_insert && self.live.text.contains(['\n', '\r', '\t'])
            {
                canvas.text("Use Copiar para manter", w - 210., y - 2., 14., ink);
                canvas.text("as quebras de linha.", w - 210., y + 14., 14., ink);
            } else {
                let enabled = if self.live.can_insert { 1. } else { 0.41 };
                let label = fade(ink, enabled);
                let x = w - 184.;
                canvas.rect(
                    [x - 32., y - 16., 64., 32.],
                    16.,
                    fade(
                        if self.hovered == Some(Hit::Paste) {
                            self.neutral(48, 224)
                        } else {
                            self.neutral(38, 230)
                        },
                        a,
                    ),
                    0.,
                );
                canvas.text("Colar", x - 17., y + 5.5, 16.5, label);
                let x = w - 104.;
                let fill = if self.hovered == Some(Hit::Send) {
                    [52, 100, 214, 255]
                } else {
                    [61, 111, 224, 255]
                };
                canvas.rect(
                    [x - 43., y - 16., 86., 32.],
                    16.,
                    fade(fill, a * enabled),
                    0.,
                );
                let ink = fade(WHITE, a * enabled);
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
        }
        self.fold(canvas, w, y, ink);
        let hint = match self.hovered {
            Some(Hit::Paste | Hit::Send | Hit::Stop) if self.live.question.is_some() => {
                "Revisar pergunta"
            }
            Some(Hit::Copy) if self.live.question.is_some() => "",
            Some(Hit::Paste | Hit::Send) if self.live.note.is_some() => "Inserir na nota",
            Some(Hit::Stop) if review && self.live.note.is_some() => "Inserir na nota",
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
            canvas.rect([x, y - 46., 202., 23.], 6., self.neutral(38, 230), 0.);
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
            fade(
                if active {
                    self.neutral(38, 230)
                } else {
                    self.neutral(26, 247)
                },
                a,
            ),
            0.,
        );
        c.circle(x, y, r, fade(self.neutral(61, 212), a), 1.);
    }

    fn fold(&self, c: &mut Canvas<'_>, w: f32, y: f32, ink: Ink) {
        let x = w - 42.;
        self.button(c, Hit::Fold, x, y, 18., ink[3] as f32 / 255.);
        c.line(&[(x - 5., y - 2.), (x, y + 3.), (x + 5., y - 2.)], ink, 2.);
    }
}
