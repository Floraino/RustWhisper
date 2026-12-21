use super::*;
use rustwhisper::history::backup::{Counts, Outcome, Preview, Task};
use std::path::PathBuf;
use zeroize::Zeroizing;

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
        if let Some(message) = self.pending {
            ui.horizontal_wrapped(|ui| {
                if ui.style().animation_time > 0. {
                    ui.spinner();
                }
                ui.label(message);
            });
            return None;
        }
        if let Some(preview) = &self.preview {
            compare(ui, &preview.current, &preview.incoming);
            hint(ui, &preview.path.display().to_string());
            ui.add_space(8.);
            ui.label("O RustWhisper salvará e verificará uma cópia dos dados atuais neste PC, inclusive dos áudios válidos, com a mesma senha do arquivo.");
            hint(
                ui,
                "Os áudios vencidos ficam fora da restauração. As cópias guardadas não expiram.",
            );
            ui.add_space(8.);
            ui.checkbox(
                &mut self.confirmed,
                "Quero substituir os dados deste PC pelos do arquivo.",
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
                "Confira o conteúdo do arquivo .rwb antes de substituir os dados deste PC.",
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
                "Leve ditados, notas, reuniões, chats, estatísticas, dicionário, atalhos e preferências. Chaves, permissões, conexões e motores de IA ficam neste PC.",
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
                for label in ["Conteúdo", "Neste PC", "No arquivo"] {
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
mod tests {
    use super::*;

    #[test]
    fn create_requires_a_matching_password_and_opt_in_for_audio() {
        let mut form = Form::default();
        let file = PathBuf::from("exemplo.rwb");
        for invalid in ["", "   1234567", "ááááááá", &"x".repeat(257)] {
            *form.password = invalid.into();
            *form.repeat = invalid.into();
            assert!(form.submit(file.clone()).is_none());
        }
        *form.password = "  arquivo de teste ".into();
        *form.repeat = "arquivo de teste".into();
        assert!(form.submit(file.clone()).is_none());
        form.repeat = form.password.clone();
        let Some(Task::Create {
            password, audio, ..
        }) = form.submit(file.clone())
        else {
            panic!("Esperava a criação do backup");
        };
        assert!(!audio && *password == "  arquivo de teste ");
        assert!(form.busy() && form.password.is_empty() && form.repeat.is_empty());
        assert!(form.submit(file.clone()).is_none());
        form.complete(Ok(Outcome::Created(file)));
        assert!(!form.busy() && form.message.contains("exemplo.rwb"));
    }

    #[test]
    fn opening_only_requests_preview_and_clears_password_on_failure() {
        let mut form = Form {
            restore: true,
            ..Default::default()
        };
        *form.password = "arquivo de teste".into();
        assert!(matches!(
            form.submit("exemplo.rwb".into()),
            Some(Task::Preview { .. })
        ));
        assert!(form.busy());
        form.complete(Err("Arquivo inválido.".into()));
        assert!(!form.busy() && form.password.is_empty() && form.preview.is_none());
        assert_eq!(form.message, "Arquivo inválido.");
    }

    #[test]
    fn keyboard_switch_clears_secrets_and_audio_opt_in() {
        let mut form = Form {
            password: Zeroizing::new("senha fictícia".to_owned()),
            repeat: Zeroizing::new("senha fictícia".to_owned()),
            audio: true,
            ..Default::default()
        };
        let ctx = egui::Context::default();
        fonts(&ctx);
        apply(&ctx, false, false);
        for press in [false, true] {
            let mut input = egui::RawInput::default();
            if press {
                input.events.push(egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.set_width(392.);
                    let target = ui.id().with(("backup", 1usize));
                    ui.memory_mut(|m| m.request_focus(target));
                    assert!(form.show(ui, |_| panic!("Seletor indevido")).is_none());
                });
            });
        }
        assert!(form.restore && !form.audio && form.password.is_empty() && form.repeat.is_empty());
    }
}
