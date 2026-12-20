use super::*;

impl Panel {
    pub(super) fn stats(&self, ui: &mut Ui) {
        let s = self.totals.duration_ms / 1000;
        let time = if s >= 3600 {
            format!("{}h {:02}m", s / 3600, s / 60 % 60)
        } else {
            format!("{}m {:02}s", s / 60, s % 60)
        };
        let stats = [
            (self.totals.words.to_string(), "Palavras ditadas"),
            (self.totals.dictations.to_string(), "Ditados"),
            (time, "Tempo de fala"),
        ];
        line(ui);
        ui.add_space(9.);
        ui.columns(3, |cols| {
            for (i, (v, name)) in stats.into_iter().enumerate() {
                let ui = &mut cols[i];
                if i > 0 {
                    let x = ui.min_rect().left() - 4.;
                    let y = ui.cursor().top() + 7.;
                    ui.painter()
                        .vline(x, y..=y + 43., Stroke::new(1_f32, border(ui)));
                }
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.;
                    ui.label(title(v, 24.));
                    ui.label(RichText::new(name).size(15.).color(muted(ui)));
                });
            }
        });
        ui.add_space(11.);
        line(ui);
    }

    pub(super) fn history(&mut self, ui: &mut Ui, latest: bool) {
        if !latest {
            ui.add_space(8.);
        }
        ui.horizontal(|ui| {
            ui.label(if latest {
                title("Último ditado", 20.)
            } else {
                title("Histórico", 27.)
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if latest {
                    if ui
                        .add(
                            egui::Button::new(title("Ver histórico  →", 15.).color(accent(ui)))
                                .frame(false),
                        )
                        .clicked()
                    {
                        self.navigate(Page::History);
                    }
                } else {
                    ui.label(
                        RichText::new(if self.entries.len() == 50 {
                            "50 mais recentes"
                        } else {
                            "Neste computador"
                        })
                        .size(14.)
                        .color(muted(ui)),
                    );
                }
            });
        });
        ui.add_space(7.);
        if self.entries.is_empty() {
            Frame::new().fill(surface(ui)).corner_radius(14).inner_margin(20).show(ui,|ui|{
                ui.set_width(ui.available_width());
                ui.label(title("Nenhum ditado salvo",17.));
                ui.label(RichText::new("Seus textos ficam neste computador. Você pode copiá-los e excluí-los aqui.").size(15.).color(muted(ui)));
            });
            return;
        }
        let mut remove = None;
        for e in self.entries.iter().take(if latest { 1 } else { 50 }) {
            ui.push_id(e.id, |ui| {
                Frame::new()
                    .fill(surface(ui))
                    .corner_radius(14)
                    .inner_margin(Margin::symmetric(19, 14))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&e.stamp).size(14.).color(muted(ui)));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if self.confirming == Some(e.id) {
                                    if ui.button("Voltar").clicked() {
                                        self.confirming = None;
                                    }
                                    if ui
                                        .add_enabled(
                                            self.live.stage == Stage::Idle,
                                            egui::Button::new("Excluir texto"),
                                        )
                                        .clicked()
                                    {
                                        remove = Some(e.id);
                                    }
                                } else {
                                    if !latest
                                        && ui
                                            .add_enabled(
                                                self.live.stage == Stage::Idle,
                                                egui::Button::new("Excluir").frame(false),
                                            )
                                            .clicked()
                                    {
                                        self.confirming = Some(e.id);
                                    }
                                    let copied = self.copied.is_some_and(|(id, t)| {
                                        id == e.id && t.elapsed() < Duration::from_millis(1500)
                                    });
                                    if ui
                                        .button(if copied { "Copiado" } else { "Copiar" })
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(e.text.clone());
                                        self.copied = Some((e.id, Instant::now()));
                                        ui.ctx().request_repaint_after(Duration::from_millis(1550));
                                    }
                                }
                            });
                        });
                        ui.add_space(4.);
                        let end = if latest {
                            e.text.floor_char_boundary(e.text.len().min(365))
                        } else {
                            e.text.len()
                        };
                        ui.add(
                            egui::Label::new(RichText::new(&e.text[..end]).size(17.))
                                .selectable(true)
                                .wrap(),
                        );
                        if end < e.text.len() {
                            ui.label("…");
                        }
                    });
            });
            ui.add_space(6.);
        }
        if let Some(id) = remove {
            self.confirming = None;
            self.send(Action::Delete(id));
        }
    }
}
