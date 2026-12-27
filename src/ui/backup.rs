use super::*;
use rustwhisper::history::backup::{Counts, Outcome, Preview, Task};
use std::path::PathBuf;
use zeroize::Zeroizing;

impl Panel {
    pub(super) fn backup_panel(&mut self, ui: &mut Ui) {
        if !self.live.backup_ready()
            || self.transfer.writing
            || self.notes.processing()
            || self.notes.media.busy()
            || self.meetings.review.busy()
            || self.chat.busy()
            || self.dictionary.saving
        {
            ui.label("Conclua as operações em andamento antes de fazer ou restaurar um backup.");
            return;
        }
        if self.failure.is_some() || !self.unsaved.is_empty() {
            ui.label("Confira os avisos no painel e copie os textos não salvos antes de reabrir o aplicativo.");
            return;
        }
        if self.backup.preview.is_some() {
            if self.downloading() {
                ui.label("Para restaurar, aguarde o download do modelo ou cancele na aba Voz.");
                return;
            }
            if self.meetings.connecting {
                ui.label("Aguarde a atualização do calendário antes de restaurar.");
                return;
            }
        }
        let panel = self.controller.desktop.panel;
        if let Some(task) = self
            .backup
            .show(ui, |save| crate::desktop::choose_backup(panel, save))
        {
            if !self.notes.save() {
                self.backup.complete(Err(
                    "Não consegui salvar a nota. Volte a Notas e confira o texto.".into(),
                ));
                return;
            }
            self.meetings.leave();
            self.send(Action::Backup(task));
        }
    }
}

pub(super) fn finished(ctx: &egui::Context, path: &std::path::Path) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ui.add_space((ui.available_height() * 0.25).min(170.));
        ui.vertical_centered(|ui| {
            ui.set_max_width(ui.available_width().min(520.));
            ui.label(title("Backup restaurado", 22.));
            ui.add_space(12.);
            ui.label("Saia e abra o RustWhisper de novo para usar seus dados e atalhos.");
            ui.add_space(20.);
            card(ui).inner_margin(16).show(ui, |ui| {
                ui.label(title("Cópia de segurança deste computador", 14.));
                ui.label(
                    "Para voltar aos dados anteriores, restaure este arquivo com a mesma senha.",
                );
                ui.label(egui::RichText::new(path.display().to_string()).color(accent(ui)));
                if ui.button("Copiar caminho").clicked() {
                    ctx.copy_text(path.display().to_string());
                }
            });
            ui.add_space(16.);
            if action(ui, true, "Sair do RustWhisper") {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    });
}

#[derive(Default)]
pub(super) struct Form {
    restore: bool,
    password: Zeroizing<String>,
    repeat: Zeroizing<String>,
    audio: bool,
    file: Option<PathBuf>,
    preview: Option<Box<Preview>>,
    confirmed: bool,
    pending: Option<&'static str>,
    message: String,
}

impl Form {
    pub(super) fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub(super) fn progress(&self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(ui.available_height() * 0.35);
            ui.vertical_centered(|ui| {
                if ui.style().animation_time > 0. {
                    ui.add(egui::Spinner::new().size(32.).color(accent(ui)));
                    ui.add_space(16.);
                }
                ui.label(title(self.pending.unwrap_or_default(), 17.));
                preferences::hint(ui, "Aguarde a conclusão antes de sair.");
            });
        });
    }

    pub(super) fn complete(&mut self, result: Result<Outcome, String>) {
        self.pending = None;
        self.confirmed = false;
        match result {
            Ok(Outcome::Preview(preview)) => self.preview = Some(preview),
            Ok(Outcome::Created(path)) => {
                self.message = format!("Backup salvo em {}", path.display())
            }
            Ok(Outcome::Restored(path)) => {
                self.message = format!("Cópia anterior em {}", path.display())
            }
            Err(message) => self.message = message,
        }
    }

    fn invalid(&self) -> Option<&'static str> {
        if self.password.trim().chars().count() < 8 || self.password.chars().count() > 256 {
            Some("Use de 8 a 256 caracteres.")
        } else if !self.restore && self.password != self.repeat {
            Some("As senhas precisam ser iguais.")
        } else {
            None
        }
    }

    fn submit(&mut self, path: PathBuf) -> Option<Task> {
        if self.busy() || self.preview.is_some() || self.invalid().is_some() {
            return None;
        }
        self.message.clear();
        self.repeat = Default::default();
        let password = std::mem::take(&mut self.password);
        Some(if self.restore {
            self.pending = Some("Verificando o arquivo…");
            Task::Preview { path, password }
        } else {
            self.pending = Some("Protegendo e salvando o backup…");
            Task::Create {
                path,
                password,
                audio: std::mem::take(&mut self.audio),
            }
        })
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        choose: impl Fn(bool) -> anyhow::Result<Option<PathBuf>>,
    ) -> Option<Task> {
        use preferences::{hint, selector, toggle};
        if self.busy() {
            return None;
        }
        if let Some(preview) = &self.preview {
            compare(ui, &preview.current, &preview.incoming);
            hint(ui, &preview.path.display().to_string());
            ui.add_space(8.);
            ui.label("O RustWhisper salvará e verificará uma cópia dos dados atuais neste dispositivo, inclusive dos áudios válidos, com a mesma senha do arquivo.");
            hint(
                ui,
                "Os áudios vencidos ficam fora da restauração. As cópias guardadas não expiram.",
            );
            hint(
                ui,
                "Ao terminar, será preciso reabrir o aplicativo. Salve seus rascunhos antes de continuar.",
            );
            ui.add_space(8.);
            check(
                ui,
                &mut self.confirmed,
                "Quero substituir os dados deste dispositivo pelos do arquivo.",
            );
            return ui
                .horizontal_wrapped(|ui| {
                    if ui.button("Cancelar").clicked() {
                        *self = Self {
                            restore: true,
                            ..Default::default()
                        };
                    } else if action(ui, self.confirmed, "Substituir dados") {
                        self.pending =
                            Some("Salvando a cópia de segurança e restaurando os dados…");
                        return self.preview.take().map(Task::Restore);
                    }
                    None
                })
                .inner;
        }
        if let Some(tab) = selector(
            ui,
            "backup",
            &["Criar backup", "Restaurar"],
            usize::from(self.restore),
        ) && tab != usize::from(self.restore)
        {
            *self = Self {
                restore: tab == 1,
                ..Default::default()
            };
            ui.ctx().request_repaint();
        }
        ui.add_space(10.);
        if self.restore {
            hint(
                ui,
                "Confira o conteúdo do arquivo .rwb antes de substituir os dados deste dispositivo.",
            );
            if ui.button("Escolher backup…").clicked() {
                match choose(false) {
                    Ok(Some(file)) => {
                        self.file = Some(file);
                        self.password = Default::default();
                        self.message.clear();
                    }
                    Err(_) => self.message = "Não consegui abrir o seletor de arquivos.".into(),
                    Ok(None) => {}
                }
            }
            if let Some(path) = &self.file {
                ui.label(path.display().to_string());
            }
        } else {
            hint(
                ui,
                "Leve ditados, notas, reuniões, chats, estatísticas, dicionário, atalhos e preferências. Chaves, permissões, conexões e motores de IA ficam neste dispositivo.",
            );
            ui.add_space(8.);
            preferences::group(ui, "Incluir gravações", |ui| {
                if toggle(ui, "backup-audio", "inclusão de gravações", self.audio) {
                    self.audio = !self.audio;
                }
            });
            hint(
                ui,
                "Só entram áudios dentro do prazo. Eles permanecem no arquivo até você apagá-lo.",
            );
        }
        ui.add_space(10.);
        if !self.restore || self.file.is_some() {
            secret(ui, "Senha do backup", &mut self.password);
            if !self.restore {
                secret(ui, "Repita a senha", &mut self.repeat);
                hint(
                    ui,
                    "Guarde a senha em local seguro. Sem ela, você perde o acesso ao backup.",
                );
            }
            let invalid = self.invalid();
            if let Some(reason) = invalid {
                hint(ui, reason);
            }
            ui.add_space(8.);
            let label = if self.restore {
                "Ver prévia"
            } else {
                "Salvar backup…"
            };
            if action(ui, invalid.is_none(), label) {
                let path = if self.restore {
                    Ok(self.file.clone())
                } else {
                    choose(true)
                };
                match path {
                    Ok(Some(path)) => return self.submit(path),
                    Err(_) => self.message = "Não consegui abrir o seletor de arquivos.".into(),
                    Ok(None) => {}
                }
            }
        }
        if !self.message.is_empty() {
            ui.label(&self.message);
        }
        None
    }
}

fn secret(ui: &mut Ui, name: &str, value: &mut String) {
    let label = ui.label(title(name, 14.));
    let mut field = egui::TextEdit::singleline(value)
        .password(true)
        .margin(Margin::symmetric(12, 8))
        // O caractere extra deixa a validação detectar uma senha colada longa demais.
        .char_limit(257)
        .desired_width(f32::INFINITY)
        .show(ui);
    field.state.clear_undoer();
    field.response.labelled_by(label.id);
}

fn action(ui: &mut Ui, enabled: bool, text: &str) -> bool {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).color(Color32::WHITE))
            .fill(Color32::from_rgb(49, 95, 205)),
    )
    .clicked()
}

fn compare(ui: &mut Ui, here: &Counts, file: &Counts) {
    ui.label(title("Confira antes de restaurar", 15.));
    card(ui).inner_margin(14).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Grid::new("backup-preview")
            .spacing(vec2(16., 6.))
            .show(ui, |ui| {
                for label in ["Conteúdo", "Neste dispositivo", "No arquivo"] {
                    ui.label(title(label, 14.));
                }
                ui.end_row();
                for (label, old, new) in [
                    ("Ditados", here.dictations, file.dictations),
                    ("Palavras ditadas", here.words, file.words),
                    ("Notas", here.notes, file.notes),
                    ("Reuniões", here.meetings, file.meetings),
                    ("Chats", here.chats, file.chats),
                    ("Dicionário e atalhos", here.rules, file.rules),
                    ("Trechos de áudio", here.recordings, file.recordings),
                ] {
                    ui.label(label);
                    ui.label(old.to_string());
                    ui.label(RichText::new(new.to_string()).color(accent(ui)));
                    ui.end_row();
                }
            });
    });
}

#[cfg(test)]
mod tests;
