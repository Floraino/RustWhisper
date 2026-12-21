mod art;
mod draw;
mod input;
mod layout;
mod meeting;
mod toast;
mod wave;
use crate::{
    controller::{Action, Live},
    session::{Choice, Stage},
};
use ab_glyph::FontArc;
use layout::{Hit, Rect, hit, layout, place};
use rustwhisper::{
    float_window::{Area, Event, Frame},
    platform::Target,
};
use std::time::{Duration, Instant};

use input::Press;

pub struct Bubble {
    font: FontArc,
    motion: bool,
    born: Instant,
    last: Instant,
    alert_until: Instant,
    wave: wave::Wave,
    stage: Stage,
    folded: bool,
    scroll: usize,
    expanded: f32,
    light: f32,
    reveal: f32,
    previous: Live,
    still: Instant,
    cursor: Option<(i32, i32)>,
    press: Option<Press>,
    meeting_press: Option<meeting::Button>,
    position: [f32; 2],
    saved: [f32; 2],
}

impl Bubble {
    pub fn new(motion: bool) -> Option<Self> {
        let font =
            FontArc::try_from_slice(include_bytes!("../../assets/NotoSans-Medium.ttf")).ok()?;
        let now = Instant::now();
        Some(Self {
            font,
            motion,
            born: now,
            last: now,
            alert_until: now,
            wave: wave::Wave::default(),
            stage: Stage::Idle,
            folded: false,
            scroll: 0,
            expanded: 0.,
            light: 0.,
            reveal: 1.,
            previous: Live::default(),
            still: now,
            cursor: None,
            press: None,
            meeting_press: None,
            position: [1.; 2],
            saved: [1.; 2],
        })
    }

    pub fn frame(&mut self, event: Event, area: Area, live: &Live) -> (Frame, Option<Action>) {
        self.at(event, area, live, Instant::now())
    }

    fn at(
        &mut self,
        event: Event,
        area: Area,
        live: &Live,
        now: Instant,
    ) -> (Frame, Option<Action>) {
        let dt = if self.motion {
            now.duration_since(self.last).as_secs_f32().min(0.05)
        } else {
            1.
        };
        self.last = now;
        let starting = self.stage == Stage::Idle && live.stage != Stage::Idle;
        if self.stage != live.stage {
            if live.stage == Stage::Recording {
                self.wave = wave::Wave::default();
            }
            self.stage = live.stage;
            self.scroll = 0;
            self.press = None;
            self.cursor = None;
            if matches!(self.stage, Stage::Recording | Stage::Review) {
                self.folded = false;
            }
        }
        if live.stage == Stage::Recording {
            self.wave.update(&live.levels, dt, self.motion);
        }
        let duration = toast::duration(&live.notice);
        let new_notice = self.stage == Stage::Idle
            && !live.notice.is_empty()
            && (self.previous.notice != live.notice
                || self.previous.id != live.id
                || self.previous.alert != live.alert);
        let folding = new_notice && self.motion && self.expanded > 0.;
        if self.stage != Stage::Idle || live.notice.is_empty() {
            self.alert_until = now;
        } else if new_notice && !folding {
            self.alert_until = now + duration;
            self.folded = false;
            self.press = None;
            self.expanded = 0.;
        }
        let remaining = self.alert_until.saturating_duration_since(now);
        let toast = !remaining.is_zero();
        if self.saved != live.settings.pos {
            self.saved = live.settings.pos;
            self.position = self.saved;
        }
        let card = meeting::card(live);
        if card != meeting::card(&self.previous) {
            // Soltar o mouse após uma troca de painel não deve iniciar ditado nem encerrar a próxima reunião.
            self.press = None;
            self.meeting_press = None;
            self.cursor = None;
            self.expanded = 0.;
            self.reveal = 0.;
        }
        if self.previous.text != live.text {
            self.reveal = 0.;
        }
        self.reveal = (self.reveal + dt / 0.16).min(1.);
        let size = [area.width, area.height];
        let scale = area
            .scale
            .min(area.width as f32 / 440.)
            .min(area.height as f32 / 190.)
            .max(0.1);
        if card.is_some() {
            self.alert_until = now;
            let result = self.meeting_frame(event, area, scale, live);
            self.previous = live.clone();
            return result;
        }
        let toast_rows = if toast {
            toast::rows(&self.font, &live.notice)
        } else {
            Vec::new()
        };
        let r = if toast {
            toast::bounds(size, self.position, scale, toast_rows.len())
        } else {
            layout(size, self.position, scale, self.expanded)
        };
        let action = self.input(event, area, live, now, r, scale);
        let expand = live.stage != Stage::Idle && !self.folded;
        self.expanded = approach(
            self.expanded,
            expand,
            if starting && self.motion {
                0.
            } else {
                dt / if expand { 0.645 } else { 0.28 }
            },
        );
        let open = self.expanded;
        let toast = toast && self.alert_until > now;
        let r = if toast {
            r
        } else {
            layout(size, self.position, scale, open)
        };
        if expand && self.expanded < 1. {
            self.cursor = None;
        }
        let hovered = self
            .cursor
            .and_then(|(x, y)| self.locate(x, y, r, area, scale, now));
        let hint = now.duration_since(self.still) >= Duration::from_millis(420);
        let glow = hovered == Some(Hit::Orb);
        self.light = approach(self.light, glow, dt / 0.22);
        let mut canvas = draw::Canvas {
            pixels: tiny_skia::Pixmap::new(r.w as u32, r.h as u32).unwrap(),
            scale,
            font: &self.font,
            scroll: &mut self.scroll,
        };
        let time = if self.motion {
            now.duration_since(self.born).as_secs_f32()
        } else {
            0.
        };
        // A saída apaga o conteúdo anterior antes de trocar o painel pelo disco.
        if !folding && (expand || open == 0. || toast) {
            self.previous = live.clone();
        }
        let art = art::Art {
            wave: &self.wave,
            live: &self.previous,
            open,
            hint,
            hover: ease(self.light),
            hovered,
            pressed: self.press.as_ref().map(|p| p.control),
            time,
            reveal: self.reveal,
        };
        if toast {
            let fraction = remaining.as_secs_f32() / duration.as_secs_f32();
            art.toast(
                &mut canvas,
                &toast_rows,
                self.saved,
                if self.motion { fraction } else { 1. },
                if self.motion {
                    ease(
                        (duration.as_secs_f32() * (1. - fraction).min(fraction) / 0.2)
                            .clamp(0., 1.),
                    )
                } else {
                    1.
                },
            );
        } else {
            art.paint(&mut canvas, r.w as f32 / scale, r.h as f32 / scale);
        }
        let animate = folding
            || (hovered.is_some() && open == 1. && !hint)
            || self.expanded != f32::from(expand)
            || self.light != f32::from(glow)
            || self.reveal < 1.
            || toast
            || (self.motion
                && matches!(live.stage, Stage::Recording | Stage::Transcribing)
                && !self.folded);
        (
            Frame {
                x: area.x + r.x,
                y: area.y + r.y,
                width: r.w as u32,
                height: r.h as u32,
                rgba: canvas.pixels.take(),
                animate,
            },
            action,
        )
    }
}

fn approach(v: f32, active: bool, delta: f32) -> f32 {
    if active {
        (v + delta).min(1.)
    } else {
        (v - delta).max(0.)
    }
}
fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

#[cfg(test)]
mod tests;
