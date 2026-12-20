use crate::controller::{Action, Controller, Update};
use crate::session::Stage;
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Ui, pos2, vec2,
};
use rustwhisper::history::{Entry, Totals};

const MINT: Color32 = Color32::from_rgb(113, 238, 198);
const INK: Color32 = Color32::from_rgb(17, 31, 35);
const PEACH: Color32 = Color32::from_rgb(255, 154, 128);

pub fn icon() -> egui::IconData {
    let mut rgba = Vec::new();
    for y in 0..64_i32 {
        for x in 0..64_i32 {
            let inside =
                ((x - 32).abs() - 20).max(0).pow(2) + ((y - 32).abs() - 20).max(0).pow(2) < 144;
            let bar = [8, 16, 22, 13, 6]
                .iter()
                .enumerate()
                .any(|(i, &h)| (x - 12 - i as i32 * 10).abs() < 3 && (y - 32).abs() < h);
            let pixel = if bar {
                INK
            } else if inside {
                MINT
            } else {
                Color32::TRANSPARENT
            };
            rgba.extend_from_slice(&pixel.to_array());
        }
    }
    egui::IconData {
        rgba,
        width: 64,
        height: 64,
    }
}

pub struct Panel {
    controller: Controller,
    stage: Stage,
    entries: Vec<Entry>,
    totals: Totals,
    level: f32,
    seconds: u64,
    notice: String,
    failure: Option<String>,
    unsaved: Vec<String>,
    confirming: Option<i64>,
    mark: egui::TextureHandle,
}

impl Panel {
    pub fn new(ctx: &egui::Context) -> Self {
        if let Ok(font) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("Segoe".into(), egui::FontData::from_owned(font).into());
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "Segoe".into());
            ctx.set_fonts(fonts);
        }
        ctx.style_mut(|s| {
            s.spacing.button_padding = vec2(11.0, 6.0);
            s.spacing.item_spacing = vec2(9.0, 6.0);
            s.text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(16.));
            s.text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(15.));
        });
        let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], &icon().rgba);
        Self {
            controller: Controller::start(ctx.clone()),
            stage: Stage::Idle,
            entries: vec![],
            totals: Totals::default(),
            level: 0.,
            seconds: 0,
            notice: String::new(),
            failure: None,
            unsaved: Vec::new(),
            confirming: None,
            mark: ctx.load_texture("Marca", image, Default::default()),
        }
    }

    fn send(&mut self, action: Action) {
        if self.controller.actions.send(action).is_err() {
            self.failure = Some("O ditado parou. Feche e abra o aplicativo.".into());
        }
    }

    fn receive(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.controller.updates.try_recv() {
            match event {
                Update::State(stage, message) => {
                    self.stage = stage;
                    self.seconds = 0;
                    self.level = 0.;
                    self.notice = message;
                    let title = match stage {
                        Stage::Idle => "RustWhisper",
                        Stage::Recording => "Gravando • RustWhisper",
                        Stage::Transcribing => "Transcrevendo • RustWhisper",
                    };
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.into()));
                }
                Update::Meter(level, seconds) => {
                    self.level = level;
                    self.seconds = seconds;
                }
                Update::History(entries, totals) => {
                    self.entries = entries;
                    self.totals = totals;
                }
                Update::Unsaved(text) => self.unsaved.push(text),
                Update::Notice(text) => self.notice = text,
                Update::Failure(message) => self.failure = Some(message),
            }
        }
    }

    fn recorder(&mut self, ui: &mut Ui) {
        let recording = self.stage == Stage::Recording;
        let busy = self.stage == Stage::Transcribing;
        let accent = if recording { PEACH } else { MINT };
        Frame::new()
            .fill(INK)
            .inner_margin(Margin::symmetric(23, 20))
            .corner_radius(16)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let heading = match self.stage {
                        Stage::Idle => "Pronto para ditar".to_owned(),
                        Stage::Recording => format!(
                            "Gravando  {:02}:{:02}",
                            self.seconds / 60,
                            self.seconds % 60
                        ),
                        Stage::Transcribing => "Transcrevendo…".to_owned(),
                    };
                    ui.label(RichText::new(heading).size(24.).color(Color32::WHITE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("PT-BR   /   Local").size(14.).color(MINT));
                    });
                });
                let (rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 70.), egui::Sense::hover());
                let phase = if recording {
                    ui.input(|i| i.time as f32) * 5.
                } else {
                    0.
                };
                let count = (rect.width() / 5.) as u32;
                for i in 0..count {
                    let t = i as f32 / count as f32;
                    let x = rect.left() + t * rect.width() + 2.;
                    let y = rect.center().y;
                    let rhythm =
                        (t * 49. + phase).sin() * (t * 17. - phase).cos() * (t * 307.).sin();
                    let amp = if recording {
                        26. * self.level.sqrt()
                    } else {
                        17.
                    };
                    let h = 1. + (3.0 + amp * rhythm.abs()) * (std::f32::consts::PI * t).sin();
                    ui.painter().line_segment(
                        [pos2(x, y - h), pos2(x, y + h)],
                        Stroke::new(2.5_f32, accent.gamma_multiply(0.55 + 0.45 * rhythm.abs())),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    let label = if recording {
                        "Parar e transcrever"
                    } else if busy {
                        "Aguarde…"
                    } else {
                        "Iniciar ditado"
                    };
                    let button =
                        egui::Button::new(RichText::new(label).color(INK).size(16.).strong())
                            .fill(accent)
                            .corner_radius(9)
                            .min_size(vec2(150., 41.));
                    if ui
                        .add_enabled(!busy && self.failure.is_none(), button)
                        .clicked()
                    {
                        self.send(Action::Toggle(None));
                    }
                    if recording {
                        if ui.button("Cancelar").clicked() {
                            self.send(Action::Cancel);
                        }
                    } else if busy {
                        ui.add(egui::Spinner::new().color(MINT));
                    } else if self.controller.hotkey.is_some() {
                        ui.add_space(4.);
                        ui.label(
                            RichText::new("Ctrl + Alt + F9")
                                .monospace()
                                .size(14.)
                                .color(Color32::WHITE),
                        );
                    }
                });
            });
        ui.add_space(5.);
        let hint = if let Some(message) = &self.failure {
            message
        } else if recording {
            "Até 10 minutos. Pressione Esc nesta janela para cancelar."
        } else if busy {
            "O áudio está sendo processado neste computador."
        } else if !self.notice.is_empty() {
            &self.notice
        } else if self.controller.hotkey.is_none() {
            "Atalho indisponível. Inicie o ditado pelo botão e copie o resultado."
        } else {
            "No aplicativo em que quer escrever, use o atalho para começar e repita para parar."
        };
        ui.label(
            RichText::new(hint)
                .size(15.)
                .color(ui.visuals().strong_text_color()),
        );
    }

    fn history(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ditados recentes").strong().size(19.));
            if self.entries.len() == 50 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("Últimos 50").size(14.));
                });
            }
        });
        ui.add_space(4.);
        for text in &self.unsaved {
            ui.label(text);
            if ui.button("Copiar texto não salvo").clicked() {
                ui.ctx().copy_text(text.clone());
            }
        }
        if self.entries.is_empty() {
            ui.separator();
            ui.add_space(12.);
            ui.label("Seu primeiro ditado aparecerá aqui.");
            return;
        }
        let mut remove = None;
        for entry in &self.entries {
            ui.push_id(entry.id, |ui| {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&entry.stamp).size(14.));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.confirming == Some(entry.id) {
                            if ui.button("Cancelar").clicked() {
                                self.confirming = None;
                            }
                            if ui
                                .add_enabled(
                                    self.stage == Stage::Idle,
                                    egui::Button::new("Confirmar exclusão"),
                                )
                                .clicked()
                            {
                                remove = Some(entry.id);
                            }
                        } else {
                            if ui
                                .add_enabled(
                                    self.stage == Stage::Idle,
                                    egui::Button::new("Excluir"),
                                )
                                .clicked()
                            {
                                self.confirming = Some(entry.id);
                            }
                            if ui.button("Copiar").clicked() {
                                ui.ctx().copy_text(entry.text.clone());
                                self.notice = "Texto copiado.".into();
                            }
                        }
                    });
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(&entry.text).color(ui.visuals().strong_text_color()),
                    )
                    .wrap()
                    .selectable(true),
                );
                ui.add_space(9.);
            });
        }
        if let Some(id) = remove {
            self.send(Action::Delete(id));
            self.confirming = None;
        }
    }
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.receive(ctx);
        if self.stage == Stage::Recording && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.send(Action::Cancel);
        }
        let dark = ctx.style().visuals.dark_mode;
        let bg = if dark {
            Color32::from_rgb(20, 24, 28)
        } else {
            Color32::from_rgb(246, 248, 247)
        };
        let frame = Frame::new()
            .fill(bg)
            .inner_margin(Margin::symmetric(26, 19))
            .corner_radius(CornerRadius::ZERO);
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Image::new(&self.mark).fit_to_exact_size(vec2(30., 30.)));
                ui.label(RichText::new("RustWhisper").size(21.).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(if dark { "Tema claro" } else { "Tema escuro" })
                        .clicked()
                    {
                        ctx.set_theme(if dark {
                            egui::Theme::Light
                        } else {
                            egui::Theme::Dark
                        });
                    }
                });
            });
            ui.add_space(13.);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.recorder(ui);
                    ui.add_space(15.);
                    let seconds = self.totals.duration_ms / 1000;
                    let stats = [
                        (self.totals.words.to_string(), "Palavras ditadas"),
                        (self.totals.dictations.to_string(), "Ditados"),
                        (
                            format!("{}m {:02}s", seconds / 60, seconds % 60),
                            "Tempo de fala",
                        ),
                    ];
                    ui.columns(3, |cols| {
                        for (col, (value, title)) in cols.iter_mut().zip(stats) {
                            col.label(RichText::new(value).size(26.).strong());
                            col.label(RichText::new(title).size(14.));
                        }
                    });
                    ui.add_space(21.);
                    self.history(ui);
                });
        });
    }
}
