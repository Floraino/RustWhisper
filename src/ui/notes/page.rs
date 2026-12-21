use super::*;

impl Preview {
    pub(in crate::ui) fn show(&self, ui: &mut Ui, name: &str, question: bool) -> Option<bool> {
        ui.label(title(name, 18.));
        ui.label(format!("Destino · {}", self.route.label()));
        ui.label(self.route.detail());
        if !self.route.free() {
            ui.label("O serviço pode cobrar por cada parte enviada.");
        }
        if self.messages.len() > 1 {
            ui.label(format!(
                "O texto será enviado em {} partes, com as mesmas instruções.",
                self.messages.len()
            ));
        }
        let mut choice = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button("Cancelar").clicked() {
                choice = Some(false);
            }
            if ui.button("Confirmar envio").clicked() {
                choice = Some(true);
            }
        });
        line(ui);
        egui::ScrollArea::vertical()
            .id_salt(("preview", self.id, name))
            .max_height(ui.available_height().min(430.))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.strong("Instruções");
                ui.label(self.messages[0][0]["content"].as_str().unwrap());
                for (index, pair) in self.messages.iter().enumerate() {
                    line(ui);
                    if self.messages.len() > 1 {
                        ui.strong(format!("Parte {}", index + 1));
                    }
                    let text = pair[1]["content"].as_str().unwrap();
                    if question && let Ok(data) = serde_json::from_str::<serde_json::Value>(text) {
                        ui.strong(data["pergunta"].as_str().unwrap());
                        for speech in data["falas"].as_array().unwrap() {
                            ui.label(format!(
                                "{} · {}",
                                speech["pessoa"].as_str().unwrap(),
                                speech["fala"].as_str().unwrap()
                            ));
                        }
                    } else {
                        ui.label(text);
                    }
                }
            });
        choice
    }
}

impl Panel {
    pub(in crate::ui) fn notebook(&mut self, ui: &mut Ui) {
        ui.visuals_mut().selection.bg_fill = selected(ui);
        if !self.notes.ready() {
            ui.label("Não consegui abrir as notas.");
            if ui.button("Tentar novamente").clicked() {
                self.notes.ready();
            }
            return;
        }
        if let Some(error) = self.notes.error {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(ui.visuals().error_fg_color, error);
                if self.notes.dirty.is_some() && ui.button("Tentar salvar").clicked() {
                    self.notes.save();
                }
                if self.notes.dirty.is_none() && ui.button("Fechar").clicked() {
                    self.notes.error = None;
                }
            });
        }
        if self.live.note.is_some() && self.live.stage != Stage::Idle {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(title("Ditando na nota", 19.));
                self.recorder(ui);
            });
            return;
        }
        if let Some(preview) = &self.notes.preview {
            match preview.show(ui, "Confira a nota antes de enviar", false) {
                Some(true) => match Route::selected().and_then(|r| self.notes.confirm(r)) {
                    Ok(p) => self.notes.ask(Request::Confirmed(p), ui.ctx()),
                    Err(e) => {
                        self.notes.preview = None;
                        self.notes.ai_error = Some(e.to_string());
                    }
                },
                Some(false) => self.notes.preview = None,
                None => {}
            }
            return;
        }
        if let Some(error) = &self.notes.ai_error {
            ui.colored_label(ui.visuals().error_fg_color, error);
            if ui.small_button("Fechar aviso").clicked() {
                self.notes.ai_error = None;
            }
        }
        let compact = ui.available_width() < 690.;
        let mut import = false;
        let mut start = None;
        if !compact {
            self.notes.show_list = false;
        }
        if compact {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.notes.show_list, "Biblioteca")
                    .clicked()
                {
                    self.notes.show_list = true;
                }
                if ui
                    .selectable_label(!self.notes.show_list, "Editor")
                    .clicked()
                {
                    self.notes.show_list = false;
                }
                if ui.button("+ Nova nota").clicked() {
                    self.new_note("");
                }
            });
        }
        let remaining = ui.available_size();
        ui.horizontal_top(|ui| {
            if !compact || self.notes.show_list {
                let width = if compact { remaining.x } else { 224. };
                ui.allocate_ui_with_layout(
                    vec2(width, remaining.y),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(width);
                        import = self.notes.library(ui);
                    },
                );
                if compact {
                    return;
                }
                ui.separator();
                ui.add_space(6.);
            }
            ui.allocate_ui_with_layout(ui.available_size(), Layout::top_down(Align::Min), |ui| {
                ui.set_width(ui.available_width());
                if self.notes.current.is_none() {
                    ui.add_space((ui.available_height() * 0.27).max(8.));
                    ui.vertical_centered(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(46., 46.), egui::Sense::hover());
                        ui.painter().rect_filled(r, 12., selected(ui));
                        glyph(ui, Icon::Note, r.center(), accent(ui));
                        ui.add_space(10.);
                        ui.label(title(
                            if self.notes.list.is_empty() {
                                "Sua primeira nota"
                            } else {
                                "Escolha uma nota"
                            },
                            21.,
                        ));
                        ui.label(
                            RichText::new("Escreva, dite ou traga suas notas do OpenWhispr.")
                                .color(muted(ui)),
                        );
                        ui.add_space(10.);
                        let (r, _) = ui.allocate_exact_size(vec2(142., 38.), egui::Sense::hover());
                        if primary(ui, r, "+ Nova nota") {
                            self.new_note("");
                        }
                        if ui.link("Importar do OpenWhispr").clicked() {
                            import = true;
                        }
                    });
                    return;
                }
                let elapsed = self
                    .notes
                    .reveal
                    .map_or(1., |t| t.elapsed().as_secs_f32() / 0.18);
                if elapsed < 1. && self.controller.desktop.motion {
                    ui.set_opacity(0.5 + elapsed * 0.5);
                    ui.ctx().request_repaint();
                }
                start = self.notes.document(
                    ui,
                    self.live.correction_available,
                    self.live.meeting.can_start(self.live.stage),
                );
            });
        });
        if std::mem::take(&mut self.notes.review)
            && let Some(id) = self.notes.id()
        {
            self.view_summary(id);
        }
        if std::mem::take(&mut self.notes.ask_chat)
            && self.notes.save()
            && let Some(id) = self.notes.id()
        {
            self.chat.ask_about(id);
            self.page = Page::Chat;
        }
        if let Some(id) = start
            && self.notes.save()
        {
            self.send(Action::StartField(id));
        }
        if import {
            if self.live.meeting.can_start(self.live.stage) {
                self.open(Dialog::Import);
            } else {
                self.notify("Conclua o ditado ou a reunião antes de importar notas.");
            }
        }
    }
}

impl Notebook {
    fn document(&mut self, ui: &mut Ui, ai_ready: bool, idle: bool) -> Option<i64> {
        let n = self.current.as_mut()?;
        let id = n.id;
        let mut start = None;
        let mut ask = None;
        let mut changed = false;
        ui.spacing_mut().button_padding = vec2(9., 5.);
        ui.horizontal_wrapped(|ui| {
            let folder = self
                .folders
                .iter()
                .find(|f| Some(f.id) == n.folder)
                .map_or("Sem pasta", |f| &f.name);
            egui::ComboBox::from_id_salt("mover-nota")
                .width(145.)
                .truncate()
                .selected_text(folder)
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut n.folder, None, "Sem pasta")
                        .changed();
                    for f in &self.folders {
                        let prefix = f
                            .parent
                            .and_then(|id| self.folders.iter().find(|p| p.id == id))
                            .map_or(String::new(), |p| format!("{} / ", p.name));
                        changed |= ui
                            .selectable_value(
                                &mut n.folder,
                                Some(f.id),
                                format!("{prefix}{}", f.name),
                            )
                            .changed();
                    }
                })
                .response
                .on_hover_text("Mover nota para uma pasta");
            let status = if self.dirty.is_none() {
                "Salvo"
            } else {
                "Não salvo"
            };
            ui.label(RichText::new(status).color(muted(ui)).size(12.))
                .on_hover_text(format!("Criada em {}", n.created));
            if ui
                .add_enabled(idle, egui::Button::new("Ditar na nota"))
                .clicked()
            {
                start = Some(id);
            }
            if ui
                .add_enabled(idle, egui::Button::new("Perguntar"))
                .on_hover_text("Abrir o chat sobre esta nota")
                .clicked()
            {
                self.ask_chat = true;
            }
            if self.meeting
                && ui
                    .add_enabled(idle, egui::Button::new("Ver reunião"))
                    .clicked()
            {
                self.review = true;
            }
            if ui.button("Excluir").clicked() {
                self.remove_chats = false;
                self.remove = true;
            }
        });
        if self.remove {
            if self.meeting {
                ui.label("O áudio, o resumo e as perguntas da reunião também serão apagados.");
            }
            ui.checkbox(
                &mut self.remove_chats,
                "Excluir também as conversas do Chat que citam esta nota, inclusive arquivadas",
            );
            if !self.remove_chats {
                ui.label(
                    RichText::new("As respostas salvas podem conter partes da nota.")
                        .color(muted(ui))
                        .size(12.),
                );
            }
            let mut erase = false;
            ui.horizontal_wrapped(|ui| {
                ui.label("Apagar a nota e todas as suas versões?");
                if ui.button("Cancelar").clicked() {
                    self.remove = false;
                }
                erase = ui.button("Confirmar exclusão").clicked();
            });
            if erase {
                let db = self.db.as_mut()?;
                let result = if self.remove_chats {
                    db.delete_note_and_chats(id)
                } else {
                    db.delete_note(id)
                };
                if result.is_ok() {
                    self.current = None;
                    self.remove = false;
                    self.dirty = None;
                    self.save_failed = false;
                    self.error = None;
                    self.show_list = true;
                    self.reload();
                } else {
                    self.error = Some("Não consegui apagar a nota.");
                }
                return None;
            }
        }
        ui.add_space(6.);
        let name = ui.add(
            egui::TextEdit::singleline(&mut n.title)
                .id_salt(("title", id))
                .hint_text("Sem título")
                .char_limit(1024)
                .frame(false)
                .font(FontId::new(24., FontFamily::Name("Bold".into())))
                .desired_width(f32::INFINITY),
        );
        ui.ctx()
            .accesskit_node_builder(name.id, |n| n.set_label("Título da nota"));
        if std::mem::take(&mut self.focus) {
            name.request_focus();
        }
        changed |= name.changed();
        ui.horizontal_wrapped(|ui| {
            for (idx, label, show) in [
                (0, "Nota", true),
                (1, "Resumo", !n.enhanced.is_empty()),
                (2, "Transcrição", !n.transcript.is_empty()),
                (3, "Sugestão da IA", !n.suggestion.is_empty()),
            ] {
                if show {
                    ui.selectable_value(&mut self.tab, idx, label);
                }
            }
            if let Some(job) = &self.job {
                ui.spinner();
                if job.cancel.is_some() {
                    ui.label("Aguardando o serviço…");
                    if ui.button("Interromper").clicked() {
                        self.job = None;
                        self.ai_error = Some("O serviço pode já ter recebido a nota.".into());
                    }
                } else {
                    ui.label("Processando no dispositivo…");
                }
            } else {
                for (name, cloud) in [("IA local", false), ("IA na nuvem", true)] {
                    ui.menu_button(name, |ui| {
                        ui.label(if cloud {
                            "Confira a prévia antes de enviar."
                        } else if ai_ready {
                            "Qwen3 4B  ·  Até 8 KiB"
                        } else {
                            "Modelo local indisponível."
                        });
                        if n.body.len() > 8192 {
                            ui.label("Encurte a nota para até 8 KiB.");
                        }
                        if !n.suggestion.is_empty() {
                            ui.label("O resultado substitui a sugestão anterior.");
                        }
                        for (label, action) in [
                            ("Resumir", ai::Action::Summarize),
                            ("Organizar em tópicos", ai::Action::Organize),
                            ("Melhorar o texto", ai::Action::Improve),
                        ] {
                            if ui
                                .add_enabled(
                                    (cloud || ai_ready)
                                        && !n.body.trim().is_empty()
                                        && n.body.len() <= 8192,
                                    egui::Button::new(label),
                                )
                                .clicked()
                            {
                                ask = Some((action, cloud));
                                ui.close();
                            }
                        }
                    });
                }
            }
        });
        line(ui);
        if self.tab == 0 {
            changed |= editor::show(ui, id, &mut n.body);
        } else {
            let value = match self.tab {
                1 => &n.enhanced,
                2 => &n.transcript,
                _ => &n.suggestion,
            };
            ui.horizontal_wrapped(|ui| {
                if ui.button("Copiar").clicked() {
                    ui.ctx().copy_text(value.clone());
                }
                ui.label(
                    RichText::new(if self.tab == 3 {
                        "Revise a sugestão antes de usar."
                    } else if self.tab == 2 {
                        "Transcrição · somente leitura"
                    } else {
                        "Importado do OpenWhispr"
                    })
                    .size(13.)
                    .color(muted(ui)),
                );
            });
            egui::ScrollArea::vertical()
                .id_salt((id, self.tab))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(RichText::new(value).size(15.))
                            .selectable(true)
                            .wrap(),
                    );
                });
        }
        if changed {
            self.changed();
            ui.ctx().request_repaint();
        }
        if let Some((action, cloud)) = ask {
            if cloud {
                self.ai_error = selected_route()
                    .and_then(|r| self.preview(action, r))
                    .err()
                    .map(|e| e.to_string());
            } else {
                self.ask(Request::Local(action), ui.ctx());
            }
        }
        start
    }
}
