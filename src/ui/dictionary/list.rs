use super::*;

impl Dictionary {
    pub(super) fn list(&mut self, ui: &mut Ui) -> Option<Edit> {
        let mut command = None;
        ui.horizontal(|ui| {
            let label = if self.snippets {
                "Meus snippets"
            } else {
                "Palavras e correções"
            };
            ui.label(title(label, 15.));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut self.search)
                            .desired_width(175.)
                            .margin(7)
                            .hint_text(RichText::new("Pesquisar nesta lista").color(muted(ui))),
                    )
                    .changed()
                {
                    self.deleting = None;
                }
            });
        });
        let query = self.search.trim().to_lowercase();
        let rules = self.rules.clone();
        let filtered: Vec<_> = rules
            .iter()
            .filter(|r| matches(r, self.snippets, &query))
            .collect();
        if filtered.is_empty() {
            ui.label("Nenhum resultado.");
            return None;
        }
        card(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let row = 58.;
            egui::ScrollArea::vertical()
                .id_salt(("rules", self.snippets, &query))
                .max_height(ui.available_height().max(240.))
                .show_rows(ui, row, filtered.len(), |ui, range| {
                    for i in range {
                        let rule = filtered[i];
                        let id = rule.id;
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), row),
                            egui::Sense::hover(),
                        );
                        if i > 0 {
                            ui.painter().hline(
                                rect.x_range(),
                                rect.top() - 2.,
                                Stroke::new(1_f32, border(ui)),
                            );
                        }
                        let confirm = self.deleting == Some(id);
                        let b = rect.shrink2(vec2(13., 0.));
                        let mut name = b;
                        name.min.y += if rule.kind == Kind::Word { 19. } else { 7. };
                        name.max.x -= if confirm { 187. } else { 116. };
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(name)
                                .layout(Layout::top_down(Align::Min)),
                            |ui| {
                                ui.add(egui::Label::new(title(&rule.trigger, 14.)).truncate());
                                if rule.kind != Kind::Word {
                                    let value = rule.value.lines().next().unwrap_or_default();
                                    ui.add(
                                        egui::Label::new(RichText::new(value).color(muted(ui)))
                                            .truncate(),
                                    );
                                }
                            },
                        );
                        ui.scope_builder(
                            egui::UiBuilder::new()
                                .id_salt(id)
                                .max_rect(b)
                                .layout(Layout::right_to_left(Align::Center)),
                            |ui| {
                                if confirm {
                                    if ui.button("Cancelar").clicked() {
                                        self.deleting = None;
                                    }
                                    if ui
                                        .button(
                                            RichText::new("Excluir")
                                                .color(ui.visuals().error_fg_color),
                                        )
                                        .clicked()
                                    {
                                        command = Some(Edit::Delete(id));
                                    }
                                } else {
                                    let (trash, _) = ui
                                        .allocate_exact_size(vec2(28., 28.), egui::Sense::hover());
                                    if icon_button(ui, trash, "Excluir item", Icon::Trash) {
                                        self.deleting = Some(id);
                                    }
                                    if ui.button("Editar").clicked() {
                                        self.edit(rule.clone());
                                        ui.ctx().request_repaint();
                                    }
                                }
                            },
                        );
                    }
                });
        });
        command
    }
}
