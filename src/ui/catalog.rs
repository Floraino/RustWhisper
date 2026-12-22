use super::*;
use crate::{controller::Voice, settings::IDLE};
use rustwhisper::{
    language::{LANGUAGES, Language},
    models::{MODELS, Model},
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};

struct Download {
    model: Model,
    bytes: Arc<AtomicU64>,
    cancel: Arc<AtomicBool>,
    result: Receiver<anyhow::Result<()>>,
}

impl Drop for Download {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Download {
    fn new(ctx: egui::Context, model: Model, panel: crate::desktop::PanelWindow) -> Self {
        let (tx, result) = mpsc::channel();
        let job = Self {
            model,
            bytes: Arc::default(),
            cancel: Arc::default(),
            result,
        };
        let bytes = job.bytes.clone();
        let cancel = job.cancel.clone();
        std::thread::spawn(move || {
            let outcome = model.download(&cancel, |n| {
                bytes.store(n, Ordering::Relaxed);
                panel.wake(&ctx);
            });
            let _ = tx.send(outcome);
            panel.wake(&ctx);
        });
        job
    }
}

#[derive(Default)]
pub(super) struct Catalog {
    download: Option<Download>,
    pub removing: Option<Model>,
    pub disable: bool,
}

impl Panel {
    pub(super) fn downloading(&self) -> bool {
        self.catalog.download.is_some()
    }

    pub(super) fn poll_download(&mut self) {
        let Some(job) = &self.catalog.download else {
            return;
        };
        let message = match job.result.try_recv() {
            Ok(Ok(())) => format!("{} instalado. Selecione Usar para ativar.", job.model.name),
            Ok(Err(e)) => e.to_string(),
            Err(TryRecvError::Disconnected) => "Download interrompido.".into(),
            Err(TryRecvError::Empty) => return,
        };
        self.catalog.download = None;
        self.notify(message);
    }

    pub(super) fn retention(&mut self, ui: &mut Ui) {
        let days = self.live.settings.retention;
        preferences::group(ui, "Guardar gravações", |ui| {
            if preferences::toggle(ui, "retention", "gravação no histórico", days != 0) {
                if days == 0 {
                    self.send(Action::Voice(Voice::Retention(7, false)));
                } else {
                    self.catalog.disable = true;
                }
            }
        });
        if self.catalog.disable {
            ui.label("Desativar gravações e apagar os áudios salvos? Seus textos serão mantidos.");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Cancelar").clicked() {
                    self.catalog.disable = false;
                }
                if ui.button("Manter até vencer").clicked() {
                    self.catalog.disable = false;
                    self.send(Action::Voice(Voice::Retention(0, false)));
                }
                if ui.button("Apagar agora").clicked() {
                    self.catalog.disable = false;
                    self.send(Action::Voice(Voice::Retention(0, true)));
                }
            });
        } else if days > 0 {
            ui.horizontal_wrapped(|ui| {
                ui.label("Guardar novos áudios por");
                let mut n = days;
                let r = ui.add(
                    egui::DragValue::new(&mut n)
                        .range(1..=90)
                        .speed(0.25)
                        .suffix(if days == 1 { " dia" } else { " dias" }),
                );
                if r.changed() {
                    self.send(Action::Voice(Voice::Retention(n, false)));
                }
            });
            preferences::hint(
                ui,
                "De 1 a 90 dias. As gravações anteriores mantêm o prazo original. Excluir o texto também apaga o áudio.",
            );
        } else {
            preferences::hint(
                ui,
                "Ative para ouvir e transcrever de novo neste dispositivo. O prazo inicial é de 7 dias.",
            );
        }
        ui.add_space(16.);
    }

    pub(super) fn models(&mut self, ui: &mut Ui) {
        let cfg = self.live.settings;
        ui.horizontal_wrapped(|ui| {
            let label = ui.label(title("Idioma da fala", 14.));
            let mut language = cfg.language;
            egui::ComboBox::from_id_salt("language")
                .selected_text(language.name)
                .show_ui(ui, |ui| {
                    for option in LANGUAGES {
                        ui.selectable_value(&mut language, option, option.name);
                    }
                })
                .response
                .labelled_by(label.id);
            if language != cfg.language {
                self.send(Action::Voice(Voice::Language(language)));
            }
        });
        preferences::hint(
            ui,
            if cfg.language == Language::default() {
                "Vale para ditados, notas, arquivos e reuniões, a partir da próxima fala."
            } else if cfg.language.code().is_none() {
                "Falas curtas podem ser reconhecidas no idioma errado. Se acontecer, escolha o idioma. A correção com tom só funciona em Português (Brasil)."
            } else {
                "Vale a partir da próxima fala. A correção com tom só funciona em Português (Brasil)."
            },
        );
        ui.add_space(12.);
        {
            let available = rustwhisper::engine::nemotron_available();
            let current = cfg.uses_nemotron();
            let mut chosen = current;
            ui.horizontal_wrapped(|ui| {
                ui.label(title("Motor do ditado", 14.));
                ui.selectable_value(&mut chosen, false, "Whisper");
                ui.add_enabled_ui(available, |ui| {
                    ui.selectable_value(&mut chosen, true, "Nemotron");
                });
            });
            if chosen != current {
                self.send(Action::Voice(Voice::Dictation(chosen)));
            }
            if available {
                preferences::hint(
                    ui,
                    "Nemotron Streaming 3.5 Q5 mostra a prévia na bolinha. Reuniões e arquivos usam o modelo Whisper abaixo.",
                );
            } else if cfg!(windows) {
                preferences::hint(
                    ui,
                    "Instale o motor e o modelo Nemotron para habilitar a opção.",
                );
            } else {
                preferences::hint(
                    ui,
                    "Nesta prévia, a opção Nemotron está disponível no Windows.",
                );
            }
            ui.add_space(12.);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(title("Liberar memória por inatividade", 14.));
            let mut minutes = cfg.idle;
            let label = |n| {
                if n == 0 {
                    "Nunca".to_owned()
                } else {
                    format!("{n} min")
                }
            };
            egui::ComboBox::from_id_salt("idle")
                .selected_text(label(minutes))
                .show_ui(ui, |ui| {
                    for n in IDLE {
                        ui.selectable_value(&mut minutes, n, label(n));
                    }
                });
            if minutes != cfg.idle {
                self.send(Action::Voice(Voice::Idle(minutes)));
            }
        });
        ui.add_space(12.);
        card(ui)
            .inner_margin(Margin::symmetric(15, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                for (i, model) in MODELS.into_iter().enumerate() {
                    if i > 0 {
                        line(ui);
                    }
                    ui.push_id(model.id, |ui| {
                        let job = self.catalog.download.as_ref().filter(|d| d.model == model);
                        let active = cfg.model == model;
                        let installed = model.installed();
                        let mut start = false;
                        let mut action = None;
                        ui.horizontal(|ui| {
                            ui.set_min_height(37.);
                            ui.label(title(model.name, 14.));
                            ui.label(
                                RichText::new(format!("{} MB", model.bytes.div_ceil(1_000_000)))
                                    .size(12.)
                                    .color(muted(ui)),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(d) = job {
                                    if ui.button("Cancelar").clicked() {
                                        d.cancel.store(true, Ordering::Relaxed);
                                    }
                                } else if !installed {
                                    start = ui
                                        .add_enabled(
                                            self.catalog.download.is_none(),
                                            egui::Button::new("Baixar"),
                                        )
                                        .clicked();
                                } else if active {
                                    ui.label(title("Em uso", 13.).color(accent(ui)));
                                } else {
                                    let (rect, _) = ui
                                        .allocate_exact_size(vec2(26., 26.), egui::Sense::hover());
                                    if icon_button(ui, rect, "Remover modelo", Icon::Trash) {
                                        self.catalog.removing = Some(model);
                                    }
                                    if ui.button("Usar").clicked() {
                                        action = Some(Voice::Model(model));
                                    }
                                }
                            });
                        });
                        if let Some(d) = job {
                            let ratio = d.bytes.load(Ordering::Relaxed) as f32 / model.bytes as f32;
                            ui.add(
                                egui::ProgressBar::new(ratio)
                                    .desired_width(ui.available_width())
                                    .show_percentage(),
                            );
                        }
                        if start {
                            self.catalog.download = Some(Download::new(
                                ui.ctx().clone(),
                                model,
                                self.controller.desktop.panel,
                            ));
                        }
                        if self.catalog.removing == Some(model) && !active {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Remover este modelo do dispositivo?");
                                if ui.button("Cancelar").clicked() {
                                    self.catalog.removing = None;
                                }
                                if ui.button("Remover").clicked() {
                                    action = Some(Voice::Remove(model));
                                }
                            });
                        }
                        if let Some(a) = action {
                            self.catalog.removing = None;
                            self.send(Action::Voice(a));
                        }
                    });
                }
            });
        ui.add_space(6.);
        preferences::hint(
            ui,
            "Q5 ocupa menos espaço. O modelo local também gera a prévia quando a nuvem está ativa.",
        );
    }
}
