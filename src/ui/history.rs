use super::*;

#[derive(Default)]
pub(super) struct Search {
    pub query: String,
    pub entries: Vec<Entry>,
    pub notes: Vec<rustwhisper::history::notes::Summary>,
    pub offset: usize,
    pub waiting: bool,
    focus: bool,
    deadline: Option<Instant>,
}

impl Search {
    pub fn new() -> Self {
        Self {
            focus: true,
            waiting: true,
            ..Default::default()
        }
    }
}

pub(super) fn local_date(iso: &str) -> String {
    let mut parts = iso.split('-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(year), Some(month), Some(day)) => format!("{day}/{month}/{year}"),
        _ => String::new(),
    }
}

fn show_original(ui: &mut Ui, text: &str) {
    egui::CollapsingHeader::new(title("Ver original", 13.5).color(accent(ui))).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(28., 28.), egui::Sense::hover());
            let id = ui.id().with("original-copy");
            let copied = ui
                .data(|d| d.get_temp::<Instant>(id))
                .is_some_and(|t| t.elapsed() < Duration::from_millis(1450));
            if icon_button(
                ui,
                rect,
                "Copiar original",
                if copied { Icon::Check } else { Icon::Copy },
            ) {
                ui.ctx().copy_text(text.to_owned());
                ui.data_mut(|d| d.insert_temp(id, Instant::now()));
                ui.ctx().request_repaint_after(Duration::from_millis(1500));
            }
            ui.add(
                egui::Label::new(RichText::new(text).color(muted(ui)))
                    .selectable(true)
                    .wrap(),
            );
        });
    });
}

impl Panel {
    pub(super) fn search_dialog(&mut self, ui: &mut Ui, height: f32) {
        Frame::new().inner_margin(16).show(ui, |ui| {
            let w = ui.available_width();
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(22., 32.), egui::Sense::hover());
                glyph(ui, Icon::Search, r.center(), muted(ui));
                let response = ui.add_sized(
                    vec2(w - 75., 32.),
                    egui::TextEdit::singleline(&mut self.search.query)
                        .font(FontId::proportional(16.))
                        .frame(false)
                        .char_limit(300)
                        .hint_text("Pesquisar notas e ditados…"),
                );
                if std::mem::take(&mut self.search.focus) {
                    response.request_focus();
                }
                if response.changed() {
                    self.search.offset = 0;
                    self.search.entries.clear();
                    self.search.notes.clear();
                    self.search.waiting = true;
                    self.search.deadline = Some(Instant::now() + Duration::from_millis(130));
                    self.confirming = None;
                }
                if let Some(at) = self.search.deadline {
                    if Instant::now() >= at {
                        self.search.deadline = None;
                        self.send(Action::Find(Some(self.search.query.clone()), 0));
                    } else {
                        ui.ctx()
                            .request_repaint_after(at.saturating_duration_since(Instant::now()));
                    }
                }
                let (rect, _) = ui.allocate_exact_size(vec2(32., 32.), egui::Sense::hover());
                if icon_button(ui, rect, "Fechar busca", Icon::Close) {
                    self.open(Dialog::None);
                }
            });
            line(ui);
            if !self.feedback.is_empty() {
                ui.label(&self.feedback);
            }
            ui.add_space(8.);
            egui::ScrollArea::vertical()
                .id_salt(("results", self.search.offset, &self.search.query))
                .max_height(height - 85.)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if self.search.waiting {
                        ui.label(RichText::new("Pesquisando…").color(muted(ui)));
                    } else {
                        if !self.search.notes.is_empty() && self.search.offset == 0 {
                            ui.label(title("Notas", 14.));
                            let mut open = None;
                            egui::ScrollArea::vertical()
                                .max_height(146.)
                                .id_salt("notas")
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    for n in &self.search.notes {
                                        let label = format!(
                                            "{}    ·    {}",
                                            notes::display(&n.title),
                                            n.stamp
                                        );
                                        if ui.add(egui::Button::new(label).truncate()).clicked() {
                                            open = Some(n.id);
                                        }
                                    }
                                });
                            if let Some(id) = open {
                                self.visit_note(id);
                                return;
                            }
                            ui.add_space(8.);
                            line(ui);
                            ui.label(title("Ditados", 14.));
                        }
                        self.feed(ui, true);
                    }
                });
        });
    }

    pub(super) fn feed(&mut self, ui: &mut Ui, searching: bool) {
        let entries = if searching {
            &self.search.entries
        } else {
            &self.entries
        };
        let offset = if searching {
            self.search.offset
        } else {
            self.offset
        };
        let width = ui.available_width();
        let today = local_date(&self.stats.today);
        let yesterday = self
            .stats
            .days
            .iter()
            .rev()
            .nth(1)
            .map(|d| local_date(&d.date))
            .unwrap_or_default();
        let mut create = None;
        let mut delete = None;
        let mut play = None;
        let mut compare = None;
        if entries.is_empty() {
            let message = if searching && !self.search.query.is_empty() {
                "Nenhum ditado encontrado."
            } else if offset > 0 {
                "Fim do histórico."
            } else {
                "Seu primeiro ditado aparecerá aqui."
            };
            card(ui).inner_margin(20).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(message).color(muted(ui)));
            });
        }
        let mut start = 0;
        while start < entries.len() {
            let day = entries[start]
                .stamp
                .split_whitespace()
                .next()
                .unwrap_or_default();
            let n = entries[start..]
                .iter()
                .take_while(|e| e.stamp.starts_with(day))
                .count()
                .max(1);
            let name = if day == today {
                "Hoje"
            } else if day == yesterday {
                "Ontem"
            } else {
                day
            };
            ui.label(RichText::new(name).size(14.).color(muted(ui)));
            ui.add_space(5.);
            card(ui).show(ui, |ui| {
                ui.set_width(width - 2.);
                for (idx, e) in entries[start..start + n].iter().enumerate() {
                    if idx > 0 {
                        line(ui);
                    }
                    ui.push_id(e.id, |ui| {
                        Frame::new()
                            .inner_margin(Margin::symmetric(16, 10))
                            .show(ui, |ui| {
                                let w = ui.available_width();
                                let (head, _) =
                                    ui.allocate_exact_size(vec2(w, 28.), egui::Sense::hover());
                                let clock = e.stamp.split_whitespace().nth(1).unwrap_or("");
                                ui.painter().text(
                                    head.left_center(),
                                    Align2::LEFT_CENTER,
                                    clock,
                                    FontId::proportional(13.),
                                    muted(ui),
                                );
                                if self.confirming == Some(e.id) {
                                    let label = if e.has_audio {
                                        "Excluir texto e áudio"
                                    } else if e.original.is_some() {
                                        "Excluir as duas versões"
                                    } else {
                                        "Excluir texto"
                                    };
                                    ui.scope_builder(
                                        egui::UiBuilder::new()
                                            .max_rect(head)
                                            .layout(Layout::right_to_left(Align::Center)),
                                        |ui| {
                                            if ui.button("Cancelar").clicked() {
                                                self.confirming = None;
                                            }
                                            if ui
                                                .add_enabled(
                                                    self.live.stage == Stage::Idle,
                                                    egui::Button::new(label),
                                                )
                                                .clicked()
                                            {
                                                delete = Some(e.id);
                                            }
                                        },
                                    );
                                } else {
                                    let trash = Rect::from_center_size(
                                        head.right_center() - vec2(14., 0.),
                                        vec2(28., 28.),
                                    );
                                    let copy = trash.translate(vec2(-32., 0.));
                                    if self.live.stage == Stage::Idle
                                        && icon_button(
                                            ui,
                                            copy.translate(vec2(-32., 0.)),
                                            "Transformar em nota",
                                            Icon::Note,
                                        )
                                    {
                                        create = Some(e.text.clone());
                                    }
                                    let copied = self.copied.is_some_and(|(id, t)| {
                                        id == e.id && t.elapsed() < Duration::from_millis(1450)
                                    });
                                    if icon_button(
                                        ui,
                                        copy,
                                        "Copiar ditado",
                                        if copied { Icon::Check } else { Icon::Copy },
                                    ) {
                                        ui.ctx().copy_text(e.text.clone());
                                        self.copied = Some((e.id, Instant::now()));
                                        ui.ctx().request_repaint_after(Duration::from_millis(1500));
                                    }
                                    if self.live.stage == Stage::Idle
                                        && icon_button(ui, trash, "Excluir ditado", Icon::Trash)
                                    {
                                        self.confirming = Some(e.id);
                                    }
                                }
                                ui.add(
                                    egui::Label::new(RichText::new(&e.text).size(16.))
                                        .selectable(true)
                                        .wrap(),
                                );
                                if let Some(original) = &e.original {
                                    show_original(ui, original);
                                }
                                if e.has_audio && self.live.meeting.can_start(self.live.stage) {
                                    ui.add_space(5.);
                                    ui.horizontal_wrapped(|ui| {
                                        let playing = self.live.playing == Some(e.id);
                                        let label = if playing { "Parar áudio" } else { "Ouvir" };
                                        if ui
                                            .push_id(playing, |ui| ui.button(label))
                                            .inner
                                            .clicked()
                                        {
                                            play = Some(if playing {
                                                crate::controller::Voice::Stop
                                            } else {
                                                crate::controller::Voice::Play(e.id)
                                            });
                                        }
                                        if ui.link("Transcrever novamente").clicked() {
                                            compare = Some((e.id, e.text.clone()));
                                        }
                                    });
                                }
                            });
                    });
                }
            });
            start += n;
            ui.add_space(12.);
        }
        let has_more = entries.len() == 50;
        if let Some(text) = create {
            self.new_note(&text);
            return;
        }
        if let Some(action) = play {
            self.send(Action::Voice(action));
        }
        if let Some((id, before)) = compare {
            self.open(Dialog::Compare);
            self.comparison = Some(compare::Comparison {
                id,
                before,
                cancel: Default::default(),
                model: crate::controller::CompareModel::Whisper(self.live.settings.model),
                pending: None,
                after: None,
            });
        }
        let mut go = None;
        ui.horizontal(|ui| {
            if offset > 0 && ui.button("Mais recentes").clicked() {
                go = Some(offset.saturating_sub(50));
            }
            if has_more && ui.button("Mais antigos").clicked() {
                go = Some(offset + 50);
            }
        });
        if let Some(offset) = go {
            self.confirming = None;
            let q = if searching {
                self.search.waiting = true;
                self.search.offset = offset;
                Some(self.search.query.clone())
            } else {
                None
            };
            self.send(Action::Find(q, offset));
        }
        if let Some(id) = delete {
            self.confirming = None;
            self.send(Action::Delete(id));
        }
    }
}

#[test]
fn dates_use_brazilian_order() {
    assert_eq!(local_date("2024-02-29"), "29/02/2024");
    assert!(local_date("").is_empty());
}

#[test]
fn keyboard_opens_and_copies_the_original() {
    use egui::{Key, OutputCommand, RawInput};

    let text =
        "Frase artificial longa para testar a quebra de linha em espaços estreitos.\nOutra linha.";
    for (dark, width) in [(false, 340.), (true, 580.)] {
        let ctx = egui::Context::default();
        fonts(&ctx);
        apply(&ctx, dark, false);
        let press = |key| {
            let mut input = RawInput::default();
            input.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
            ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        show_original(ui, text);
                        assert!(ui.min_rect().width() <= width);
                    });
                });
            })
            .platform_output
            .commands
        };
        for key in [Key::Tab, Key::Enter, Key::Tab] {
            assert!(press(key).is_empty());
        }
        assert_eq!(press(Key::Enter), [OutputCommand::CopyText(text.into())]);
    }
}
