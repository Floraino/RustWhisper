use super::*;
use crate::controller::{CompareModel, Voice};
use rustwhisper::models::MODELS;
use std::sync::mpsc::{self, Receiver, TryRecvError};

pub(super) struct Comparison {
    pub id: i64,
    pub cancel: crate::controller::Cancel,
    pub before: String,
    pub model: CompareModel,
    pub pending: Option<Receiver<anyhow::Result<String>>>,
    pub after: Option<String>,
}

impl Panel {
    pub(super) fn compare(&mut self, ui: &mut Ui, height: f32) {
        let Some(c) = &mut self.comparison else {
            return;
        };
        let mut action = None;
        let mut close = false;
        Frame::new().inner_margin(20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(title("Transcrever novamente", 18.));
            preferences::hint(
                ui,
                "Escolha um modelo instalado. A comparação acontece neste dispositivo.",
            );
            ui.add_space(8.);
            if let Some(pending) = &c.pending {
                match pending.try_recv() {
                    Ok(Ok(text)) => {
                        c.after = Some(text);
                        c.pending = None;
                    }
                    Err(TryRecvError::Empty) => {
                        ui.ctx().request_repaint_after(Duration::from_millis(100))
                    }
                    _ => {
                        self.feedback =
                            "Não consegui transcrever. Confira a gravação e o modelo.".into();
                        c.pending = None;
                    }
                }
            }
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(c.pending.is_none(), |ui| {
                    egui::ComboBox::from_id_salt("compare")
                        .selected_text(c.model.name())
                        .show_ui(ui, |ui| {
                            for model in MODELS
                                .into_iter()
                                .map(CompareModel::Whisper)
                                .chain([CompareModel::Nemotron])
                                .filter(|m| m.installed())
                            {
                                if ui
                                    .selectable_value(&mut c.model, model, model.name())
                                    .changed()
                                {
                                    c.after = None;
                                }
                            }
                        });
                });
                if c.pending.is_some() {
                    ui.spinner();
                    ui.label("Transcrevendo…");
                } else if ui
                    .add_enabled(c.model.installed(), egui::Button::new("Transcrever"))
                    .clicked()
                {
                    self.feedback.clear();
                    let (tx, rx) = mpsc::channel();
                    action = Some(Voice::Compare(c.id, c.model, tx, c.cancel.0.clone()));
                    c.pending = Some(rx);
                    c.after = None;
                }
            });
            ui.add_space(12.);
            egui::ScrollArea::vertical()
                .id_salt(("versions", c.id))
                .max_height(height - 235.)
                .show(ui, |ui| {
                    ui.label(title("Texto atual", 14.).color(muted(ui)));
                    ui.add(egui::Label::new(c.before.as_str()).wrap().selectable(true));
                    if let Some(new) = &c.after {
                        ui.add_space(10.);
                        ui.label(title("Nova transcrição", 14.).color(accent(ui)));
                        ui.add(egui::Label::new(new.as_str()).wrap().selectable(true));
                    }
                });
            ui.add_space(12.);
            if !self.feedback.is_empty() {
                ui.label(&self.feedback);
            }
            if c.after.is_some() {
                preferences::hint(
                    ui,
                    "Substituir troca o texto e o original sem alterar as estatísticas.",
                );
            }
            ui.horizontal_wrapped(|ui| {
                close = ui.button("Cancelar").clicked();
                if let Some(new) = &c.after
                    && {
                        let (rect, _) =
                            ui.allocate_exact_size(vec2(151., 34.), egui::Sense::hover());
                        primary(ui, rect, "Substituir texto")
                    }
                {
                    action = Some(Voice::Replace(c.id, new.clone()));
                    close = true;
                }
            });
        });
        if let Some(a) = action {
            self.send(Action::Voice(a));
        }
        if close {
            self.open(Dialog::None);
        }
    }
}
