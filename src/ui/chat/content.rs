use super::*;

impl Chat {
    pub(super) fn thread(&mut self, ui: &mut Ui, db: &History) -> Option<i64> {
        if let Some(preview) = &self.preview {
            review(ui, preview);
            return None;
        }
        let mut open = None;
        if let Some((stamp, text)) = &self.reading {
            let mut close = false;
            ui.horizontal(|ui| {
                close = ui.button("Voltar ao chat").clicked();
                ui.label(title(format!("Ditado · {stamp}"), 14.));
            });
            line(ui);
            egui::ScrollArea::vertical()
                .id_salt("source")
                .show(ui, |ui| {
                    ui.label(text);
                });
            if close {
                self.reading = None;
            }
            return None;
        }

        if self.turns.is_empty() && !self.busy() {
            if self.draft.is_empty()
                && let Some(q) = suggestions(ui)
            {
                self.draft = q.into();
                self.focus = true;
            }
            return None;
        }
        let can_open = !self.busy();
        let mut source = None;
        let anim = self
            .reveal
            .map_or(1., |t| (t.elapsed().as_secs_f32() / 0.21).min(1.));
        egui::ScrollArea::vertical()
            .id_salt(("chat-body", self.id))
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (idx, turn) in self.turns.iter().enumerate() {
                    ui.push_id(idx, |ui| {
                        bubble(ui, &turn.question);
                        if anim < 1.
                            && ui.style().animation_time > 0.
                            && idx + 1 == self.turns.len()
                        {
                            ui.set_opacity(0.4 + 0.6 * anim);
                            ui.ctx().request_repaint();
                        }
                        ui.label(RichText::new(&turn.answer.text).size(15.));
                        ui.add_space(3.);
                        for s in &turn.answer.sources {
                            if self.changed(s) {
                                ui.label(
                                    RichText::new("Fonte editada após esta resposta.")
                                        .size(12.)
                                        .color(accent(ui)),
                                );
                            }
                            if citation(ui, s, can_open) {
                                source = Some(s.clone());
                            }
                        }
                        if turn.missing {
                            ui.label(
                                RichText::new("Uma fonte foi excluída.")
                                    .size(12.)
                                    .color(muted(ui)),
                            );
                        }
                        if ui.small_button("Copiar resposta").clicked() {
                            ui.ctx().copy_text(turn.answer.text.clone());
                        }
                        ui.add_space(16.);
                    });
                }
                if let Some(job) = &self.job {
                    bubble(ui, &self.draft);
                    ui.horizontal(|ui| {
                        if ui.style().animation_time > 0. {
                            ui.spinner();
                        }
                        ui.label(if job.sent {
                            "Aguardando o serviço…"
                        } else if self.service.is_some() {
                            "Conferindo fontes no dispositivo…"
                        } else {
                            "Consultando no dispositivo…"
                        });
                    });
                }
            });
        if let Some(s) = source {
            if !db.source_current(&s).unwrap_or(false) {
                self.problem =
                    Some("A fonte mudou ou foi apagada. O trecho é da consulta anterior.".into());
            }
            match s.origin {
                Origin::Note(id) => open = Some(id),
                Origin::Dictation(id) => match db.dictation_text(id) {
                    Ok(text) => self.reading = Some((s.stamp, text)),
                    Err(_) => self.problem = Some("O ditado não está mais disponível.".into()),
                },
            }
        }
        open
    }
}

fn review(ui: &mut Ui, p: &Preview) {
    let name = if p.provider == Provider::OpenRouter {
        "OpenRouter e OpenAI"
    } else {
        p.provider.name()
    };
    ui.label(title("Confira antes de enviar", 18.));
    ui.label(format!("Você vai compartilhar com {name} a pergunta, os títulos, as datas e os trechos abaixo. O uso pode gerar cobrança."));
    ui.label(
        RichText::new(rustwhisper::cloud::chat::model(p.provider))
            .size(12.)
            .color(muted(ui)),
    );
    line(ui);
    egui::ScrollArea::vertical()
        .id_salt("privacy-preview")
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(title("Pergunta", 14.));
            ui.label(&p.question);
            ui.add_space(6.);
            for s in &p.sources {
                citation(ui, s, false);
            }
        });
}

fn citation(ui: &mut Ui, s: &Source, link: bool) -> bool {
    card(ui)
        .inner_margin(Margin::symmetric(12, 9))
        .corner_radius(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let label = format!("{}  ·  {}", s.title, s.stamp);
            let open = if link {
                ui.link(label)
                    .on_hover_text("Abrir registro original")
                    .clicked()
            } else {
                ui.label(title(label, 13.));
                false
            };
            ui.label(RichText::new(&s.excerpt).color(muted(ui)).size(13.));
            open
        })
        .inner
}

fn bubble(ui: &mut Ui, text: &str) {
    ui.add_space(16.);
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        let width = ui.available_width() * 0.82;
        Frame::new()
            .inner_margin(Margin::symmetric(14, 10))
            .fill(Color32::from_rgb(49, 94, 202))
            .corner_radius(16)
            .show(ui, |ui| {
                ui.set_max_width(width);
                ui.add(
                    egui::Label::new(RichText::new(text).size(15.).color(Color32::WHITE)).wrap(),
                );
            });
    });
    ui.add_space(12.);
}

fn suggestions(ui: &mut Ui) -> Option<&'static str> {
    let compact = ui.available_width() < 550.;
    let h = if compact { 42. } else { 92. };
    let gap = 10.;
    let w = if compact {
        ui.available_width()
    } else {
        (ui.available_width() - 2. * gap) / 3.
    };
    let mut picked = None;
    let available = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt("suggestions")
        .show(ui, |ui| {
            ui.add_space(((available - if compact { 232. } else { 170. }) / 2.).max(0.));
            let (r, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 60.), egui::Sense::hover());
            let c = r.center();
            let ink = neutral(ui, 74, 183);
            ui.painter().circle_stroke(c, 25., Stroke::new(5_f32, ink));
            for (i, height) in [12., 25., 12.].into_iter().enumerate() {
                ui.painter().rect_filled(
                    Rect::from_center_size(c + vec2((i as f32 - 1.) * 8., 0.), vec2(5., height)),
                    3.,
                    ink,
                );
            }
            ui.add_space(if compact { 10. } else { 24. });
            let start = ui.cursor().min;
            for (i, (icon, label, q)) in [
                (
                    Icon::Check,
                    "Tarefas recentes",
                    "Quais são as minhas tarefas recentes?",
                ),
                (Icon::Mic, "Ditados de hoje", "O que eu ditei hoje?"),
                (
                    Icon::Note,
                    "Resumo das notas",
                    "Resuma minhas notas recentes.",
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let offset = if compact {
                    vec2(0., (h + gap) * i as f32)
                } else {
                    vec2((w + gap) * i as f32, 0.)
                };
                let r = Rect::from_min_size(start + offset, vec2(w, h));
                let b = control(ui, r, i, label).on_hover_text(q);
                let k = motion(ui, b.id, b.hovered() || b.has_focus(), 0.16);
                let paint = r.translate(vec2(0., -2. * k));
                let p = ui.painter();
                p.rect(
                    paint,
                    15.,
                    surface(ui).gamma_multiply(k),
                    Stroke::new(1_f32, border(ui)),
                    StrokeKind::Inside,
                );
                let center = if compact {
                    paint.left_center() + vec2(22., 0.)
                } else {
                    paint.min + vec2(31., 31.)
                };
                p.rect_filled(
                    Rect::from_center_size(center, vec2(30., 30.)),
                    8.,
                    surface(ui),
                );
                glyph(
                    ui,
                    icon,
                    center,
                    if k > 0.5 { accent(ui) } else { muted(ui) },
                );
                let text = if compact {
                    paint.left_center() + vec2(46., 0.)
                } else {
                    paint.left_bottom() + vec2(16., -23.)
                };
                p.text(
                    text,
                    Align2::LEFT_CENTER,
                    label,
                    bold(13.5),
                    ui.visuals().text_color(),
                );
                if b.clicked() {
                    picked = Some(q);
                }
            }
            ui.add_space(if compact { 3. * (h + gap) } else { h });
        });
    picked
}
