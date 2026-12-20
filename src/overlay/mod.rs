mod art;
mod draw;
mod layout;
use crate::{
    controller::{Action, Live},
    session::{Choice, Stage},
};
use ab_glyph::FontArc;
use layout::{Hit, Rect, hit, layout, place};
use rustwhisper::{
    float_window::{Area, Event, Frame},
    windows::Target,
};
use std::time::{Duration, Instant};

struct Press {
    control: Hit,
    x: i32,
    y: i32,
    origin: Rect,
    moved: bool,
}

pub struct Bubble {
    font: FontArc,
    motion: bool,
    born: Instant,
    last: Instant,
    alert_until: Instant,
    alerted: bool,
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
    position: [f32; 2],
    saved: [f32; 2],
}

impl Bubble {
    pub fn new(motion: bool) -> Option<Self> {
        let dir = std::path::PathBuf::from(std::env::var_os("WINDIR")?).join("Fonts");
        let font = ["seguisb.ttf", "segoeui.ttf", "arial.ttf"]
            .into_iter()
            .find_map(|name| FontArc::try_from_vec(std::fs::read(dir.join(name)).ok()?).ok())?;
        let now = Instant::now();
        Some(Self {
            font,
            motion,
            born: now,
            last: now,
            alert_until: now,
            alerted: false,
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
        if self.stage != live.stage {
            self.stage = live.stage;
            self.scroll = 0;
            self.press = None;
            self.cursor = None;
            if matches!(self.stage, Stage::Recording | Stage::Review) {
                self.folded = false;
            }
        }
        if live.alert && !self.alerted {
            self.alert_until = now + Duration::from_secs(4);
            self.folded = false;
        }
        self.alerted = live.alert;
        if self.saved != live.settings.pos {
            self.saved = live.settings.pos;
            self.position = self.saved;
        }
        if self.previous.text != live.text {
            self.reveal = 0.;
        }
        self.reveal = (self.reveal + dt / 0.16).min(1.);
        let alert = live.alert && self.alert_until > now;
        let size = [area.width, area.height];
        let scale = area
            .scale
            .min(area.width as f32 / 440.)
            .min(area.height as f32 / 190.)
            .max(0.1);
        let mut r = layout(size, self.position, scale, ease(self.expanded));
        let locate = |x: i32, y: i32, rect: Rect| {
            hit(
                rect.w as f32 / scale,
                rect.h as f32 / scale,
                (x - area.x - rect.x) as f32 / scale,
                (y - area.y - rect.y) as f32 / scale,
            )
        };
        let mut action = None;
        if matches!(event, Event::Move(..) | Event::Down(..) | Event::Up(..)) {
            self.still = now;
        }
        match event {
            Event::Leave => self.cursor = None,
            Event::Scroll(delta) if self.stage == Stage::Review && !self.folded => {
                self.scroll = self
                    .scroll
                    .saturating_add_signed(-isize::from(delta.signum()) * 2);
            }
            Event::Down(x, y) => {
                self.cursor = Some((x, y));
                if self.expanded == 0. || self.expanded == 1. {
                    self.press = locate(x, y, r).map(|control| Press {
                        control,
                        x,
                        y,
                        origin: r,
                        moved: false,
                    });
                }
            }
            Event::Move(x, y) | Event::Up(x, y) => {
                self.cursor = Some((x, y));
                if let Some(p) = &mut self.press
                    && p.control == Hit::Orb
                {
                    let (dx, dy) = (x - p.x, y - p.y);
                    p.moved |= dx.abs().max(dy.abs()) as f32 > 4. * scale;
                    if p.moved {
                        r.x = p.origin.x + dx;
                        r.y = p.origin.y + dy;
                        self.position = place(size, r);
                    }
                }
                if matches!(event, Event::Up(..))
                    && let Some(p) = self.press.take()
                {
                    if p.moved {
                        action = Some(Action::Position(self.position));
                    } else if locate(x, y, r) == Some(p.control) {
                        action = match p.control {
                            Hit::Orb if live.stage == Stage::Idle => {
                                self.alert_until = now;
                                Some(Action::Start(Target::capture()))
                            }
                            Hit::Orb => {
                                self.folded = false;
                                None
                            }
                            Hit::Fold => {
                                self.folded = true;
                                None
                            }
                            _ if live.stage == Stage::Idle => None,
                            Hit::Cancel => Some(Action::Cancel),
                            _ if live.stage == Stage::Transcribing => None,
                            Hit::Stop => Some(Action::Finish(if live.stage == Stage::Review {
                                Choice::Save
                            } else {
                                Choice::Review
                            })),
                            Hit::Copy => Some(Action::Finish(Choice::Copy)),
                            Hit::Paste if live.can_insert => Some(Action::Finish(Choice::Paste)),
                            Hit::Send if live.can_insert => Some(Action::Finish(Choice::Send)),
                            _ => None,
                        };
                    }
                }
            }
            _ => {}
        }
        let expand = (live.stage != Stage::Idle || alert) && !self.folded;
        self.expanded = approach(self.expanded, expand, dt / 0.22);
        let open = ease(self.expanded);
        let r = layout(size, self.position, scale, open);
        if expand && self.expanded < 1. {
            self.cursor = None;
        }
        let hovered = self.cursor.and_then(|(x, y)| locate(x, y, r));
        let hint = now.duration_since(self.still) >= Duration::from_millis(420);
        let glow = hovered == Some(Hit::Orb);
        self.light = approach(self.light, glow, dt / 0.15);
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
        if expand || open < 0.9 {
            self.previous = live.clone();
        }
        art::Art {
            live: &self.previous,
            open,
            hint,
            hover: ease(self.light),
            hovered,
            pressed: self.press.as_ref().map(|p| p.control),
            time,
            reveal: self.reveal,
        }
        .paint(&mut canvas, r.w as f32 / scale, r.h as f32 / scale);
        let animate = (hovered.is_some() && open == 1. && !hint)
            || self.expanded != f32::from(expand)
            || self.light != f32::from(glow)
            || self.reveal < 1.
            || (alert && !self.folded);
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
