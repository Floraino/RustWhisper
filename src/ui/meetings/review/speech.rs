use super::*;

pub(super) const PAGE: usize = 60;

impl Review {
    pub(super) fn speech(&mut self, ui: &mut Ui, db: &History, ready: bool) -> Result<()> {
        let r = self.record.as_ref().unwrap();
        if r.labels.is_empty() {
            ui.label("Nenhuma fala transcrita nesta reunião.");
            return Ok(());
        }
        let pages = r.labels.len().div_ceil(PAGE);
        ui.horizontal_wrapped(|ui| {
            if ui.checkbox(&mut self.original, "Ver original").changed() {
                self.rename = None;
            }
            if ui.button("Copiar transcrição").clicked() {
                ui.ctx().copy_text(if self.original {
                    r.note.transcript.clone()
                } else {
                    r.transcript()
                });
            }
            if pages > 1 {
                if ui
                    .add_enabled(self.page > 0, egui::Button::new("Anterior"))
                    .clicked()
                {
                    self.page -= 1;
                }
                ui.label(format!("{} de {pages}", self.page + 1));
                if ui
                    .add_enabled(self.page + 1 < pages, egui::Button::new("Próxima"))
                    .clicked()
                {
                    self.page += 1;
                }
            }
        });
        let hint = if self.original {
            "Canais e falas originais. Desmarque para editar quem falou."
        } else if r.labels.iter().all(String::is_empty) {
            "Sem identificação automática. Use “Identificar” para dar nome às falas."
        } else {
            "Cada trecho mostra a voz predominante. Se duas pessoas falarem juntas, confira os nomes."
        };
        ui.label(RichText::new(hint).color(muted(ui)));
        ui.add_space(10.);
        let mut applying = None;
        let mut close = false;
        for (i, row) in r
            .note
            .transcript
            .lines()
            .enumerate()
            .skip(self.page * PAGE)
            .take(PAGE)
        {
            let Some((stamp, tail)) = row.split_once("] ") else {
                ui.label(row);
                continue;
            };
            let Some((channel, phrase)) = tail.split_once(" · ") else {
                ui.label(row);
                continue;
            };
            let name = &r.labels[i];
            let target = self.target == Some(i);
            let response = ui
                .push_id(i, |ui| {
                    let mut frame = card(ui).inner_margin(14);
                    if target {
                        frame = frame
                            .fill(selected(ui))
                            .stroke(Stroke::new(1_f32, accent(ui)));
                    }
                    frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(stamp.trim_start_matches('['))
                                    .color(accent(ui))
                                    .size(13.),
                            );
                            if !self.original && !name.is_empty() {
                                ui.strong(name);
                            }
                            ui.label(RichText::new(channel).color(muted(ui)));
                            if !self.original
                                && ready
                                && ui
                                    .small_button(if name.is_empty() {
                                        "Identificar"
                                    } else {
                                        "Editar pessoa"
                                    })
                                    .clicked()
                            {
                                self.rename = Some((i, name.clone()));
                            }
                        });
                        ui.add_space(4.);
                        ui.label(RichText::new(phrase).size(16.));
                        if ready
                            && let Some((idx, input)) = &mut self.rename
                            && *idx == i
                        {
                            ui.add_space(8.);
                            let label = ui.strong("Nome nesta reunião");
                            ui.add(
                                egui::TextEdit::singleline(input)
                                    .id_salt(("meeting-person", r.note.id, i))
                                    .desired_width(235.)
                                    .char_limit(80),
                            )
                            .labelled_by(label.id);
                            let mut others = std::collections::BTreeSet::new();
                            ui.horizontal_wrapped(|ui| {
                                for other in &r.labels {
                                    if other != name
                                        && !other.is_empty()
                                        && others.insert(other)
                                        && ui.selectable_label(input == other, other).clicked()
                                    {
                                        input.clone_from(other);
                                    }
                                }
                            });
                            let merge = others.iter().any(|n| n.as_str() == input.trim());
                            ui.horizontal_wrapped(|ui| {
                                if !name.is_empty()
                                    && ui
                                        .button(if merge {
                                            "Juntar todas as falas"
                                        } else {
                                            "Renomear em todas"
                                        })
                                        .clicked()
                                {
                                    applying = Some((i, input.clone(), true));
                                }
                                if ui.button("Só esta fala").clicked() {
                                    applying = Some((i, input.clone(), false));
                                }
                                if ui.button("Cancelar").clicked() {
                                    close = true;
                                }
                            });
                        }
                    });
                })
                .response;
            if target && self.scroll {
                response.scroll_to_me(Some(Align::Center));
                self.scroll = false;
            }
            ui.add_space(7.);
        }
        if close {
            self.rename = None;
        }
        if let Some((i, name, group)) = applying {
            let id = r.note.id;
            db.speakers(id, &r.relabel(i, &name, group)?)?;
            self.record = Some(db.insight(id)?);
            self.rename = None;
        }
        Ok(())
    }

    pub(super) fn chat(
        &mut self,
        ui: &mut Ui,
        db: &History,
        ready: bool,
        local: bool,
    ) -> Result<()> {
        let r = self.record.as_ref().unwrap();
        let id = r.note.id;
        let rows: Vec<_> = r.note.transcript.lines().collect();
        let mut ask = false;
        let mut cloud = false;
        let question_id = egui::Id::new(("meeting-question", id));
        let frame = card(ui).inner_margin(16);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            let label = ui.label(title("Perguntar sobre a reunião", 17.));
            ui.label(
                RichText::new(if rows.is_empty() {
                    "Não há falas para consultar."
                } else if !local {
                    "O Qwen local está indisponível. A nuvem exige confirmação."
                } else {
                    "A resposta usa as falas da reunião. Clique em um horário para ver o original."
                })
                .color(muted(ui)),
            );
            ui.add_space(9.);
            ui.add_enabled_ui(ready && !rows.is_empty(), |ui| {
                let field = ui
                    .add(
                        egui::TextEdit::singleline(&mut self.question)
                            .id(question_id)
                            .hint_text("O que ficou decidido?")
                            .margin(Margin::symmetric(10, 8))
                            .desired_width(f32::INFINITY),
                    )
                    .labelled_by(label.id);
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.horizontal_wrapped(|ui| {
                    let valid = !self.question.trim().is_empty();
                    ask = ui
                        .add_enabled(
                            local && valid,
                            egui::Button::new("Perguntar no dispositivo"),
                        )
                        .clicked()
                        || (enter && local && valid);
                    cloud = ui
                        .add_enabled(valid, egui::Button::new("Perguntar na nuvem…"))
                        .clicked();
                });
            });
        });
        if cloud {
            self.preview(true, notes::selected_route()?)?;
            return Ok(());
        }
        let mut jump = None;
        if !self.answers.is_empty() {
            ui.add_space(14.);
            ui.horizontal_wrapped(|ui| {
                ui.strong("Perguntas recentes");
                if ready && !self.clear && ui.button("Limpar perguntas").clicked() {
                    self.clear = true;
                }
            });
            if self.clear && ready {
                let mut remove = false;
                ui.horizontal_wrapped(|ui| {
                    ui.label("Apagar todas as perguntas e respostas desta reunião?");
                    remove = ui.button("Apagar todas").clicked();
                    if ui.button("Cancelar").clicked() {
                        self.clear = false;
                    }
                });
                if remove {
                    db.clear_questions(id)?;
                    self.answers.clear();
                    self.question.clear();
                    egui::text_edit::TextEditState::default().store(ui.ctx(), question_id);
                    self.clear = false;
                }
            }
        }
        for (i, a) in self.answers.iter().enumerate() {
            ui.add_space(10.);
            ui.push_id(i, |ui| {
                card(ui).inner_margin(16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(title(&a.question, 16.));
                    ui.add_space(6.);
                    ui.label(RichText::new(&a.answer).size(15.));
                    if !a.sources.is_empty() {
                        ui.add_space(7.);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Falas").color(muted(ui)));
                            for &index in &a.sources {
                                if let Some(row) = rows.get(index)
                                    && let Some((label, _)) = row.split_once(" · ")
                                    && ui.link(label).on_hover_text(*row).clicked()
                                {
                                    jump = Some(index);
                                }
                            }
                        });
                    }
                });
            });
        }
        if let Some(index) = jump {
            self.jump(index);
        }
        if ask {
            self.launch(ui.ctx(), true, None);
        }
        Ok(())
    }
}
