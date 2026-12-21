use super::*;

impl Chat {
    pub(super) fn changed(&self, source: &Source) -> bool {
        self.changed_sources
            .contains(&(source.origin, source.revision))
    }

    pub(super) fn reload(&mut self, db: &History) -> anyhow::Result<()> {
        self.has_archived = !db.chats("", true)?.is_empty();
        self.list = db.chats(self.search.as_deref().unwrap_or_default(), self.archive)?;
        if let Some(id) = self.id {
            self.turns = db.turns(id)?;
            self.changed_sources.clear();
            if self.turns.is_empty() {
                self.id = None;
                self.service = None;
                self.generation += 1;
            }
            for s in self.turns.iter().flat_map(|turn| &turn.answer.sources) {
                if !db.source_current(s)? {
                    self.changed_sources.push((s.origin, s.revision));
                }
            }
        }
        self.stale = false;
        Ok(())
    }

    pub(super) fn library(&mut self, ui: &mut Ui, db: &History) -> anyhow::Result<()> {
        ui.spacing_mut().button_padding = vec2(9., 6.);
        let w = ui.available_width();
        if row(ui, "Novo chat", None) {
            self.switch(Switch::New);
        }
        if row(ui, "Pesquisar chats", Some(Icon::Search)) {
            self.search = Some(String::new());
            self.stale = true;
            ui.memory_mut(|m| m.request_focus("search-chats".into()));
        }
        if let Some(q) = &mut self.search {
            ui.horizontal(|ui| {
                let r = ui.add(
                    egui::TextEdit::singleline(q)
                        .char_limit(256)
                        .id("search-chats".into())
                        .desired_width(w - 48.)
                        .hint_text("Pesquisar…"),
                );
                ui.ctx()
                    .accesskit_node_builder(r.id, |n| n.set_label("Pesquisar nas conversas"));
                self.stale |= r.changed();
                if ui.button("×").on_hover_text("Limpar busca").clicked() {
                    self.stale = true;
                    q.clear();
                    r.surrender_focus();
                }
            });
        }
        if !self.list.is_empty() || self.has_archived || self.archive || self.search.is_some() {
            ui.add_space(6.);
            ui.horizontal(|ui| {
                if ui.selectable_label(!self.archive, "Recentes").clicked() && self.archive
                    || ui.selectable_label(self.archive, "Arquivados").clicked() && !self.archive
                {
                    self.switch(Switch::Archive);
                }
            });
        }
        if self.stale {
            self.reload(db)?;
        }
        if self.list.is_empty() {
            if self.search.is_some() || self.archive {
                ui.label(RichText::new("Nenhuma conversa aqui.").color(muted(ui)));
                return Ok(());
            }
            ui.add_space((ui.available_height() * 0.48 - 66.).max(4.));
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(108., 94.), egui::Sense::hover());
                for (i, y) in [0., 32., 64.].into_iter().enumerate() {
                    let line = Rect::from_min_size(r.min + vec2(0., y), vec2(108., 28.));
                    let k = if i == 1 { 1. } else { 0.45 };
                    ui.painter().rect_stroke(
                        line,
                        7.,
                        Stroke::new(1_f32, border(ui).gamma_multiply(k)),
                        StrokeKind::Inside,
                    );
                    glyph(
                        ui,
                        Icon::Chat,
                        line.left_center() + vec2(16., 0.),
                        border(ui).gamma_multiply(k),
                    );
                    for (dy, len) in [(-4., 62.), (4., 34.)] {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                line.left_center() + vec2(30., dy - 2.),
                                vec2(len, 4.),
                            ),
                            3.,
                            border(ui).gamma_multiply(k),
                        );
                    }
                }
                ui.add_space(10.);
                ui.label(title("Nenhuma conversa ainda", 13.5));
                ui.label(
                    RichText::new("Suas conversas com o assistente aparecerão aqui.")
                        .color(muted(ui))
                        .size(12.5),
                );
            });
            return Ok(());
        }
        let mut open = None;
        egui::ScrollArea::vertical()
            .id_salt("threads")
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut last = "";
                for conversation in &self.list {
                    let date = conversation.stamp.split_whitespace().next().unwrap_or("");
                    if date != last {
                        ui.add_space(7.);
                        ui.label(RichText::new(date).size(11.5).color(muted(ui)));
                        last = date;
                    }
                    let label = conversation.title.replace(['\r', '\n'], " ");
                    let button = egui::Button::selectable(self.id == Some(conversation.id), label)
                        .truncate();
                    if ui
                        .push_id(conversation.id, |ui| {
                            ui.add_sized([ui.available_width(), 33.], button)
                        })
                        .inner
                        .clicked()
                    {
                        open = Some(conversation.id);
                    }
                }
            });
        if let Some(id) = open {
            if self.id != Some(id) {
                self.switch(Switch::Conversation(id));
                self.reload(db)?;
            }
            self.sidebar = false;
        }
        Ok(())
    }

    pub(super) fn manage(&mut self, ui: &mut Ui, db: &History) -> anyhow::Result<()> {
        let Some(id) = self.id else { return Ok(()) };
        if self.deleting {
            ui.label("Excluir esta conversa?");
            if ui.button("Cancelar").clicked() {
                self.deleting = false;
            }
            if ui.button("Confirmar exclusão").clicked() {
                db.delete_chat(id)?;
                self.new_chat();
                self.reload(db)?;
            }
        } else {
            if ui
                .button(if self.archive {
                    "Restaurar"
                } else {
                    "Arquivar"
                })
                .clicked()
            {
                if !self.draft.trim().is_empty() {
                    self.problem = Some("Termine ou limpe a pergunta antes de arquivar.".into());
                    return Ok(());
                }
                db.archive_chat(id, !self.archive)?;
                self.new_chat();
                self.reload(db)?;
            }
            if ui.button("Excluir").clicked() {
                self.deleting = true;
            }
        }
        Ok(())
    }
}

fn row(ui: &mut Ui, text: &str, icon: Option<Icon>) -> bool {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.), egui::Sense::hover());
    let b = control(ui, r, text, text);
    let k = motion(ui, b.id, b.hovered(), 0.14);
    ui.painter()
        .rect_filled(r, 6., surface(ui).gamma_multiply(k));
    let c = r.left_center() + vec2(16., 0.);
    let fg = ui.visuals().text_color();
    if let Some(icon) = icon {
        glyph(ui, icon, c, fg)
    } else {
        for d in [vec2(6., 0.), vec2(0., 6.)] {
            ui.painter()
                .line_segment([c - d, c + d], Stroke::new(1.3_f32, fg));
        }
    }
    ui.painter()
        .text(c + vec2(17., 0.), Align2::LEFT_CENTER, text, bold(14.), fg);
    b.clicked()
}
