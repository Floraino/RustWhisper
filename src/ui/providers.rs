use super::*;
use crate::controller::Voice;
use rustwhisper::cloud::Provider;
use zeroize::Zeroizing;

#[derive(Default)]
pub(super) struct Cloud {
    selected: Option<Provider>,
    key: Zeroizing<String>,
    saved: Option<bool>,
    removing: bool,
}

impl Panel {
    pub(super) fn providers(&mut self, ui: &mut Ui) {
        let active = self.live.settings.provider;
        card(ui).inner_margin(16).show(ui,|ui|{
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui|{
                ui.label(title(match active{
                    Some(p)=>format!("Transcrição final pela {}",p.name()),
                    None=>"Transcrição local".to_owned()
                },15.));
                if active.is_some() && ui.button("Usar só este dispositivo").clicked(){
                    self.send(Action::Voice(Voice::Provider(None)));
                }
            });
            preferences::hint(ui,"A prévia é sempre local. Se o serviço falhar, o Whisper deste dispositivo termina o ditado.");
        });
        ui.add_space(16.);
        let providers = [Provider::Groq, Provider::OpenAI, Provider::OpenRouter];
        let selected = self.cloud.selected.or(active).unwrap_or(Provider::Groq);
        let idx = providers.iter().position(|p| *p == selected).unwrap();
        if let Some(i) = preferences::selector(ui, "services", &providers.map(|p| p.name()), idx)
            && i != idx
        {
            self.cloud = Cloud {
                selected: Some(providers[i]),
                ..Default::default()
            };
            self.feedback.clear();
            ui.ctx().request_repaint();
            return;
        }
        ui.add_space(12.);
        let chat_only = selected == Provider::OpenRouter;
        let model = match selected {
            Provider::Groq => "Whisper Large V3 Turbo",
            Provider::OpenAI => "GPT Transcribe",
            Provider::OpenRouter => "Chat com OpenRouter",
        };
        ui.label(title(model, 15.));
        if chat_only {
            preferences::hint(
                ui,
                "No chat, cada envio pede confirmação. O OpenRouter encaminha a pergunta e os trechos à OpenAI. O áudio permanece no dispositivo.",
            );
        } else {
            preferences::hint(
                ui,
                &format!(
                    "Ao ativar, cada ditado finalizado envia o áudio completo à {}. O serviço pode cobrar pelo uso. Cancelar depois do envio não desfaz a transferência.",
                    selected.name()
                ),
            );
        }
        ui.add_space(15.);
        let label = ui.label(title("Chave de API", 14.));
        self.cloud.selected = Some(selected);
        if self.cloud.saved.is_none() {
            self.cloud.saved = selected.has_key().ok();
        }
        let Some(saved) = self.cloud.saved else {
            ui.label("Não consegui acessar o cofre do sistema.");
            return;
        };
        preferences::hint(
            ui,
            if saved {
                "Chave salva no cofre do sistema."
            } else {
                "A chave fica no cofre do sistema. Salvar a chave não ativa o serviço."
            },
        );
        if active == Some(selected) {
            preferences::hint(ui, "Para alterar ou excluir a chave, volte ao modo local.");
            return;
        }
        ui.add_space(5.);
        let mut field = egui::TextEdit::singleline(&mut *self.cloud.key)
            .password(true)
            .margin(Margin::symmetric(12, 8))
            .hint_text(if saved {
                "Nova chave de API"
            } else {
                "Cole sua chave de API"
            })
            .char_limit(1024)
            .desired_width(f32::INFINITY)
            .show(ui);
        field.state.clear_undoer();
        field.response.labelled_by(label.id);
        ui.add_space(6.);
        let typed = !self.cloud.key.trim().is_empty();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    typed,
                    egui::Button::new(if saved {
                        "Trocar chave"
                    } else {
                        "Salvar chave"
                    }),
                )
                .clicked()
            {
                let result = selected.set_key(self.cloud.key.trim());
                self.cloud.key = Default::default();
                self.cloud.removing = false;
                self.feedback = match result {
                    Ok(()) => {
                        self.cloud.saved = Some(true);
                        "Chave salva.".into()
                    }
                    Err(e) => e.to_string(),
                };
            }
            if saved && !typed && !self.cloud.removing {
                if !chat_only && {
                    let (rect, _) = ui.allocate_exact_size(vec2(138., 34.), egui::Sense::hover());
                    primary(ui, rect, &format!("Ativar {}", selected.name()))
                } {
                    self.feedback.clear();
                    self.send(Action::Voice(Voice::Provider(Some(selected))));
                }
                if ui.button("Excluir chave").clicked() {
                    self.cloud.removing = true;
                }
            }
        });
        if self.cloud.removing {
            ui.horizontal_wrapped(|ui| {
                ui.label("Apagar a chave deste serviço?");
                if ui.button("Cancelar").clicked() {
                    self.cloud.removing = false;
                }
                if ui.button("Apagar").clicked() {
                    self.feedback = match selected.clear_key() {
                        Ok(()) => {
                            self.cloud.saved = Some(false);
                            "Chave apagada.".into()
                        }
                        Err(e) => e.to_string(),
                    };
                    self.cloud.removing = false;
                }
            });
        }
    }
}
