use super::*;

impl Panel {
    pub(super) fn active_meeting(&mut self, ui: &mut Ui) {
        let v = self.live.meeting.clone();
        let id = v.id.unwrap();
        card(ui).inner_margin(18).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(title(&v.title, 19.));
                let state = if v.finishing {
                    "Salvando…"
                } else if v.paused {
                    "Em pausa"
                } else {
                    "Ao vivo"
                };
                ui.label(
                    RichText::new(format!("{state}   {}", elapsed(v.seconds))).color(accent(ui)),
                );
            });
            ui.add_space(10.);
            for (i, ch) in [Channel::Mic, Channel::Pc].iter().enumerate() {
                if !v.enabled[i] {
                    continue;
                }
                let width = (ui.available_width() - 206.).clamp(60., 400.);
                ui.horizontal_wrapped(|ui| {
                    ui.allocate_ui_with_layout(
                        vec2(93., 24.),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_min_width(93.);
                            ui.label(ch.label());
                        },
                    );
                    let (r, _) = ui.allocate_exact_size(vec2(width, 5.), egui::Sense::hover());
                    let level = if !self.controller.desktop.motion {
                        v.levels[i]
                    } else {
                        ui.ctx().animate_value_with_time(
                            ui.id().with(("level", i)),
                            v.levels[i],
                            ui.style().animation_time.min(0.08),
                        )
                    };
                    ui.painter().rect_filled(r, 3., border(ui));
                    ui.painter().rect_filled(
                        Rect::from_min_size(r.min, vec2(width * level, 5.)),
                        3.,
                        BLUE,
                    );
                    let text = if v.muted[i] { "Ativar" } else { "Silenciar" };
                    if ui
                        .add_enabled(!v.finishing, egui::Button::new(text))
                        .on_hover_text(format!("{text} {}", ch.label()))
                        .clicked()
                    {
                        self.send(Action::Meeting(Command::Mute(i)));
                    }
                });
            }
            ui.add_space(12.);
            ui.horizontal_wrapped(|ui| {
                if !v.finishing {
                    if ui
                        .button(if v.paused { "Retomar" } else { "Pausar" })
                        .clicked()
                    {
                        self.send(Action::Meeting(Command::Pause));
                    }
                    if ui.button("Encerrar reunião").clicked() {
                        self.send(Action::Meeting(Command::Stop));
                    }
                }
                if ui.button("Fazer anotações").clicked() {
                    self.visit_note(id);
                }
            });
            if !v.warning.is_empty() {
                ui.label(&v.warning);
            }
        });
        ui.add_space(18.);
        ui.label(title("Transcrição", 16.));
        ui.add_space(6.);
        if self.meetings.transcript.is_empty() {
            ui.label("Aguardando o primeiro trecho de fala…");
        } else {
            egui::ScrollArea::vertical()
                .id_salt(("ao-vivo", id))
                .max_height((ui.available_height() - 24.).max(144.))
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    card(ui).inner_margin(16).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for (index, row) in self.meetings.transcript.lines().enumerate() {
                            if index > 0 {
                                ui.add_space(12.);
                                line(ui);
                                ui.add_space(12.);
                            }
                            if let Some((when, text)) = row.split_once(" · ") {
                                ui.label(RichText::new(when).color(muted(ui)).size(13.));
                                ui.add_space(4.);
                                ui.label(RichText::new(text).size(16.));
                            } else {
                                ui.label(row);
                            }
                        }
                    });
                });
        }
    }

    pub(super) fn meeting_history(&mut self, ui: &mut Ui) {
        let db = self.notes.db.as_ref().unwrap();
        let Ok(rows) = db.meetings() else {
            ui.label("Não consegui ler as reuniões.");
            return;
        };
        if rows.is_empty() {
            ui.label(title("Nenhuma reunião ainda", 18.));
            ui.label("Suas reuniões vão aparecer aqui e em Notas.");
            return;
        }
        let mut review = None;
        let mut visit = None;
        let mut message = None;
        let m = &mut self.meetings;
        ui.add(
            egui::TextEdit::singleline(&mut m.filter)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(12, 8))
                .hint_text("Pesquisar pelo título da reunião"),
        );
        ui.add_space(12.);
        let filter = m.filter.trim().to_lowercase();
        let mut matches = 0;
        for row in rows
            .iter()
            .filter(|row| row.title.to_lowercase().contains(&filter))
        {
            matches += 1;
            ui.push_id(row.note, |ui| {
                card(ui).inner_margin(15).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(title(notes::display(&row.title), 16.));
                    let state = match row.status {
                        Status::Interrupted => "Interrompida",
                        Status::Active => "Em andamento",
                        Status::Completed => "Concluída",
                    };
                    ui.label(
                        RichText::new(format!(
                            "{}    ·    {}    ·    {state}",
                            row.stamp,
                            elapsed(row.seconds)
                        ))
                        .color(muted(ui)),
                    );
                    ui.add_space(6.);
                    ui.horizontal_wrapped(|ui| {
                        if row.status != Status::Active && ui.button("Ver reunião").clicked() {
                            review = Some(row.note);
                        }
                        if ui.button("Abrir nota").clicked() {
                            visit = Some(row.note);
                        }
                        let expanded = m.clips == Some(row.note);
                        if ui.selectable_label(expanded, "Áudio").clicked() {
                            m.leave();
                            m.clips = (!expanded).then_some(row.note);
                        }
                    });
                    if m.clips == Some(row.note) {
                        ui.add_space(8.);
                        let Ok(clips) = db.meeting_clips(row.note) else {
                            ui.label("Não consegui consultar os trechos.");
                            return;
                        };
                        if clips.is_empty() {
                            ui.label("Nenhum áudio guardado.");
                            return;
                        }
                        if m.playing.is_some() {
                            if m.player.playing() {
                                ui.ctx().request_repaint_after(Duration::from_millis(160));
                            } else {
                                m.playing = None;
                                m.player.stop();
                            }
                        }
                        egui::ScrollArea::vertical()
                            .max_height(145.)
                            .show(ui, |ui| {
                                for clip in clips {
                                    let playing = m.playing == Some(clip.id);
                                    if ui
                                        .button(format!(
                                            "{}  ·  {}  ·  {}",
                                            if playing { "Parar" } else { "Ouvir" },
                                            elapsed(clip.at),
                                            clip.channel.label()
                                        ))
                                        .clicked()
                                    {
                                        m.player.stop();
                                        m.playing = None;
                                        if !playing {
                                            if db
                                                .meeting_audio(clip.id)
                                                .and_then(|wav| m.player.play(wav))
                                                .is_ok()
                                            {
                                                m.playing = Some(clip.id);
                                                ui.ctx().request_repaint();
                                            } else {
                                                message = Some("Não consegui tocar este trecho.");
                                            }
                                        }
                                    }
                                }
                            });
                        if m.deleting {
                            ui.label(
                                "Apagar o áudio da reunião? A nota e a transcrição serão mantidas.",
                            );
                            ui.horizontal(|ui| {
                                if ui.button("Cancelar").clicked() {
                                    m.deleting = false;
                                }
                                if ui.button("Apagar áudio").clicked() {
                                    m.leave();
                                    if db.clear_meeting_audio(row.note).is_err() {
                                        message = Some("Não consegui apagar o áudio.");
                                    }
                                }
                            });
                        } else if ui.button("Excluir trechos de áudio").clicked() {
                            m.deleting = true;
                        }
                    }
                });
            });
            ui.add_space(8.);
        }
        if matches == 0 {
            ui.label("Nenhuma reunião com esse título.");
        }
        if let Some(msg) = message {
            self.notify(msg);
        }
        if let Some(id) = review {
            self.view_summary(id);
        }
        if let Some(id) = visit {
            self.visit_note(id);
        }
    }
}
