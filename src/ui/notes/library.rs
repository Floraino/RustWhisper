use super::*;

pub(super) enum FolderEdit {
    Name {
        id: Option<i64>,
        parent: Option<i64>,
        text: String,
    },
    Delete(i64),
}

impl Notebook {
    fn folder_action(&mut self, ui: &mut Ui) {
        let Some(edit) = &mut self.new_folder else {
            return;
        };
        let mut erase = None;
        let mut done = None;
        let mut cancel = false;
        card(ui).inner_margin(9).show(ui, |ui| {
            ui.set_width(ui.available_width());
            match edit {
                FolderEdit::Name { id, parent, text } => {
                    ui.label(if id.is_some() {
                        "Renomear pasta"
                    } else if parent.is_some() {
                        "Nova subpasta"
                    } else {
                        "Nova pasta"
                    });
                    let name = ui.add(
                        egui::TextEdit::singleline(text)
                            .hint_text("Nome da pasta")
                            .char_limit(128)
                            .desired_width(f32::INFINITY),
                    );
                    ui.ctx()
                        .accesskit_node_builder(name.id, |n| n.set_label("Nome da pasta"));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Salvar").clicked()
                            || (name.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        {
                            let db = self.db.as_ref().unwrap();
                            done = Some(match id {
                                Some(i) => db.rename_folder(*i, text).map(|_| Some(*i)),
                                None => db.add_folder(*parent, text).map(Some),
                            });
                        }
                        cancel = ui.button("Cancelar").clicked();
                    });
                }
                FolderEdit::Delete(id) => {
                    let name = self
                        .folders
                        .iter()
                        .find(|f| f.id == *id)
                        .map_or("", |f| f.name.as_str());
                    ui.label(format!("Excluir a pasta “{name}”?"));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Excluir").clicked() {
                            erase = Some(*id);
                        }
                        cancel = ui.button("Cancelar").clicked();
                    });
                }
            }
        });
        if let Some(id) = erase
            && self.save()
        {
            done = Some(self.db.as_ref().unwrap().delete_folder(id).map(|_| None));
        }
        if cancel {
            self.new_folder = None;
            self.error = None;
        }
        if let Some(result) = done {
            match result {
                Ok(filter) => {
                    self.filter = filter;
                    self.new_folder = None;
                    self.error = None;
                    self.reload();
                }
                Err(_) => {
                    self.error =
                        Some("Confira o nome da pasta. Só é possível excluir uma pasta vazia.")
                }
            }
        }
    }

    pub(super) fn library(&mut self, ui: &mut Ui) -> bool {
        let mut import = false;
        let mut open = None;
        ui.spacing_mut().button_padding = vec2(8., 5.);
        let h = ui.available_height();
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(title("Biblioteca", 15.));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("+ Pasta").clicked() && self.save() {
                    self.new_folder = Some(FolderEdit::Name {
                        id: None,
                        parent: None,
                        text: String::new(),
                    });
                }
            });
        });
        let max = (h - 84.).max(75.);
        egui::ScrollArea::vertical()
            .id_salt("biblioteca")
            .max_height(max)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                self.folder_action(ui);
                if ui
                    .selectable_label(self.filter.is_none(), "Todas as notas")
                    .clicked()
                {
                    self.filter = None;
                    self.new_folder = None;
                }
                for f in &self.folders {
                    ui.push_id(("folder", f.id), |ui| {
                        ui.horizontal(|ui| {
                            if f.parent.is_some() {
                                ui.add_space(14.);
                            }

                            let (r, _) =
                                ui.allocate_exact_size(vec2(16., 25.), egui::Sense::hover());
                            glyph(
                                ui,
                                Icon::Folder,
                                r.center(),
                                if self.filter == Some(f.id) {
                                    BLUE
                                } else {
                                    muted(ui)
                                },
                            );
                            if ui
                                .add(
                                    egui::Button::selectable(self.filter == Some(f.id), &f.name)
                                        .truncate(),
                                )
                                .on_hover_text(&f.name)
                                .clicked()
                            {
                                self.filter = Some(f.id);
                                self.new_folder = None;
                            }
                        });
                    });
                }
                if let Some(f) = self.folders.iter().find(|f| Some(f.id) == self.filter) {
                    let (id, parent, name) = (f.id, f.parent, f.name.clone());
                    ui.horizontal_wrapped(|ui| {
                        if parent.is_none()
                            && ui.small_button("+ Subpasta").clicked()
                            && self.save()
                        {
                            self.new_folder = Some(FolderEdit::Name {
                                id: None,
                                parent: Some(id),
                                text: String::new(),
                            });
                        }
                        if ui.small_button("Renomear").clicked() && self.save() {
                            self.new_folder = Some(FolderEdit::Name {
                                id: Some(id),
                                parent,
                                text: name,
                            });
                        }
                        if ui.small_button("Excluir").clicked() && self.save() {
                            self.new_folder = Some(FolderEdit::Delete(id));
                        }
                    });
                }
                ui.add_space(6.);
                line(ui);
                ui.add_space(5.);
                let mut count = 0;
                for n in &self.list {
                    if self.filter.is_some() && self.filter != n.folder {
                        continue;
                    }
                    count += 1;
                    let (rect, _) = ui
                        .allocate_exact_size(vec2(ui.available_width(), 54.), egui::Sense::hover());
                    let name = display(&n.title);
                    let response = control(ui, rect, ("note", n.id), name);
                    let active = self.id() == Some(n.id);
                    let k = motion(ui, response.id, active || response.hovered(), 0.16);
                    let p = ui.painter().with_clip_rect(rect.shrink(1.));
                    p.rect_filled(
                        rect,
                        8.,
                        if active { selected(ui) } else { surface(ui) }.gamma_multiply(k),
                    );
                    p.text(
                        rect.min + vec2(10., 8.),
                        Align2::LEFT_TOP,
                        name,
                        bold(13.5),
                        ui.visuals().text_color(),
                    );
                    p.text(
                        rect.min + vec2(10., 29.),
                        Align2::LEFT_TOP,
                        &n.stamp,
                        FontId::proportional(12.),
                        muted(ui),
                    );
                    if response.on_hover_text(name).clicked() {
                        open = Some(n.id);
                    }
                }
                if count == 0 {
                    ui.label(RichText::new("Nenhuma nota aqui.").color(muted(ui)));
                }
            });
        if let Some(id) = open {
            self.select(id);
        }
        line(ui);
        ui.horizontal_wrapped(|ui| {
            if ui.link("Importar do OpenWhispr").clicked() && self.save() {
                import = true;
            }
        });
        import
    }
}
