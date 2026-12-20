use super::*;

impl Panel {
    pub(super) fn dictation(&mut self, ui: &mut Ui) {
        let stage = self.live.stage;
        let idle = stage == Stage::Idle;
        let review = stage == Stage::Review;
        let waiting = stage == Stage::Transcribing;
        let seconds = self.live.seconds;
        let available = self.failure.is_none() && !waiting;
        ui.add_space(8.);
        let (plot, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 140.), egui::Sense::hover());
        let c = plot.center();
        let button = Rect::from_center_size(c, vec2(87., 87.));
        let action = match stage {
            Stage::Idle => "Iniciar ditado",
            Stage::Recording => "Parar e revisar",
            Stage::Transcribing => "Transcrevendo",
            Stage::Review => "Salvar no histórico",
        };
        let r = control(ui, button, "mic", action).on_hover_text(action);
        let k = if self.controller.desktop.motion {
            ui.ctx().animate_bool_with_time(r.id, r.hovered(), 0.17)
        } else {
            0.
        };
        let active = stage == Stage::Recording;
        let t = if self.controller.desktop.motion && (active || waiting) {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
            ui.input(|i| i.time as f32) * 4.5
        } else {
            0.
        };
        let color = if active { PEACH } else { MINT };
        let wave = if active {
            tone(ui, [255, 154, 128], [179, 65, 39])
        } else {
            accent(ui)
        };
        let p = ui.painter();
        let n = ((plot.width() * 0.5 - 74.) / 6.5) as usize;
        for sign in [-1., 1.] {
            for i in 0..n {
                let v = i as f32 / n as f32;
                let x = c.x + sign * (69. + i as f32 * 6.5);
                let pulse = if active {
                    self.live.levels[20 - i * 21 / n].sqrt() * (0.92 + 0.08 * (t + v * 6.).sin())
                } else {
                    let a = v * 18. + sign * 0.67 + k * 0.65;
                    (a.sin() * 0.37 + (a * 1.85).cos() * 0.16 + 0.47).abs()
                        * (0.7 + 0.3 * (v * 47.).cos().abs())
                };
                let h = 1.4 + (40. + k * 7.) * pulse * (1. - v).powf(0.68);
                let opacity = (0.10 + (1. - v) * (0.53 + 0.24 * k)).min(1.);
                p.rect_filled(
                    Rect::from_center_size(pos2(x, c.y), vec2(3., h * 2.)),
                    2.,
                    wave.gamma_multiply(opacity),
                );
            }
        }
        let radius = 42. + k * 2.
            - if r.is_pointer_button_down_on() {
                3.
            } else {
                0.
            };
        let ring = radius + 11. + if active { (t * 0.7).sin() * 3. } else { k * 3. };
        p.circle_filled(c, ring, wave.gamma_multiply(0.065 + 0.04 * k));
        p.circle_stroke(c, ring, Stroke::new(1_f32, wave.gamma_multiply(0.22)));
        p.circle_stroke(c, ring + 7., Stroke::new(1_f32, wave.gamma_multiply(0.09)));
        p.circle_filled(c, radius, if available { color } else { muted(ui) });
        if r.has_focus() {
            p.circle_stroke(c, radius + 4., Stroke::new(2_f32, accent(ui)));
        }
        let ink = Stroke::new(3_f32, INK);
        match stage {
            Stage::Idle => {
                p.rect_stroke(
                    Rect::from_center_size(c - vec2(0., 5.), vec2(15., 26.)),
                    8.,
                    ink,
                    StrokeKind::Middle,
                );
                let mut path = vec![c + vec2(-14., -5.)];
                for i in 0..=22 {
                    let a = i as f32 * std::f32::consts::PI / 22.;
                    path.push(c + vec2(-14. * a.cos(), 14. * a.sin()));
                }
                path.push(c + vec2(14., -5.));
                p.add(egui::Shape::line(path, ink));
                p.line_segment([c + vec2(0., 14.), c + vec2(0., 21.)], ink);
                p.line_segment([c + vec2(-6., 21.), c + vec2(6., 21.)], ink);
            }
            Stage::Recording => {
                p.rect_filled(Rect::from_center_size(c, vec2(23., 23.)), 5., INK);
            }
            Stage::Review => {
                p.add(egui::Shape::line(
                    vec![c + vec2(-14., 0.), c + vec2(-4., 10.), c + vec2(14., -10.)],
                    ink,
                ));
            }
            Stage::Transcribing => {
                for j in -1..=1 {
                    p.circle_filled(
                        c + vec2(11. * j as f32, 0.),
                        3. + (t * 2. + j as f32).sin(),
                        INK,
                    );
                }
            }
        }
        if available && r.clicked() {
            self.send(if idle {
                Action::Start(None)
            } else {
                Action::Finish(if review { Choice::Save } else { Choice::Review })
            });
        }
        ui.vertical_centered(|ui| {
            let heading = match stage {
                Stage::Idle => "Pronto para ditar".into(),
                Stage::Recording => format!("Ouvindo  {:02}:{:02}", seconds / 60, seconds % 60),
                Stage::Transcribing => "Finalizando o texto…".into(),
                Stage::Review => "Revisar ditado".into(),
            };
            ui.label(title(heading, 28.));
            if idle {
                self.key_hint(ui);
                if !self.live.notice.is_empty() {
                    ui.label(RichText::new(&self.live.notice).size(15.).color(
                        if self.live.alert {
                            ui.visuals().error_fg_color
                        } else {
                            accent(ui)
                        },
                    ));
                }
            } else {
                if !self.live.text.is_empty() {
                    ui.add_space(6.);
                    egui::ScrollArea::vertical()
                        .id_salt("text")
                        .max_height(if review { 245. } else { 110. })
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(self.live.text.as_ref()).size(19.))
                                    .wrap()
                                    .selectable(true),
                            );
                        });
                } else {
                    ui.label(
                        RichText::new("A prévia vai aparecer aqui enquanto você fala.")
                            .color(muted(ui)),
                    );
                }
                ui.add_space(10.);
                ui.horizontal_wrapped(|ui| {
                    let width = if waiting {
                        86.
                    } else if review {
                        331.
                    } else {
                        297.
                    };
                    ui.add_space(((ui.available_width() - width) * 0.5 - 7.).max(0.));
                    if ui.button("Cancelar").clicked() {
                        self.send(Action::Cancel);
                    }
                    if !waiting {
                        if ui.button("Copiar").clicked() {
                            self.send(Action::Finish(Choice::Copy));
                        }
                        if ui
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
            }
        });
        ui.add_space(if idle { 25. } else { 17. });
        self.stats(ui);
        ui.add_space(18.);
        if idle {
            self.history(ui, true);
        }
    }

    fn key_hint(&self, ui: &mut Ui) {
        let color = muted(ui);
        if !self.registered() {
            ui.label(
                RichText::new("Atalho indisponível. Altere em Preferências ou use o microfone.")
                    .color(color),
            );
            return;
        }
        let key = self.live.settings.shortcut.to_string();
        let text = if self.live.settings.hold {
            "Segure"
        } else {
            "Pressione"
        };
        let end = if self.live.settings.hold {
            "para falar e solte para colar"
        } else {
            "para começar e parar"
        };
        let (rect, r) =
            ui.allocate_exact_size(vec2(ui.available_width(), 39.), egui::Sense::hover());
        r.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{text} {key} {end}"))
        });
        let p = ui.painter();
        let font = FontId::proportional(if rect.width() < 480. { 14. } else { 16. });
        let measure =
            |s: &str, f: &FontId| p.layout_no_wrap(s.to_string(), f.clone(), color).size().x;
        let keys = key
            .split('+')
            .map(|s| (s, measure(s, &bold(14.)) + 18.))
            .collect::<Vec<_>>();
        let both = measure(text, &font) + measure(end, &font) + 20.;
        let total = both + keys.iter().map(|(_, w)| w + 15.).sum::<f32>() - 15.;
        let center = rect.center();
        if total > rect.width() {
            p.text(
                center,
                Align2::CENTER_CENTER,
                format!("{text} {key}"),
                bold(15.),
                accent(ui),
            );
            return;
        }
        let mut x = center.x - total * 0.5;
        p.text(
            pos2(x, center.y),
            Align2::LEFT_CENTER,
            text,
            font.clone(),
            color,
        );
        x += measure(text, &font) + 10.;
        for (i, (s, w)) in keys.iter().enumerate() {
            if i != 0 {
                p.text(
                    pos2(x - 7.5, center.y),
                    Align2::CENTER_CENTER,
                    "+",
                    font.clone(),
                    color,
                );
            }
            let key = Rect::from_center_size(pos2(x + w * 0.5, center.y), vec2(*w, 26.));
            p.rect_filled(key, 6., surface(ui));
            p.rect_stroke(key, 6., Stroke::new(1_f32, border(ui)), StrokeKind::Inside);
            p.text(
                key.center(),
                Align2::CENTER_CENTER,
                *s,
                bold(14.),
                ui.visuals().text_color(),
            );
            x += w + 15.;
        }
        p.text(
            pos2(x - 5., center.y),
            Align2::LEFT_CENTER,
            end,
            font,
            color,
        );
    }
}
