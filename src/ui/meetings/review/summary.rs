use super::*;

impl Review {
    pub(super) fn summary(
        &mut self,
        ui: &mut Ui,
        db: &History,
        ready: bool,
        local: bool,
    ) -> Result<()> {
        let r = self.record.as_ref().unwrap();
        let id = r.note.id;
        let empty = r.note.transcript.is_empty() && r.note.body.trim().is_empty();
        let has_summary = !r.summary.is_empty();
        let mut run = false;
        let mut cloud = false;
        let frame = card(ui).inner_margin(16);
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(title("Resumo da reunião", 17.));
            ui.add_space(4.);
            let message = if empty {
                "Nenhuma fala transcrita. Abra a nota e escreva uma anotação para resumir."
            } else if !local {
                "O Qwen local está indisponível. A nuvem exige confirmação."
            } else if r.stale && has_summary {
                "Os nomes ou as anotações mudaram. Gere outro resumo para atualizar o texto."
            } else {
                "Confira os nomes, as decisões e os prazos no resumo."
            };
            ui.label(RichText::new(message).color(muted(ui)));
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("modelo-resumo")
                    .width(140.)
                    .truncate()
                    .selected_text(&self.template)
                    .show_ui(ui, |ui| {
                        for name in minutes::TEMPLATES
                            .into_iter()
                            .chain(self.templates.iter().map(|t| t.0.as_str()))
                        {
                            ui.selectable_value(&mut self.template, name.to_owned(), name);
                        }
                    })
                    .response
                    .on_hover_text("Modelo do resumo");
                if self.editing.is_none() && !self.confirm {
                    if ui.button("+ Modelo").clicked() {
                        self.existing_template = false;
                        self.editing = Some(Default::default());
                    }
                    if let Some(t) = self.templates.iter().find(|v| v.0 == self.template)
                        && ui.button("Editar modelo").clicked()
                    {
                        self.existing_template = true;
                        self.editing = Some(t.clone());
                    }
                }
                if self.editing.is_none() && !self.confirm {
                    ui.add_enabled_ui(ready && local && !empty, |ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(160., 36.), egui::Sense::hover());
                        if primary(
                            ui,
                            rect,
                            if has_summary {
                                "Refazer no dispositivo"
                            } else {
                                "Gerar no dispositivo"
                            },
                        ) {
                            if has_summary {
                                self.confirm = true;
                            } else {
                                run = true;
                            }
                        }
                    });
                    cloud = ui
                        .add_enabled(ready && !empty, egui::Button::new("Resumir na nuvem…"))
                        .clicked();
                }
            });
            if self.confirm {
                ui.add_space(8.);
                ui.label(
                    "Substituir o resumo e as marcações das tarefas? Suas notas ficam intactas.",
                );
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Cancelar").clicked() {
                        self.confirm = false;
                    }
                    if ui
                        .add_enabled(
                            ready && local && !empty,
                            egui::Button::new("Substituir resumo"),
                        )
                        .clicked()
                    {
                        self.confirm = false;
                        run = true;
                    }
                });
            }
        });
        if self.editing.is_some() {
            self.edit_template(ui, db)?;
        }
        if run {
            self.launch(ui.ctx(), false, None);
        } else if cloud {
            self.preview(false, notes::selected_route()?)?;
            return Ok(());
        }
        if !has_summary {
            return Ok(());
        }
        ui.add_space(16.);
        let r = self.record.as_mut().unwrap();
        let mut toggle = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("Modelo  ·  {}", r.template)).color(muted(ui)));
            if ui.button("Copiar resumo").clicked() {
                ui.ctx().copy_text(r.summary.clone())
            }
        });
        ui.add_space(6.);
        card(ui).inner_margin(18).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for (i, row) in r.summary.lines().enumerate() {
                if let Some(heading) = row.strip_prefix("## ") {
                    if i > 0 {
                        ui.add_space(10.);
                        line(ui);
                        ui.add_space(10.);
                    }
                    ui.label(title(heading, 16.));
                    ui.add_space(3.);
                } else if row.starts_with("- [ ] ") || row.starts_with("- [x] ") {
                    let mut checked = row.starts_with("- [x]");
                    let text = RichText::new(&row[6..]).size(15.);
                    let text = if checked {
                        text.color(muted(ui)).strikethrough()
                    } else {
                        text
                    };
                    ui.push_id(i, |ui| {
                        if ui
                            .add_enabled(ready, egui::Checkbox::new(&mut checked, text))
                            .changed()
                        {
                            toggle = Some(i);
                        }
                    });
                } else if let Some(item) = row.strip_prefix("- ") {
                    ui.label(RichText::new(format!("•  {item}")).size(15.));
                } else if !row.is_empty() {
                    ui.label(RichText::new(row).color(muted(ui)));
                }
            }
        });
        if let Some(i) = toggle {
            db.toggle_task(id, i)?;
            *r = db.insight(id)?;
        }
        Ok(())
    }

    fn edit_template(&mut self, ui: &mut Ui, db: &History) -> Result<()> {
        let (name, instructions) = self.editing.as_mut().unwrap();
        ui.add_space(10.);
        let mut save = false;
        let mut delete = false;
        let mut cancel = false;
        let exists = self.existing_template;
        card(ui).inner_margin(16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let label = ui.strong("Nome do modelo pessoal");
            ui.add_enabled(
                !exists,
                egui::TextEdit::singleline(name)
                    .char_limit(80)
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(label.id);
            let label = ui.strong("O que destacar no resumo");
            ui.add(
                egui::TextEdit::multiline(instructions)
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .hint_text("Por exemplo, destaque as mudanças de prazo e os riscos."),
            )
            .labelled_by(label.id);
            ui.horizontal_wrapped(|ui| {
                save = ui
                    .button(if exists {
                        "Atualizar modelo"
                    } else {
                        "Salvar modelo"
                    })
                    .clicked();
                cancel = ui.button("Cancelar").clicked();
                if exists {
                    if self.removing_template {
                        delete = ui.button("Confirmar exclusão").clicked();
                    } else if ui.button("Excluir modelo").clicked() {
                        self.removing_template = true;
                    }
                }
            });
        });
        if save {
            ensure!(
                exists || !self.templates.iter().any(|t| t.0 == name.trim()),
                "Já existe um modelo com esse nome. Escolha outro."
            );
            db.put_template(name.trim(), instructions.trim())?;
            self.template = name.trim().to_owned();
        } else if delete {
            db.delete_template(name.trim())?;
            self.template = "Geral".into();
        }
        if save || delete || cancel {
            self.removing_template = false;
            self.editing = None;
            self.templates = db.templates()?;
        }
        Ok(())
    }
}
