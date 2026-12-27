use super::*;

impl Panel {
    pub(super) fn home(&mut self, ui: &mut Ui) {
        let wide = ui.available_width() >= 810.;
        ui.label(title(
            if self.entries.is_empty() {
                "Boas-vindas ao RustWhisper"
            } else {
                "Que bom ter você de volta"
            },
            20.,
        ));
        ui.add_space(6.);
        if self.live.meeting.id.is_some() {
            card(ui).inner_margin(18).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(title("Reunião em andamento", 17.));
                    ui.label(rustwhisper::history::meetings::elapsed(
                        self.live.meeting.seconds,
                    ));
                    if ui.button("Ver reunião").clicked() {
                        self.open_meeting(None);
                    }
                });
            });
        } else if self.live.stage == Stage::Idle {
            self.banner(ui);
            self.dev_switch(ui);
        } else if self.live.proposal.is_some() {
            self.dev_waiting(ui);
        } else {
            self.recorder(ui);
        }
        ui.add_space(17.);
        if wide {
            let total = ui.available_width();
            let right = (total * 0.328).round();
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(total - right - 32., 0.),
                    Layout::top_down(Align::Min),
                    |ui| self.feed(ui, false),
                );
                ui.add_space(24.);
                ui.allocate_ui_with_layout(vec2(right, 0.), Layout::top_down(Align::Min), |ui| {
                    ui.add_space(27.);
                    self.daily_summary(ui);
                });
            });
        } else {
            self.feed(ui, false);
            self.daily_summary(ui);
        }
    }

    fn banner(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let compact = w < 760.;
        let (rect, _) = ui.allocate_exact_size(
            vec2(w, if compact { 144. } else { 100. }),
            egui::Sense::hover(),
        );
        let p = ui.painter().with_clip_rect(rect.shrink(1.));
        let mut glow = egui::Mesh::default();
        let strength = if ui.visuals().dark_mode { 0.35 } else { 0.13 };
        for y in 0..=12 {
            for x in 0..=24 {
                let (u, v) = (x as f32 / 24., y as f32 / 12.);
                let light = |center: f32| (-((u - center) * 6.).powi(2) - (v * 2.1).powi(2)).exp();
                let alpha = strength * (light(0.52) + light(0.96)) * ((1. - u) * 7.).min(1.);
                glow.colored_vertex(
                    rect.left_bottom() + vec2(w * u, -2. - v * 80.),
                    BLUE.gamma_multiply(alpha),
                );
                if x > 0 && y > 0 {
                    let i = y * 25 + x;
                    glow.add_triangle(i - 26, i - 25, i);
                    glow.add_triangle(i - 26, i, i - 1);
                }
            }
        }
        p.add(glow);
        ui.painter().rect_stroke(
            rect,
            16.,
            Stroke::new(1_f32, neutral(ui, 38, 220)),
            StrokeKind::Inside,
        );
        let top = rect.left_top() + vec2(21., if compact { 17. } else { 23. });
        p.text(
            top,
            Align2::LEFT_TOP,
            if self.live.settings.uses_nemotron() {
                "Ditado por voz · Nemotron".to_owned()
            } else {
                self.live.settings.provider.map_or_else(
                    || "Ditado por voz".to_owned(),
                    |p| format!("Ditado por voz · {}", p.name()),
                )
            },
            bold(18.),
            ui.visuals().text_color(),
        );
        let hint = if !self.registered() {
            "Atalho indisponível. Escolha outra tecla.".into()
        } else if self.live.settings.hold {
            format!(
                "Segure {} para falar e solte para colar.",
                self.live.settings.shortcut
            )
        } else {
            format!("Use {} para começar e parar.", self.live.settings.shortcut)
        };
        p.text(
            top + vec2(0., 31.),
            Align2::LEFT_TOP,
            hint,
            FontId::proportional(if w < 510. { 13.5 } else { 15. }),
            muted(ui),
        );
        let c = if compact {
            rect.left_bottom() + vec2(75., -36.)
        } else {
            rect.right_center() - vec2(225., 0.)
        };
        let button = Rect::from_center_size(c, vec2(106., 40.));
        if self.failure.is_none() && primary(ui, button, "Começar") {
            self.send(Action::Start(None));
        }
        let second = Rect::from_center_size(c + vec2(130., 0.), vec2(130., 40.));
        let r = control(ui, second, "change-key", "Alterar atalho");
        let k = motion(ui, r.id, r.hovered(), 0.15);
        let tint = neutral(ui, 255, 0);
        p.rect(
            second,
            20.,
            tint.gamma_multiply(0.07 + k * 0.06),
            Stroke::new(1_f32, tint.gamma_multiply(0.11)),
            StrokeKind::Inside,
        );
        p.text(
            second.center(),
            Align2::CENTER_CENTER,
            "Alterar atalho",
            bold(14.),
            neutral(ui, 222, 51),
        );
        if r.clicked() {
            self.open(Dialog::Settings);
            self.tab = 1;
        }
    }

    fn daily_summary(&mut self, ui: &mut Ui) {
        card(ui).inner_margin(20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let t = &self.stats.periods[0];
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(16., 22.), egui::Sense::hover());
                glyph(ui, Icon::Stats, r.center(), muted(ui));
                ui.label(title("Atividade de hoje", 15.));
            });
            ui.add_space(8.);
            let seconds = t.duration_ms / 1000;
            for (name, value) in [
                ("Palavras ditadas", t.words.to_string()),
                ("Ditados", t.dictations.to_string()),
                (
                    "Tempo de fala",
                    format!("{} min {:02} s", seconds / 60, seconds % 60),
                ),
            ] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name).size(13.).color(muted(ui)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(title(value, 14.));
                    });
                });
            }
            ui.add_space(9.);
            line(ui);
            ui.add_space(4.);
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 26.), egui::Sense::hover());
            let r = control(ui, rect, "all-stats", "Ver estatísticas");
            ui.painter().text(
                rect.left_center(),
                Align2::LEFT_CENTER,
                "Ver estatísticas",
                bold(13.5),
                accent(ui),
            );
            glyph(
                ui,
                Icon::Right,
                rect.right_center() - vec2(9., 0.),
                accent(ui),
            );
            if r.clicked() {
                self.page = Page::Stats;
                self.send(Action::Refresh);
            }
        });
    }

    pub(super) fn recorder(&mut self, ui: &mut Ui) {
        let review = self.live.stage == Stage::Review;
        let waiting = self.live.stage == Stage::Transcribing;
        let s = self.live.seconds;
        card(ui).inner_margin(18).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let color = if waiting { muted(ui) } else { BLUE };
                let (rect, _) = ui.allocate_exact_size(vec2(18., 26.), egui::Sense::hover());
                glyph(
                    ui,
                    if review { Icon::Check } else { Icon::Mic },
                    rect.center(),
                    color,
                );
                let text = match self.live.stage {
                    Stage::Recording => format!("Ouvindo   {:02}:{:02}", s / 60, s % 60),
                    Stage::Transcribing => "Finalizando o ditado…".into(),
                    _ => "Revisar ditado".into(),
                };
                ui.label(title(text, 16.));
                if self.live.stage == Stage::Recording {
                    let (meter, _) = ui.allocate_exact_size(vec2(98., 30.), egui::Sense::hover());
                    for (i, v) in self.live.levels.iter().enumerate() {
                        let center = meter.left_center() + vec2(4. + i as f32 * 4.4, 0.);
                        ui.painter().rect_filled(
                            Rect::from_center_size(center, vec2(2.5, 3. + v.sqrt() * 21.)),
                            2.,
                            BLUE,
                        );
                    }
                }
            });
            ui.add_space(8.);
            if let Some(p) = self.live.voice_settings().provider
                && !review
            {
                ui.label(
                    RichText::new(format!("Transcrição final por {}", p.name())).color(muted(ui)),
                );
            }
            if review
                && self.live.note.is_none()
                && !self.live.can_insert
                && self.live.text.contains(['\r', '\n', '\t'])
            {
                ui.label(
                    RichText::new("Para manter as quebras de linha neste destino, use Copiar.")
                        .color(accent(ui)),
                );
            }
            if self.live.text.is_empty() {
                ui.label(RichText::new("A prévia aparece enquanto você fala.").color(muted(ui)));
            } else {
                egui::ScrollArea::vertical()
                    .id_salt(("transcript", review))
                    .max_height(215.)
                    .stick_to_bottom(!review)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(self.live.text.as_ref()).size(17.))
                                .selectable(true)
                                .wrap(),
                        );
                    });
            }
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Cancelar").clicked() {
                    self.send(Action::Cancel);
                }
                if !waiting {
                    if self.live.question.is_none() && ui.button("Copiar").clicked() {
                        self.send(Action::Finish(Choice::Copy));
                    }
                    if self.live.note.is_some() && ui.button("Inserir na nota").clicked() {
                        self.send(Action::Finish(Choice::Save));
                    }
                    if !(review && self.live.note.is_some())
                        && ui
                            .button(if review {
                                "Salvar no histórico"
                            } else {
                                "Parar e revisar"
                            })
                            .clicked()
                    {
                        self.send(Action::Finish(if review {
                            Choice::Save
                        } else {
                            Choice::Review
                        }));
                    }
                }
            });
        });
    }
}
