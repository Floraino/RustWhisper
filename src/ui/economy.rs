use anyhow::{Context, Result, ensure};

fn cents(input: &str) -> Result<u64> {
    const INVALID: &str = "Digite de US$ 0 a US$ 1.000 com até duas casas decimais.";
    let value = input.trim();
    let (whole, fraction) = value.split_once([',', '.']).unwrap_or((value, ""));
    ensure!(
        !whole.is_empty()
            && fraction.len() <= 2
            && whole
                .bytes()
                .chain(fraction.bytes())
                .all(|c| c.is_ascii_digit()),
        INVALID
    );
    let amount = format!("{whole}{fraction:0<2}")
        .parse::<u64>()
        .ok()
        .context(INVALID)?;
    ensure!(amount <= 100_000, INVALID);
    Ok(amount)
}

use super::*;
use preferences::hint;
use rustwhisper::{
    cloud::{
        Route,
        budget::{self, Summary},
    },
    memory::{self, Memory},
};

#[derive(Default)]
pub(super) struct Form {
    loaded: bool,
    updated: Option<Instant>,
    memory: Option<Memory>,
    usage: Option<Summary>,
    saved: Option<(Route, bool)>,
    route: Option<Route>,
    automatic: bool,
    declared: bool,
    limit: String,
    limit_notice: String,
    notice: String,
}

impl Form {
    fn refresh(&mut self, ui: &Ui) {
        if self
            .updated
            .is_none_or(|i| i.elapsed() >= Duration::from_secs(2))
        {
            self.updated = Some(Instant::now());
            self.memory = memory::sample();
            self.usage = budget::summary().ok();
            if !self.loaded
                && let Ok(config) = Route::configuration()
            {
                self.saved = config;
                self.route = config.map(|c| c.0);
                self.automatic = config.is_some_and(|c| c.1);
                self.loaded = true;
                if let Some(s) = self.usage {
                    self.limit = money(s.limit_cents);
                }
            }
        }
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }

    fn can_save(&self, busy: bool) -> bool {
        !busy
            || self
                .route
                .is_none_or(|r| !self.automatic && self.saved == Some((r, true)))
    }

    fn routing(&mut self, ui: &mut Ui, economic: bool, busy: bool) {
        if !self.loaded {
            ui.label("Não consegui ler a autorização da IA. Feche e reabra as configurações.");
            return;
        }
        ui.label(title("IA de texto", 15.));
        hint(
            ui,
            "As chaves ficam em Nuvem. Notas, chat e reuniões pedem confirmação a cada envio.",
        );
        ui.add_space(6.);
        let before = self.route;
        egui::ComboBox::from_id_salt("text-route")
            .width(ui.available_width())
            .truncate()
            .selected_text(self.route.map_or("Somente neste dispositivo", Route::label))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.route, None, "Somente neste dispositivo");
                for route in Route::ALL {
                    ui.selectable_value(&mut self.route, Some(route), route.label());
                }
            });
        if before != self.route {
            self.declared = false;
            self.automatic = false;
            self.notice.clear();
        }
        if let Some(r) = self.route {
            ui.add_space(4.);
            hint(ui, r.detail());
            if matches!(r, Route::GroqFree | Route::BothFree) {
                ui.checkbox(
                    &mut self.declared,
                    "Confirmo que minha chave da Groq usa o plano gratuito.",
                );
                hint(
                    ui,
                    "Se o plano mudar, a Groq poderá cobrar mesmo com o teto de texto em zero.",
                );
            }
            if !r.free() {
                hint(
                    ui,
                    "Cada envio pode gerar cobrança. O teto mensal precisa ser maior que zero.",
                );
            }
            ui.add_space(8.);
            ui.add_enabled(
                economic,
                egui::Checkbox::new(
                    &mut self.automatic,
                    "Corrigir automaticamente meus ditados na nuvem",
                ),
            );
            hint(
                ui,
                if economic {
                    "Ao ativar, cada ditado envia o texto final ao destino acima, inclusive em notas. O áudio fica aqui. Se a revisão demorar ou falhar, o ditado segue sem ela."
                } else {
                    "Ative o modo econômico para enviar somente o texto final dos ditados."
                },
            );
        }
        ui.add_space(8.);
        let allow = self.can_save(busy);
        if !allow {
            hint(
                ui,
                "Conclua ou interrompa a consulta antes de autorizar outro serviço.",
            );
        }
        ui.horizontal_wrapped(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(166., 34.), egui::Sense::hover());
            if allow && primary(ui, rect, "Salvar autorização") {
                let result = if busy && self.route.is_some() {
                    Route::disable_automatic()
                } else {
                    Route::configure(self.route, self.automatic, self.declared)
                };
                self.notice = match result {
                    Ok(()) => {
                        self.saved = self.route.map(|r| (r, self.automatic));
                        self.declared = false;
                        "Autorização salva.".into()
                    }
                    Err(e) => e.to_string(),
                };
            }
            if self.saved.is_some() && ui.button("Desativar nuvem de texto").clicked() {
                self.notice = match Route::configure(None, false, false) {
                    Ok(()) => {
                        self.saved = None;
                        self.route = None;
                        self.automatic = false;
                        self.declared = false;
                        "Nuvem de texto desativada.".into()
                    }
                    Err(e) => e.to_string(),
                };
            }
        });
        if let Some((route, automatic)) = self.saved {
            let how = if automatic {
                "correção automática ligada"
            } else {
                "confirmação por envio"
            };
            hint(ui, &format!("Em uso · {} · {how}", route.label()));
        } else {
            hint(ui, "Em uso · somente IA de texto local");
        }
        if !self.notice.is_empty() {
            ui.label(&self.notice);
        }
    }

    fn spending(&mut self, ui: &mut Ui, editable: bool) {
        ui.label(title("IA de texto neste mês · UTC", 15.));
        let Some(s) = self.usage else {
            ui.label("Consumo indisponível. Não consegui ler o controle de gastos.");
            return;
        };
        ui.add_space(5.);
        ui.horizontal_wrapped(|ui| {
            ui.label(title(format!("{} pedidos", s.requests), 16.));
            hint(
                ui,
                &format!(
                    "{} gratuitos · {} pagos",
                    s.free_requests,
                    s.requests.saturating_sub(s.free_requests)
                ),
            );
        });
        let used = s.spent_nano.saturating_add(s.reserved_nano);
        let limit = s.limit_cents as f64 * 10_000_000.;
        let pct = if limit > 0. {
            (used as f64 / limit).min(1.) as f32
        } else {
            0.
        };
        ui.add(egui::ProgressBar::new(pct).desired_height(5.).fill(BLUE));
        let dollars = |n: u64| format!("US$ {:.5}", n as f64 / 1_000_000_000.).replace('.', ",");
        hint(
            ui,
            &format!(
                "Estimado {}  ·  Reservado {}  ·  Teto US$ {}",
                dollars(s.spent_nano),
                dollars(s.reserved_nano),
                money(s.limit_cents)
            ),
        );
        if s.reserved_nano > 0 {
            hint(
                ui,
                "O valor reservado inclui pedidos em curso ou sem confirmação do custo.",
            );
        }
        ui.add_space(6.);
        ui.add_enabled_ui(editable, |ui| {
            ui.horizontal_wrapped(|ui| {
                let label = ui.label("Limite em US$");
                ui.add(
                    egui::TextEdit::singleline(&mut self.limit)
                        .desired_width(78.)
                        .char_limit(12),
                )
                .labelled_by(label.id);
                if ui.button("Salvar limite").clicked() {
                    self.limit_notice = match cents(&self.limit).and_then(budget::set_limit) {
                        Ok(()) => {
                            self.updated = None;
                            ui.ctx().request_repaint();
                            "Limite mensal atualizado.".into()
                        }
                        Err(e) => e.to_string(),
                    };
                }
            })
        });
        if !self.limit_notice.is_empty() {
            ui.label(&self.limit_notice);
        }
        hint(
            ui,
            "Zero bloqueia as rotas pagas. A estimativa cobre apenas texto neste dispositivo. Outros apps, áudio e alterações de preço podem mudar a fatura.",
        );
    }
}

fn money(cents: u64) -> String {
    format!("{},{:02}", cents / 100, cents % 100)
}

impl Panel {
    pub(super) fn economy_panel(&mut self, ui: &mut Ui) {
        let editable = self.live.meeting.can_start(self.live.stage);
        let economic = !self.live.settings.correct && self.live.settings.provider.is_none();
        self.economy.refresh(ui);
        card(ui).inner_margin(15).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(title(
                    if economic {
                        "Modo econômico ativo"
                    } else {
                        "Modo econômico desligado"
                    },
                    15.,
                ));
                if !economic
                    && ui
                        .add_enabled(editable, egui::Button::new("Ativar"))
                        .clicked()
                {
                    self.send(Action::Correction(false));
                    self.send(Action::Voice(crate::controller::Voice::Provider(None)));
                }
            });
            hint(
                ui,
                if economic {
                    "Voz local · Qwen só quando você escolher uma ação local"
                } else {
                    "Ativar desliga o envio de áudio do Whisper e o Qwen automático."
                },
            );
            ui.add_space(6.);
            if let Some(m) = self.economy.memory {
                let kind = if cfg!(windows) {
                    "RAM privada"
                } else {
                    "RAM residente"
                };
                let mib = |v: u64| v as f64 / 1_048_576.;
                ui.label(
                    title(
                        format!("{:.1} MiB · {kind}", mib(m.app + m.speech + m.text)),
                        19.,
                    )
                    .color(accent(ui)),
                );
                hint(
                    ui,
                    &format!(
                        "Aplicativo {:.1}  ·  Motor de voz {:.1}  ·  IA local {:.1} MiB",
                        mib(m.app),
                        mib(m.speech),
                        mib(m.text)
                    ),
                );
            } else {
                hint(ui, "Medição de RAM indisponível agora.");
            }
        });
        ui.add_space(10.);
        card(ui).inner_margin(15).show(ui, |ui| {
            ui.set_width(ui.available_width());
            self.economy.spending(ui, editable);
        });
        ui.add_space(10.);
        if !editable {
            ui.label("Conclua o ditado ou a reunião para alterar as opções.");
        }
        card(ui).inner_margin(15).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let busy = self.meetings.review.busy() || self.notes.processing() || self.chat.busy();
            ui.add_enabled_ui(editable, |ui| self.economy.routing(ui, economic, busy));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_panel_keeps_free_routing_and_spending_controls_in_bounds() {
        for dark in [true, false] {
            let ctx = egui::Context::default();
            fonts(&ctx);
            apply(&ctx, dark, false);
            let mut form = Form {
                loaded: true,
                route: Some(Route::BothFree),
                saved: Some((Route::BothFree, true)),
                automatic: true,
                usage: Some(Summary {
                    limit_cents: 100,
                    requests: 20,
                    free_requests: 17,
                    reserved_nano: 234_000,
                    spent_nano: 103_500,
                }),
                ..Default::default()
            };
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(340., 1600.))),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let width = ui.available_width();
                    form.spending(ui, true);
                    form.routing(ui, true, false);
                    assert!(
                        ui.min_size().x <= width + 1.,
                        "{:?} > {}",
                        ui.min_size(),
                        width
                    );
                });
            });
            assert!(form.automatic && !form.declared);
            assert_eq!(form.saved, Some((Route::BothFree, true)));
        }
    }

    #[test]
    fn an_ongoing_summary_only_allows_revoking_or_reducing_access() {
        let mut form = Form {
            route: Some(Route::BothFree),
            automatic: true,
            ..Form::default()
        };
        assert!(!form.can_save(true));
        assert!(form.can_save(false));
        form.saved = Some((Route::BothFree, true));
        form.automatic = false;
        assert!(form.can_save(true));
        form.route = Some(Route::GroqFree);
        assert!(!form.can_save(true));
        form.route = None;
        assert!(form.can_save(true));
    }

    #[test]
    fn cents_are_exact_in_both_locales_and_cannot_be_silently_rounded() {
        for (typed, expected) in [("0", 0), ("1,2", 120), ("0.03", 3), (" 1000,00 ", 100000)] {
            assert_eq!(cents(typed).unwrap(), expected);
        }
        for bad in [
            "",
            "-1",
            "1000,01",
            "0.009",
            "1,0.1",
            "1e3",
            "NaN",
            "999999999999999999999999",
        ] {
            assert!(cents(bad).is_err(), "{bad}");
        }
    }
}
