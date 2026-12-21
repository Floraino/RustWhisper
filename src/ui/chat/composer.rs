use super::*;

impl Chat {
    pub(super) fn composer(
        &mut self,
        ui: &mut Ui,
        db: &History,
        book: &notes::Notebook,
    ) -> anyhow::Result<bool> {
        ui.set_width(ui.available_width());
        ui.spacing_mut().button_padding = vec2(8., 5.);
        let mut mic = false;
        if let Some(p) = &self.preview {
            let name = format!("Enviar para {}", p.provider.name());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(172., 36.), egui::Sense::hover());
                if primary(ui, r, &name) {
                    self.submit(ui.ctx(), true);
                }
                if ui.button("Cancelar").clicked() {
                    self.cancel();
                }
            });
        } else if self.job.is_some() {
            if ui.button("Cancelar").clicked() {
                self.cancel();
            }
        } else if self.reading.is_none() {
            if let Some(problem) = &self.problem {
                ui.label(
                    RichText::new(problem)
                        .color(ui.visuals().error_fg_color)
                        .size(13.),
                );
            }
            ui.horizontal_wrapped(|ui| -> anyhow::Result<()> {
                if self.archive && self.id.is_some() {
                    ui.label("Conversa arquivada");
                } else if !self.deleting {
                    self.filters(ui, book);
                }
                self.manage(ui, db)
            })
            .inner?;
            if !(self.deleting || self.archive && self.id.is_some()) {
                ui.add_space(3.);
                let mut submit = false;
                let mut click = false;
                let empty = self.draft.trim().is_empty();
                let name = if empty {
                    "Ditar pergunta"
                } else if self.service.is_some() {
                    "Conferir prévia"
                } else {
                    "Enviar pergunta"
                };
                Frame::new()
                    .corner_radius(24)
                    .inner_margin(Margin {
                        left: 14,
                        right: 7,
                        top: 7,
                        bottom: 7,
                    })
                    .stroke(Stroke::new(
                        1_f32,
                        if self.has_focus(ui.ctx()) {
                            muted(ui)
                        } else {
                            border(ui)
                        },
                    ))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.set_height(32.);
                            ui.allocate_ui_with_layout(
                                vec2(ui.available_width() - 41., 32.),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.add_space(4.);
                                    submit = self.editor(ui);
                                },
                            );
                            let (r, _) =
                                ui.allocate_exact_size(vec2(32., 32.), egui::Sense::hover());
                            let b = control(ui, r, name, name).on_hover_text(name);
                            let hover = motion(ui, b.id, b.hovered(), 0.16);
                            let c = r.center();
                            ui.painter().circle_filled(
                                c,
                                16. + hover,
                                Color32::from_rgb(50, 99, 215),
                            );
                            ui.painter().circle_stroke(
                                c,
                                16. + hover,
                                Stroke::new(1_f32, Color32::from_white_alpha(100)),
                            );
                            if empty {
                                glyph(ui, Icon::Mic, c, Color32::WHITE);
                            } else {
                                for d in [vec2(-5., 5.), vec2(5., 5.), vec2(0., 12.)] {
                                    let top = c - vec2(0., 6.);
                                    ui.painter().line_segment(
                                        [top, top + d],
                                        Stroke::new(1.8_f32, Color32::WHITE),
                                    );
                                }
                            }
                            click = b.clicked();
                        });
                    });
                mic = click && empty;
                if !empty && (submit || click) {
                    self.submit(ui.ctx(), false);
                }
            }
        }
        ui.add_space(12.);
        Ok(mic)
    }

    fn filters(&mut self, ui: &mut Ui, book: &notes::Notebook) {
        let w = (ui.available_width() * 0.33).clamp(110., 166.);
        let text = match self.filter.scope {
            Scope::All => "Notas e ditados",
            Scope::Folder(id) => book
                .folders
                .iter()
                .find(|f| f.id == id)
                .map_or("Pasta removida", |f| &f.name),
            Scope::Note(id) => book
                .list
                .iter()
                .find(|n| n.id == id)
                .map_or("Nota removida", |n| notes::display(&n.title)),
        };
        egui::ComboBox::from_id_salt("scope")
            .width(w)
            .truncate()
            .selected_text(text)
            .show_ui(ui, |ui| {
                ui.set_max_width(280.);
                ui.selectable_value(&mut self.filter.scope, Scope::All, "Notas e ditados");
                if !book.folders.is_empty() {
                    ui.label(title("Pastas", 12.));
                }
                for f in &book.folders {
                    let prefix = if f.parent.is_some() { "    ↳ " } else { "" };
                    ui.selectable_value(
                        &mut self.filter.scope,
                        Scope::Folder(f.id),
                        format!("{prefix}{}", f.name),
                    );
                }
                if !book.list.is_empty() {
                    ui.label(title("Notas", 12.));
                }
                for n in &book.list {
                    ui.selectable_value(
                        &mut self.filter.scope,
                        Scope::Note(n.id),
                        notes::display(&n.title),
                    );
                }
            })
            .response
            .on_hover_text("Escolher pasta ou nota");
        let periods = [
            (Period::All, "Todo o período"),
            (Period::Today, "Hoje"),
            (Period::Yesterday, "Ontem"),
            (Period::Week, "Últimos 7 dias"),
            (Period::Month, "Últimos 30 dias"),
        ];
        egui::ComboBox::from_id_salt("period")
            .width(128.)
            .truncate()
            .selected_text(
                periods
                    .iter()
                    .find(|p| p.0 == self.filter.period)
                    .unwrap()
                    .1,
            )
            .show_ui(ui, |ui| {
                for (period, name) in periods {
                    ui.selectable_value(&mut self.filter.period, period, name);
                }
            });
        egui::ComboBox::from_id_salt("service")
            .width(104.)
            .truncate()
            .selected_text(self.service.map_or("Neste dispositivo", Provider::name))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.service, None, "Neste dispositivo · Qwen3 4B");
                ui.label(
                    RichText::new("Nuvem com confirmação")
                        .size(12.)
                        .color(muted(ui)),
                );
                for p in [Provider::Groq, Provider::OpenAI, Provider::OpenRouter] {
                    ui.selectable_value(&mut self.service, Some(p), p.name());
                }
                ui.label("Chaves em Configurações → Nuvem");
            })
            .response
            .on_hover_text("Escolher IA para esta conversa");
    }
}
