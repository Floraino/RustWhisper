use super::{
    Action, Area, Bubble, Event, Frame, Live, Stage,
    draw::{BLUE, Canvas, WHITE, fade, grey},
    ease,
};
use crate::controller::meeting::Command;
use rustwhisper::history::meetings::elapsed;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Button {
    Open,
    Dismiss,
    Pause,
    Stop,
}

impl Button {
    fn command(self) -> Command {
        match self {
            Self::Open => Command::Open,
            Self::Dismiss => Command::Dismiss,
            Self::Pause => Command::Pause,
            Self::Stop => Command::Stop,
        }
    }
}

#[derive(PartialEq)]
pub(super) enum Card {
    Invite(Instant),
    Call(i64),
}

pub(super) fn card(live: &Live) -> Option<Card> {
    if live.stage != Stage::Idle {
        return None;
    }
    live.meeting
        .id
        .map(Card::Call)
        .or_else(|| live.meeting.prompt.map(Card::Invite))
}

impl Bubble {
    pub(super) fn meeting_frame(
        &mut self,
        event: Event,
        area: Area,
        scale: f32,
        live: &Live,
    ) -> (Frame, Option<Action>) {
        use Button::*;
        let v = &live.meeting;
        let w = ((372. * scale).round() as i32).clamp(1, area.width);
        let h = ((120. * scale).round() as i32).clamp(1, area.height);
        let left = area.x + ((area.width - w) as f32 * self.position[0]).round() as i32;
        let top = area.y + ((area.height - h) as f32 * self.position[1]).round() as i32;
        let buttons: &[(Button, f32, &str)] = if v.id.is_none() {
            &[(Dismiss, 186., "Agora não"), (Open, 296., "Abrir painel")]
        } else if v.finishing {
            &[(Open, 74., "Abrir painel")]
        } else {
            &[
                (Open, 74., "Abrir painel"),
                (Pause, 186., if v.paused { "Retomar" } else { "Pausar" }),
                (Stop, 296., "Encerrar"),
            ]
        };
        if v.paused != self.previous.meeting.paused
            || v.finishing != self.previous.meeting.finishing
        {
            self.meeting_press = None;
        }
        match event {
            Event::Down(x, y) | Event::Move(x, y) | Event::Up(x, y) => self.cursor = Some((x, y)),
            Event::Leave => self.cursor = None,
            _ => {}
        }
        let hovered = self.cursor.and_then(|(x, y)| {
            let px = (x - left) as f32 / scale;
            let py = (y - top) as f32 / scale;
            buttons
                .iter()
                .find(|(_, center, _)| ((px - center).abs() - 37.).max(0.).hypot(py - 86.) <= 14.)
                .map(|b| b.0)
        });
        let mut action = None;
        match event {
            Event::Down(..) if self.reveal == 1. => self.meeting_press = hovered,
            Event::Up(..) => {
                if let Some(button) = self.meeting_press.take()
                    && hovered == Some(button)
                {
                    action = Some(Action::Meeting(button.command()));
                }
            }
            _ => {}
        }

        let mut c = Canvas {
            pixels: tiny_skia::Pixmap::new(w as u32, h as u32).unwrap(),
            scale,
            font: &self.font,
            scroll: &mut self.scroll,
        };
        let alpha = ease(self.reveal);
        let tone = |dark, light| fade(grey(if live.settings.dark { dark } else { light }), alpha);
        let text = tone(255, 15);
        let caption = tone(179, 92);
        let line = tone(54, 212);
        let blue = fade(BLUE, alpha);
        let red = fade(
            if live.settings.dark {
                [255, 126, 126, 255]
            } else {
                [178, 32, 48, 255]
            },
            alpha,
        );
        let surface = [12., 12., 348., 96.];
        c.rect([12., 15., 348., 96.], 19., fade([0, 0, 0, 40], alpha), 0.);
        c.rect(surface, 19., tone(15, 255), 0.);
        c.rect(surface, 19., line, 1.);
        if v.id.is_none() {
            c.circle(42., 42., 17., fade(blue, 0.15), 0.);
            c.brand(42., 42., 0.94, blue);
            let heading = if v.scheduled {
                "Reunião na agenda"
            } else {
                "Está em uma reunião?"
            };
            c.text(heading, 68., 39., 20., text);
            c.text(
                "A captura só começa após sua confirmação.",
                68.,
                57.,
                15.,
                caption,
            );
        } else {
            let label = if v.finishing {
                "Salvando reunião…"
            } else if v.paused {
                "Reunião pausada"
            } else {
                "Em reunião"
            };
            c.circle(
                34.,
                35.,
                4.5,
                if v.finishing {
                    blue
                } else if v.paused {
                    caption
                } else {
                    red
                },
                0.,
            );
            c.text(label, 47., 40., 18., text);
            c.text(&elapsed(v.seconds), 47., 58., 16., caption);
            for (i, name) in ["Mic", "PC"].into_iter().enumerate() {
                let y = 35. + i as f32 * 18.;
                c.text(name, 205., y + 4., 14., caption);
                if v.muted[i] || !v.enabled[i] {
                    c.text(
                        if v.enabled[i] { "Mudo" } else { "Desligado" },
                        240.,
                        y + 4.,
                        14.,
                        caption,
                    );
                } else {
                    c.rect([240., y - 2., 100., 4.], 2., line, 0.);
                    if !v.paused && !v.finishing && v.levels[i] > 0. {
                        c.rect(
                            [240., y - 2., (v.levels[i] * 100.).clamp(4., 100.), 4.],
                            2.,
                            blue,
                            0.,
                        );
                    }
                }
            }
        }
        for &(id, x, label) in buttons {
            let over = hovered == Some(id);
            let primary = id == Open && v.id.is_none();
            let (fill, ink) = if primary {
                (
                    if over {
                        fade([52, 100, 214, 255], alpha)
                    } else {
                        blue
                    },
                    fade(WHITE, alpha),
                )
            } else if id == Stop {
                (fade(red, if over { 0.23 } else { 0.13 }), red)
            } else {
                (if over { tone(55, 218) } else { tone(37, 237) }, text)
            };
            let d = if self.meeting_press == Some(id) && over {
                1.5
            } else {
                0.
            };
            c.rect(
                [x - 51. + d, 72. + d, 102. - 2. * d, 28. - 2. * d],
                14. - d,
                fill,
                0.,
            );
            let offset = match id {
                Open => 33.,
                Dismiss => 29.,
                Pause if !v.paused => 19.,
                Stop | Pause => 25.,
            };
            c.text(label, x - offset, 90., 16., ink);
        }
        (
            Frame {
                x: left,
                y: top,
                width: w as u32,
                height: h as u32,
                rgba: c.pixels.take(),
                animate: self.reveal < 1.,
            },
            action,
        )
    }
}
