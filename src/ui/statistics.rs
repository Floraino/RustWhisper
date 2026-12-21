use super::*;

impl Panel {
    pub(super) fn statistics(&mut self, ui: &mut Ui) {
        let wide = ui.available_width() >= 610.;
        ui.add_space(5.);
        ui.horizontal(|ui| {
            if let Some(period) = preferences::selector(
                ui,
                "period",
                &["Hoje", "Semana", "Mês", "Tudo"],
                self.period,
            ) {
                self.period = period;
            }
            if wide {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("Neste dispositivo")
                            .size(12.)
                            .color(muted(ui)),
                    );
                });
            }
        });
        ui.add_space(20.);
        let t = &self.stats.periods[self.period];
        let caption = ["Hoje", "Nesta semana", "Neste mês", "Desde o início"][self.period];
        let seconds = t.duration_ms / 1000;
        let days = |n| format!("{n} {}", if n == 1 { "dia" } else { "dias" });
        let metrics = [
            (
                Icon::Words,
                "Palavras ditadas",
                t.words.to_string(),
                caption.to_owned(),
            ),
            (
                Icon::Clock,
                "Tempo economizado",
                format!("{} min", t.saved_minutes()),
                "vs. digitar a 40 PPM".into(),
            ),
            (
                Icon::Mic,
                "Palavras por minuto",
                t.wpm().to_string(),
                format!("{} min {:02} s de fala", seconds / 60, seconds % 60),
            ),
            (
                Icon::Stats,
                "Ditados",
                t.dictations.to_string(),
                caption.to_owned(),
            ),
            (
                Icon::Flame,
                "Sequência atual",
                days(self.stats.streak),
                format!("Recorde de {}", days(self.stats.best)),
            ),
        ];
        let rows: &[usize] = if wide { &[2, 3] } else { &[2, 2, 1] };
        let mut start = 0;
        for &count in rows {
            let (row, _) = ui.allocate_exact_size(
                vec2(ui.available_width(), if wide { 116. } else { 100. }),
                egui::Sense::hover(),
            );
            let stride = (row.width() + 12.) / count as f32;
            for (i, (icon, name, value, detail)) in metrics[start..start + count].iter().enumerate()
            {
                let b = Rect::from_min_size(
                    row.min + vec2(i as f32 * stride, 0.),
                    vec2(stride - 12., row.height()),
                );
                let r = ui.interact(
                    b,
                    ui.id().with(name),
                    egui::Sense::focusable_noninteractive(),
                );
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::Label,
                        true,
                        format!("{name}, {value}, {detail}"),
                    )
                });
                let p = ui.painter();
                let fg = muted(ui);
                let at = b.left_top() + vec2(16., if wide { 24. } else { 20. });
                p.rect_stroke(
                    b,
                    10.,
                    Stroke::new(
                        1_f32,
                        if r.has_focus() {
                            BLUE
                        } else {
                            neutral(ui, 38, 227)
                        },
                    ),
                    StrokeKind::Inside,
                );
                glyph(ui, *icon, at + vec2(7., 0.), fg);
                p.text(
                    at + vec2(22., 0.),
                    Align2::LEFT_CENTER,
                    *name,
                    FontId::proportional(13.),
                    fg,
                );
                p.text(
                    b.left_center() + vec2(16., 3.),
                    Align2::LEFT_CENTER,
                    value,
                    bold(if start == 0 && wide { 29. } else { 24. }),
                    ui.visuals().text_color(),
                );
                p.text(
                    b.left_bottom() + vec2(16., -13.),
                    Align2::LEFT_BOTTOM,
                    detail,
                    FontId::proportional(12.),
                    fg,
                );
            }
            start += count;
            ui.add_space(7.);
        }
        ui.add_space(8.);
        activity(ui, &self.stats);
        ui.add_space(14.);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("As estatísticas são calculadas neste dispositivo.")
                    .color(muted(ui))
                    .size(12.),
            );
        });
    }
}

fn activity(ui: &mut Ui, stats: &Stats) {
    let days = &stats.days;
    if days.is_empty() {
        return;
    }
    let cols = (days.len() + stats.first_weekday).div_ceil(7);
    let step = ((ui.available_width() - 80.) / cols as f32).min(32.);
    let size = (step * 0.75).floor();
    let (panel, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), 89. + step * 7.),
        egui::Sense::hover(),
    );
    let start = panel.min + vec2(56., 55.);
    let colors = [
        neutral(ui, 30, 237),
        tone(
            ui,
            Color32::from_rgb(27, 41, 69),
            Color32::from_rgb(202, 221, 255),
        ),
        tone(
            ui,
            Color32::from_rgb(39, 63, 112),
            Color32::from_rgb(152, 187, 255),
        ),
        tone(
            ui,
            Color32::from_rgb(50, 86, 162),
            Color32::from_rgb(103, 149, 243),
        ),
        BLUE,
    ];
    let fg = muted(ui);
    let p = ui.painter();
    p.rect_stroke(
        panel,
        16.,
        Stroke::new(1_f32, neutral(ui, 38, 227)),
        StrokeKind::Inside,
    );
    p.text(
        panel.min + vec2(20., 21.),
        Align2::LEFT_CENTER,
        "Atividade de ditado",
        bold(16.),
        ui.visuals().text_color(),
    );
    for (row, name) in ["dom.", "seg.", "ter.", "qua.", "qui.", "sex.", "sáb."]
        .iter()
        .enumerate()
    {
        p.text(
            start + vec2(-36., row as f32 * step + size / 2.),
            Align2::LEFT_CENTER,
            *name,
            FontId::proportional(11.),
            fg,
        );
    }
    let month = [
        "jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.",
        "dez.",
    ];
    let grid = ui.interact(panel, ui.id().with("activity"), egui::Sense::click());
    let last = days.len() - 1;
    let mut index = ui
        .data(|d| d.get_temp::<usize>(grid.id))
        .unwrap_or(last)
        .min(last);
    if grid.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                grid.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        for (key, delta) in [
            (egui::Key::ArrowLeft, -7),
            (egui::Key::ArrowRight, 7),
            (egui::Key::ArrowUp, -1),
            (egui::Key::ArrowDown, 1),
        ] {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                index = index.saturating_add_signed(delta).min(last);
            }
        }
    }
    let max = days.iter().map(|d| d.words).max().unwrap_or(0).max(1);
    let mut hover = None;
    for (i, d) in days.iter().enumerate() {
        let n = i + stats.first_weekday;
        let cell = Rect::from_min_size(
            start + vec2((n / 7) as f32, (n % 7) as f32) * step,
            vec2(size, size),
        );
        if d.date.ends_with("-01")
            && let Ok(m) = d.date[5..7].parse::<usize>()
        {
            p.text(
                cell.left_top() - vec2(0., (n % 7) as f32 * step + 10.),
                Align2::LEFT_CENTER,
                month[m - 1],
                FontId::proportional(11.),
                fg,
            );
        }
        let level = (d.words.saturating_mul(4).div_ceil(max) as usize).min(4);
        p.rect_filled(cell, size * 0.16, colors[level]);
        if grid
            .hover_pos()
            .is_some_and(|pt| cell.expand((step - size) * 0.5).contains(pt))
        {
            hover = Some(i);
            if grid.clicked() {
                index = i;
                grid.request_focus();
            }
        }
        if i == last || hover == Some(i) || grid.has_focus() && i == index {
            p.rect_stroke(
                cell.expand(1.),
                4.,
                Stroke::new(
                    1_f32,
                    if i == last {
                        BLUE
                    } else {
                        ui.visuals().text_color()
                    },
                ),
                StrokeKind::Outside,
            );
        }
    }
    if grid.has_focus() {
        ui.data_mut(|d| d.insert_temp(grid.id, index));
    }
    let day = &days[if grid.has_focus() {
        index
    } else {
        hover.unwrap_or(index)
    }];
    let text = format!(
        "{} · {} {}",
        history::local_date(&day.date),
        day.words,
        if day.words == 1 {
            "palavra"
        } else {
            "palavras"
        }
    );
    grid.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            true,
            format!("Atividade de ditado. Use as setas para mudar o dia. {text}"),
        )
    });
    let base = panel.left_bottom() + vec2(20., -20.);
    p.text(
        base,
        Align2::LEFT_CENTER,
        "Menos",
        FontId::proportional(11.),
        fg,
    );
    for (i, color) in colors[1..].iter().enumerate() {
        p.rect_filled(
            Rect::from_center_size(base + vec2(48. + i as f32 * 16., 0.), vec2(12., 12.)),
            4.,
            *color,
        );
    }
    p.text(
        base + vec2(110., 0.),
        Align2::LEFT_CENTER,
        "Mais",
        FontId::proportional(11.),
        fg,
    );
    if grid.has_focus() || hover.is_some() {
        p.text(
            panel.right_bottom() - vec2(20., 20.),
            Align2::RIGHT_CENTER,
            text,
            bold(12.),
            ui.visuals().text_color(),
        );
    }
}
