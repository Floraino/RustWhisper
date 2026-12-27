use super::*;

pub(super) struct Press {
    pub(super) control: Hit,
    x: i32,
    y: i32,
    origin: Rect,
    moved: bool,
}

impl Bubble {
    pub(super) fn input(
        &mut self,
        event: Event,
        area: Area,
        live: &Live,
        now: Instant,
        r: Rect,
        scale: f32,
    ) -> Option<Action> {
        let size = [area.width, area.height];
        let toast = self.alert_until > now;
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
                    self.press = self.locate(x, y, r, area, scale, now).map(|control| Press {
                        control,
                        x,
                        y,
                        origin: if toast && control == Hit::Orb {
                            layout(size, self.position, scale, 0.)
                        } else {
                            r
                        },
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
                        self.alert_until = now;
                        self.position = place(
                            size,
                            Rect {
                                x: p.origin.x + dx,
                                y: p.origin.y + dy,
                                ..p.origin
                            },
                        );
                    }
                }
                if matches!(event, Event::Up(..))
                    && let Some(p) = self.press.take()
                {
                    if p.moved {
                        action = Some(Action::Position(self.position));
                    } else if self.locate(x, y, r, area, scale, now) == Some(p.control) {
                        action = match p.control {
                            Hit::Orb if live.stage == Stage::Idle => {
                                self.alert_until = now;
                                Some(Action::Start(Target::capture()))
                            }
                            Hit::Orb => {
                                self.folded = false;
                                None
                            }
                            Hit::Fold if toast => {
                                self.alert_until = now;
                                None
                            }
                            Hit::Fold => {
                                self.folded = true;
                                None
                            }
                            _ if live.stage == Stage::Idle => None,
                            Hit::Cancel => Some(Action::Cancel),
                            _ if live.stage == Stage::Transcribing => None,
                            // A bolinha não mostra as sugestões inteiras. A conferência é no painel.
                            _ if live.proposal.is_some() => Some(Action::ShowProposal),
                            Hit::Stop => Some(Action::Finish(if live.stage == Stage::Review {
                                Choice::Save
                            } else {
                                Choice::Review
                            })),
                            Hit::Copy if live.question.is_none() => {
                                Some(Action::Finish(Choice::Copy))
                            }
                            Hit::Paste | Hit::Send
                                if live.note.is_some() || live.question.is_some() =>
                            {
                                Some(Action::Finish(Choice::Save))
                            }
                            Hit::Paste if live.can_insert => Some(Action::Finish(Choice::Paste)),
                            Hit::Send if live.can_insert => Some(Action::Finish(Choice::Send)),
                            _ => None,
                        };
                    }
                }
            }
            _ => {}
        }

        action
    }
    pub(super) fn locate(
        &self,
        x: i32,
        y: i32,
        rect: Rect,
        area: Area,
        scale: f32,
        now: Instant,
    ) -> Option<Hit> {
        if self.alert_until > now {
            return toast::hit(
                (x - area.x - rect.x) as f32 / scale,
                (y - area.y - rect.y) as f32 / scale,
                self.saved,
                rect.h as f32 / scale,
            );
        }
        let w = rect.w as f32 / scale;
        let h = rect.h as f32 / scale;
        let px = (x - area.x - rect.x) as f32 / scale;
        let py = (y - area.y - rect.y) as f32 / scale;
        if (self.previous.note.is_some() || self.previous.question.is_some())
            && w >= 400.
            && ((px - (w - 137.)).abs() - 61.)
                .max(0.)
                .hypot(py - (h - 36.))
                <= 16.
        {
            return Some(Hit::Paste);
        }
        hit(w, h, px, py)
    }
}
