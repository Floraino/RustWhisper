use super::*;
use rustwhisper::cloud::{Provider, Route, chat};
use rustwhisper::dev::{self, Config, PROGRAMS, Proposal};

#[derive(Default)]
pub(super) struct Form {
    // `None` esconde o modo: não há arquivo de ativação neste computador.
    config: Option<Config>,
    error: String,
    words: String,
    notice: String,
    route: Option<Route>,
    checked: Option<Instant>,
    id: u64,
    pub(super) request: String,
    pub(super) picks: Vec<(String, bool)>,
}

impl Form {
    pub fn reload(&mut self) {
        match Config::load() {
            Ok(config) => {
                self.words = config.as_ref().map(|c| c.words.clone()).unwrap_or_default();
                self.config = config;
                self.error.clear();
            }
            Err(e) => {
                self.config = None;
                self.error = e.to_string();
            }
        }
        self.notice.clear();
        self.route = Route::selected().ok().flatten();
    }

    fn save(&mut self, config: Config) {
        // Outra cópia ou uma edição à mão não pode ser desfeita por um clique.
        if Config::load().ok().flatten() != self.config {
            self.reload();
            self.notice = "O arquivo do Modo Dev mudou. Confira e tente de novo.".into();
            return;
        }
        self.notice = match config.save() {
            Ok(()) => {
                self.config = Some(config);
                String::new()
            }
            Err(e) => e.to_string(),
        };
    }

    pub(super) fn receive(&mut self, id: u64, proposal: &Proposal) {
        self.id = id;
        self.request = proposal.request.clone();
        self.picks = proposal
            .suggestions
            .iter()
            .map(|s| (s.clone(), true))
            .collect();
    }

    pub(super) fn original(&mut self, proposal: &Proposal) {
        self.request = proposal.speech.clone();
        self.picks.iter_mut().for_each(|(_, on)| *on = false);
    }

    pub(super) fn text(&self) -> String {
        if self.request.trim().is_empty() {
            return String::new();
        }
        dev::compose(
            &self.request,
            self.picks
                .iter()
                .filter(|(_, on)| *on)
                .map(|(s, _)| s.as_str()),
        )
    }

    fn destination(&self) -> String {
        match self.route {
            None => "Nenhum destino em IA e consumo. O modo usa só a base deste computador.".into(),
            Some(Route::Paid(Provider::OpenAI)) => {
                format!(
                    "Destino: OpenAI, modelo {}. Cada fala enviada pode custar, antes mesmo da conferência.",
                    chat::DEV_MODEL
                )
            }
            Some(route) => format!("Destino: {}.", route.label()),
        }
    }
}

impl Panel {
    pub(super) fn receive_proposal(&mut self, ctx: &egui::Context, next: &Live) {
        let Some(proposal) = next.proposal.as_ref().filter(|_| self.dev.id != next.id) else {
            return;
        };
        self.dev.receive(next.id, proposal);
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        #[cfg(windows)]
        self.controller.desktop.panel.raise();
        ctx.request_repaint();
    }

    /// Chave rápida na tela inicial.
    pub(super) fn dev_switch(&mut self, ui: &mut Ui) {
        if !self.dev.error.is_empty() {
            ui.label(&self.dev.error);
            return;
        }
        let Some(config) = self.dev.config.clone() else {
            return;
        };
        ui.add_space(12.);
        let mut adjust = false;
        preferences::group(ui, "Modo Dev", |ui| {
            if preferences::toggle(ui, "dev-home", "Modo Dev", config.enabled) {
                self.dev.save(Config {
                    enabled: !config.enabled,
                    ..config.clone()
                });
            }
            adjust = ui.button("Ajustar").clicked();
        });
        if !self.dev.notice.is_empty() {
            ui.label(&self.dev.notice);
        }
        if adjust {
            self.open(Dialog::Settings);
        }
    }

    pub(super) fn dev_settings(&mut self, ui: &mut Ui) {
        let Some(mut config) = self.dev.config.clone() else {
            return;
        };
        let before = config.clone();
        ui.label(title("Modo Dev", 15.));
        preferences::hint(
            ui,
            "Transforma o que você fala num pedido melhor de front-end e UI/UX. Você confere antes de usar. Vale nos programas marcados.",
        );
        if self
            .dev
            .checked
            .is_none_or(|at| at.elapsed() > Duration::from_secs(1))
        {
            self.dev.checked = Some(Instant::now());
            self.dev.route = Route::selected().ok().flatten();
        }
        preferences::hint(ui, &self.dev.destination());
        if let Some(route) = self.dev.route {
            let mut allowed = config.ai == route.label();
            if ui
                .checkbox(
                    &mut allowed,
                    "Enviar minhas falas do Modo Dev a este destino",
                )
                .changed()
            {
                config.ai = if allowed {
                    route.label().into()
                } else {
                    String::new()
                };
            }
        }
        if ui.button("Abrir IA e consumo").clicked() {
            self.tab = preferences::ECONOMY;
        }
        ui.add_space(8.);
        preferences::group(ui, "Ligado", |ui| {
            if preferences::toggle(ui, "dev-settings", "Modo Dev", config.enabled) {
                config.enabled = !config.enabled;
            }
        });
        for ((name, ..), on) in PROGRAMS.iter().zip(&mut config.programs) {
            ui.checkbox(on, *name);
        }
        if config != before {
            self.dev.save(config);
        }
        ui.add_space(10.);
        let label = ui.label(title("Minhas palavras", 14.));
        preferences::hint(
            ui,
            "Uma por linha, no formato: como eu falo = termo. Exemplo: telinha de números = dashboard",
        );
        ui.add(
            egui::TextEdit::multiline(&mut self.dev.words)
                .desired_rows(3)
                .char_limit(20_000)
                .desired_width(f32::INFINITY),
        )
        .labelled_by(label.id);
        let changed = self
            .dev
            .config
            .as_ref()
            .is_some_and(|c| c.words != self.dev.words);
        if ui
            .add_enabled(changed, egui::Button::new("Salvar palavras"))
            .clicked()
            && let Some(config) = self.dev.config.clone()
        {
            self.dev.save(Config {
                words: self.dev.words.clone(),
                ..config
            });
        }
        if !self.dev.notice.is_empty() {
            ui.label(&self.dev.notice);
        }
        ui.add_space(17.);
    }

    pub(super) fn dev_review(&mut self, ui: &mut Ui) {
        let Some(proposal) = self.live.proposal.clone() else {
            return;
        };
        let before = self.dev.text();
        let mut choice = None;
        let mut cancel = false;
        card(ui).inner_margin(18).show(ui, |ui| {
            ui.set_width(ui.available_width());
            choice = review(
                ui,
                &mut self.dev,
                &proposal,
                self.live.can_insert,
                &mut cancel,
            );
        });
        let text = self.dev.text();
        if let Some(choice) = choice {
            self.send(Action::Approve(self.dev.id, text, choice));
        } else if text != before {
            self.send(Action::Rewrite(self.dev.id, text));
        }
        if cancel {
            self.send(Action::Cancel);
        }
    }
}

pub(super) fn review(
    ui: &mut Ui,
    form: &mut Form,
    proposal: &Proposal,
    can_insert: bool,
    cancel: &mut bool,
) -> Option<Choice> {
    let mut choice = None;
    ui.label(title("Conferir pedido · Modo Dev", 16.));
    if !proposal.notice.is_empty() {
        ui.label(RichText::new(proposal.notice).color(accent(ui)));
    }
    ui.add_space(8.);
    let label = ui.label(title("Pedido", 14.));
    egui::ScrollArea::vertical()
        .id_salt("dev-request")
        .max_height(180.)
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut form.request)
                    .id_salt("dev-request-text")
                    .desired_rows(3)
                    .font(FontId::proportional(16.))
                    .margin(Margin::symmetric(12, 8))
                    .desired_width(f32::INFINITY),
            )
            .labelled_by(label.id);
        });
    if !form.picks.is_empty() {
        ui.add_space(8.);
        ui.label(title("Sugestões", 14.));
        for (text, on) in &mut form.picks {
            ui.horizontal_wrapped(|ui| ui.checkbox(on, text.as_str()));
        }
    }
    ui.add_space(8.);
    egui::CollapsingHeader::new("O que você falou")
        .id_salt("dev-speech")
        .show(ui, |ui| ui.label(&proposal.speech));
    ui.add_space(10.);
    if !can_insert {
        preferences::hint(ui, "O destino não está mais disponível. Use Copiar.");
    }
    let ready = !form.request.trim().is_empty();
    ui.horizontal_wrapped(|ui| {
        for (name, value, needs_target) in [
            ("Colar", Choice::Paste, true),
            ("Enviar", Choice::Send, true),
            ("Copiar", Choice::Copy, false),
        ] {
            if ui
                .add_enabled(
                    ready && (can_insert || !needs_target),
                    egui::Button::new(name),
                )
                .clicked()
            {
                choice = Some(value);
            }
        }
        if ui.button("Usar fala original").clicked() {
            form.original(proposal);
        }
        *cancel = ui.button("Descartar").clicked();
    });
    choice
}
