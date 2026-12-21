use super::*;
use egui::{CursorIcon, ResizeDirection as Dir, ViewportCommand as Command};

impl Panel {
    pub(super) fn shell(&mut self, ui: &mut Ui) {
        let screen = ui.max_rect();
        let small = screen.width() < 775.;
        let shown = self.sidebar.unwrap_or(!small);
        let k = motion(ui, ui.id().with("sidebar"), shown, 0.3);
        let width = 192. * k;
        let mut rect = screen.shrink(8.);
        if !small {
            rect.min.x += width;
        }
        ui.painter().rect(
            rect,
            12.,
            ui.visuals().panel_fill,
            Stroke::new(1_f32, border(ui)),
            StrokeKind::Inside,
        );
        let header = Rect::from_min_size(rect.min, vec2(rect.width(), 48.));
        self.header(ui, header, shown);
        let gap = if rect.width() < 695. { 16. } else { 24. };
        let width_body = (rect.width() - 2. * gap).min(976.);
        let x = rect.center().x;
        let body = Rect::from_min_max(
            pos2(x - width_body / 2., header.bottom() + 1.),
            pos2(x + width_body / 2., rect.bottom() - 6.),
        );
        let body = if self.page == Page::Chat {
            Rect::from_min_max(
                pos2(rect.left() + 1., body.top()),
                pos2(rect.right() - 1., body.bottom()),
            )
        } else {
            body
        };
        let mut content = ui.new_child(egui::UiBuilder::new().max_rect(body));
        content.set_clip_rect(body);
        if self.page == Page::Chat {
            self.chat_page(&mut content);
        } else if self.page == Page::Notes {
            content.add_space(12.);
            egui::ScrollArea::vertical()
                .id_salt("avisos-notas")
                .max_height(88.)
                .show(&mut content, |ui| self.alerts(ui));
            self.notebook(&mut content);
        } else {
            egui::ScrollArea::vertical()
                .id_salt((self.page as u8, self.offset))
                .auto_shrink([false, false])
                .show(&mut content, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add_space(19.);
                    self.alerts(ui);
                    match self.page {
                        Page::Home => self.home(ui),
                        Page::Stats => self.statistics(ui),
                        Page::Dictionary => self.vocabulary(ui),
                        Page::Meetings => self.meetings_page(ui),
                        Page::Notes | Page::Chat => unreachable!(),
                    }
                    ui.add_space(32.);
                });
        }
        if width > 0. {
            let left = screen.left() + width - 192.;
            let side = Rect::from_min_size(pos2(left, 0.), vec2(192., screen.height()));
            if small {
                ui.painter()
                    .rect_filled(rect, 12., Color32::from_black_alpha((120. * k) as u8));
                if ui
                    .interact(rect, ui.id().with("dismiss"), egui::Sense::click())
                    .clicked()
                {
                    self.sidebar = Some(false);
                }
            }
            let mut nav = ui.new_child(egui::UiBuilder::new().max_rect(side));
            nav.set_clip_rect(side.intersect(screen));
            nav.painter().rect_filled(side, 0., surface(&nav));
            let drag = nav.interact(
                Rect::from_min_size(side.min, vec2(192., 40.)),
                nav.id().with("side-drag"),
                egui::Sense::drag(),
            );
            if drag.drag_started_by(egui::PointerButton::Primary) {
                nav.ctx().send_viewport_cmd(Command::StartDrag);
            }
            let h = screen.height();
            for (i, (top, name, icon, active)) in [
                (48., "Início", Icon::Home, self.page == Page::Home),
                (82., "Estatísticas", Icon::Stats, self.page == Page::Stats),
                (116., "Chat", Icon::Chat, self.page == Page::Chat),
                (150., "Notas", Icon::Note, self.page == Page::Notes),
                (184., "Reuniões", Icon::Meeting, self.page == Page::Meetings),
                (
                    218.,
                    "Dicionário",
                    Icon::Book,
                    self.page == Page::Dictionary,
                ),
                (h - 117., "Configurações", Icon::Settings, false),
                (h - 83., "Ajuda", Icon::Help, false),
            ]
            .into_iter()
            .enumerate()
            {
                let b = Rect::from_min_size(pos2(left + 8., top), vec2(176., 32.));
                let r = control(&mut nav, b, ("nav", i), name);
                let hover = motion(&nav, r.id, r.hovered(), 0.15);
                let p = nav.painter();
                p.rect_filled(
                    b,
                    6.,
                    if active {
                        selected(&nav)
                    } else {
                        neutral(&nav, 255, 0).gamma_multiply(hover * 0.055)
                    },
                );
                glyph(
                    &nav,
                    icon,
                    b.left_center() + vec2(18., 0.),
                    if active { BLUE } else { muted(&nav) },
                );
                p.text(
                    b.left_center() + vec2(36., 0.),
                    Align2::LEFT_CENTER,
                    name,
                    if active {
                        bold(13.5)
                    } else {
                        FontId::proportional(13.5)
                    },
                    neutral(&nav, 242, 34),
                );
                if r.clicked() {
                    if small {
                        self.sidebar = Some(false);
                    }
                    if self.page == Page::Notes && !self.notes.save() {
                        continue;
                    }
                    match i {
                        0 => self.page = Page::Home,
                        1 => {
                            self.page = Page::Stats;
                            self.send(Action::Refresh);
                        }
                        2 => self.page = Page::Chat,
                        3 => {
                            self.page = Page::Notes;
                            self.notes.ready();
                        }
                        4 => self.open_meeting(None),
                        5 => self.page = Page::Dictionary,
                        6 => self.open(Dialog::Settings),
                        _ => self.open(Dialog::Help),
                    }
                }
            }
            let c = pos2(left + 30., h - 28.);
            nav.painter().circle_filled(c, 14., selected(&nav));
            nav.painter()
                .text(c, Align2::CENTER_CENTER, "RW", bold(10.), accent(&nav));
            nav.painter().text(
                c + vec2(25., 0.),
                Align2::LEFT_CENTER,
                "RustWhisper",
                bold(13.5),
                nav.visuals().text_color(),
            );
            if small
                && icon_button(
                    &mut nav,
                    Rect::from_min_size(pos2(left + 8., 8.), vec2(32., 32.)),
                    "Recolher menu",
                    Icon::Menu,
                )
            {
                self.sidebar = Some(false);
            }
        }
        if self.dialog == Dialog::None {
            resize(ui);
        }
    }

    fn header(&mut self, ui: &mut Ui, bar: Rect, shown: bool) {
        let ctx = ui.ctx().clone();
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let y = bar.center().y;
        let drag = ui.interact(bar, ui.id().with("move"), egui::Sense::click_and_drag());
        if drag.double_clicked() {
            ctx.send_viewport_cmd(Command::Maximized(!max));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(Command::StartDrag);
        }
        ui.painter()
            .hline(bar.x_range(), bar.bottom(), Stroke::new(1_f32, border(ui)));
        let center = |x, w| Rect::from_center_size(pos2(x, y), vec2(w, 32.));
        if icon_button(
            ui,
            center(bar.left() + 28., 32.),
            "Alternar menu lateral",
            Icon::Menu,
        ) {
            self.sidebar = Some(!shown);
        }
        let name = match self.page {
            Page::Home => "Início",
            Page::Stats => "Estatísticas",
            Page::Chat => "Chat",
            Page::Notes => "Notas",
            Page::Meetings => "Reuniões",
            Page::Dictionary => "Dicionário",
        };
        ui.painter().text(
            pos2(bar.left() + 55., y),
            Align2::LEFT_CENTER,
            name,
            bold(14.),
            ui.visuals().text_color(),
        );
        let add_w = if bar.width() >= 620. { 112. } else { 32. };
        let reserve = 236. + add_w + 8.;
        let w = (bar.width() - reserve - 155.).clamp(32., 340.);
        let left = (bar.center().x - w / 2.).min(bar.right() - reserve - w);
        let search = center(left + w / 2., w);
        let key = search_key(self.live.settings.shortcut).name();
        let r = control(
            ui,
            search,
            "search",
            &format!("Pesquisar notas e ditados (Ctrl+{key})"),
        );
        let k = motion(ui, r.id, r.hovered(), 0.15);
        ui.painter().rect(
            search,
            16.,
            surface(ui),
            Stroke::new(1_f32, if k > 0.6 { muted(ui) } else { border(ui) }),
            StrokeKind::Inside,
        );
        glyph(
            ui,
            Icon::Search,
            search.left_center() + vec2(if w > 40. { 21. } else { 16. }, 0.),
            muted(ui),
        );
        if w > 145. {
            ui.painter().text(
                search.left_center() + vec2(38., 0.),
                Align2::LEFT_CENTER,
                if w > 275. {
                    "Pesquisar notas e ditados…"
                } else {
                    "Pesquisar…"
                },
                FontId::proportional(13.),
                muted(ui),
            );
            if w > 235. {
                let chip = center(search.right() - 38., 52.);
                ui.painter()
                    .rect_filled(chip.shrink2(vec2(0., 7.)), 10., neutral(ui, 38, 231));
                ui.painter().text(
                    chip.center(),
                    Align2::CENTER_CENTER,
                    format!("Ctrl + {key}"),
                    bold(10.),
                    muted(ui),
                );
            }
        }
        if r.clicked() {
            self.open(Dialog::Search);
        }
        let add = center(search.right() + 12. + add_w / 2., add_w);
        let new = control(ui, add, "nova-nota", "Nova nota").on_hover_text("Nova nota");
        let k = motion(ui, new.id, new.hovered(), 0.15);
        ui.painter().rect(
            add,
            16.,
            surface(ui),
            Stroke::new(1_f32, if k > 0.6 { muted(ui) } else { border(ui) }),
            StrokeKind::Inside,
        );
        let c = add.left_center() + vec2(if add_w > 40. { 20. } else { 16. }, 0.);
        for d in [vec2(0., 5.), vec2(5., 0.)] {
            ui.painter()
                .line_segment([c - d, c + d], Stroke::new(1.4_f32, muted(ui)));
        }
        if add_w > 40. {
            ui.painter().text(
                c + vec2(13., 0.),
                Align2::LEFT_CENTER,
                "Nova nota",
                bold(13.),
                ui.visuals().text_color(),
            );
        }
        if new.clicked() {
            self.new_note("");
        }
        let mic = center(add.right() + 52., 88.);
        let record = self.live.stage == Stage::Idle;
        let playing = self.live.playing.is_some();
        let meeting = self.live.meeting.id.is_some();
        let text = if meeting {
            "Reunião"
        } else if playing {
            "Parar"
        } else if record {
            "Ditar"
        } else {
            "Ditado"
        };
        let r = control(ui, mic, ("dictate", text), text);
        ui.painter().rect(
            mic,
            16.,
            if r.hovered() {
                selected(ui)
            } else {
                surface(ui)
            },
            Stroke::new(1_f32, border(ui)),
            StrokeKind::Inside,
        );
        glyph(
            ui,
            if meeting {
                Icon::Meeting
            } else if playing {
                Icon::Stop
            } else {
                Icon::Mic
            },
            mic.left_center() + vec2(if meeting { 15. } else { 20. }, 0.),
            if record && !meeting {
                ui.visuals().text_color()
            } else {
                BLUE
            },
        );
        ui.painter().text(
            mic.center() + vec2(if meeting { 11. } else { 9. }, 0.),
            Align2::CENTER_CENTER,
            text,
            bold(13.),
            ui.visuals().text_color(),
        );
        if r.clicked() {
            if meeting {
                self.open_meeting(None);
                return;
            }
            if playing {
                self.send(Action::Voice(crate::controller::Voice::Stop));
                return;
            }
            if self.live.question.is_some() {
                self.page = Page::Chat;
            } else if record && self.page == Page::Chat {
                self.start_question();
            } else if record
                && self.page == Page::Notes
                && !self.notes.show_list
                && let Some(id) = self.notes.id()
            {
                if self.notes.save() {
                    self.send(Action::StartField(id));
                }
            } else if self.live.note.is_none() {
                if record {
                    self.send(Action::Start(None));
                }
                self.page = Page::Home;
            }
        }
        let speed = ui.style().animation_time;
        let close = if self.controller.desktop.can_hide() {
            if cfg!(target_os = "macos") {
                "Ocultar na barra de menus"
            } else {
                "Ocultar na bandeja"
            }
        } else {
            "Fechar"
        };
        for (idx, name) in [
            "Minimizar",
            if max { "Restaurar" } else { "Maximizar" },
            close,
        ]
        .iter()
        .enumerate()
        {
            let c = pos2(bar.right() - 101. + idx as f32 * 36., y);
            let rect = Rect::from_center_size(c, vec2(32., 32.));
            let r = control(ui, rect, idx, name).on_hover_text(*name);
            let amount = if speed > 0. {
                ctx.animate_bool_with_time(r.id, r.hovered(), 0.12)
            } else {
                f32::from(r.hovered())
            };
            let color = if idx == 2 {
                Color32::from_rgb(190, 49, 60)
            } else {
                border(ui)
            };
            ui.painter()
                .rect_filled(rect, 7., color.gamma_multiply(amount));
            let stroke = Stroke::new(
                1.35_f32,
                if idx == 2 && r.hovered() {
                    Color32::WHITE
                } else {
                    muted(ui)
                },
            );
            let diagonal = |h: f32| {
                ui.painter()
                    .line_segment([c + vec2(-5., -h), c + vec2(5., h)], stroke)
            };
            match idx {
                0 => {
                    diagonal(0.);
                }
                1 => {
                    let rect = Rect::from_center_size(c, vec2(11., 11.));
                    if max {
                        ui.painter().rect_stroke(
                            rect.translate(vec2(2., -2.)),
                            2.,
                            stroke,
                            StrokeKind::Inside,
                        );
                        ui.painter().rect_filled(
                            rect.translate(vec2(-1., 1.)),
                            2.,
                            ui.visuals().panel_fill,
                        );
                    }
                    ui.painter()
                        .rect_stroke(rect, 2., stroke, StrokeKind::Inside);
                }
                _ => {
                    diagonal(5.);
                    diagonal(-5.);
                }
            }
            if r.clicked() {
                if self.binding {
                    self.finish_binding(None);
                }
                match idx {
                    0 => ctx.send_viewport_cmd(Command::Minimized(true)),
                    1 => ctx.send_viewport_cmd(Command::Maximized(!max)),
                    _ => self.close_panel(&ctx),
                }
            }
        }
    }
}

pub(super) fn resize(ui: &mut Ui) {
    let rect = ui.max_rect();
    let Some(pt) = ui.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    if ui.input(|i| i.viewport().maximized == Some(true)) {
        return;
    }
    let side = |a: f32, b: f32| {
        if a < 6. {
            -1
        } else if b < 6. {
            1
        } else {
            0
        }
    };
    let (dir, cursor) = match (
        side(pt.x - rect.left(), rect.right() - pt.x),
        side(pt.y - rect.top(), rect.bottom() - pt.y),
    ) {
        (-1, -1) => (Dir::NorthWest, CursorIcon::ResizeNwSe),
        (-1, 1) => (Dir::SouthWest, CursorIcon::ResizeNeSw),
        (1, -1) => (Dir::NorthEast, CursorIcon::ResizeNeSw),
        (1, 1) => (Dir::SouthEast, CursorIcon::ResizeNwSe),
        (-1, 0) => (Dir::West, CursorIcon::ResizeHorizontal),
        (1, 0) => (Dir::East, CursorIcon::ResizeHorizontal),
        (0, -1) => (Dir::North, CursorIcon::ResizeVertical),
        (0, 1) => (Dir::South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ui.ctx().set_cursor_icon(cursor);
    if ui.input(|i| i.pointer.primary_pressed()) {
        ui.ctx().send_viewport_cmd(Command::BeginResize(dir));
    }
}
