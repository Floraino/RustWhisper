mod chrome;
mod dictation;
mod history;
mod preferences;

use crate::{
    controller::{Action, Controller, Live, Update},
    session::{Choice, Stage},
};
use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Frame, Layout, Margin, Rect, RichText,
    Stroke, StrokeKind, Ui, pos2, vec2,
};
use rustwhisper::history::{Entry, Totals};
use std::time::{Duration, Instant};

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

#[derive(PartialEq, Eq, Copy, Clone, Default)]
enum Page {
    #[default]
    Dictation,
    History,
    Settings,
}

pub struct Panel {
    controller: Controller,
    live: Live,
    page: Page,
    entries: Vec<Entry>,
    totals: Totals,
    failure: Option<String>,
    unsaved: Vec<String>,
    confirming: Option<i64>,
    mark: egui::TextureHandle,
    binding: bool,
    right_ctrl: bool,
    feedback: String,
    changed: Instant,
    copied: Option<(i64, Instant)>,
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Semibold".into()))
}
fn title(t: impl Into<String>, size: f32) -> RichText {
    RichText::new(t).font(bold(size))
}
fn tone(ui: &Ui, dark: [u8; 3], light: [u8; 3]) -> Color32 {
    let [r, g, b] = if ui.visuals().dark_mode { dark } else { light };
    Color32::from_rgb(r, g, b)
}
fn muted(ui: &Ui) -> Color32 {
    tone(ui, [165, 177, 189], [79, 94, 100])
}
fn accent(ui: &Ui) -> Color32 {
    tone(ui, [113, 238, 198], [0, 112, 87])
}
fn border(ui: &Ui) -> Color32 {
    tone(ui, [49, 57, 65], [214, 224, 224])
}
fn surface(ui: &Ui) -> Color32 {
    tone(ui, [32, 39, 46], [255, 255, 255])
}
fn line(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(1_f32, border(ui)),
    );
}
fn control(ui: &mut Ui, rect: Rect, id: impl std::hash::Hash, name: &str) -> egui::Response {
    let r = ui
        .interact(rect, ui.id().with(id), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, r.enabled(), name));
    if r.has_focus() {
        ui.painter().rect_stroke(
            rect,
            7.,
            Stroke::new(1.5_f32, accent(ui)),
            StrokeKind::Inside,
        );
    }
    r
}

impl Panel {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let mut fonts = egui::FontDefinitions::default();
        let mut family = fonts.families[&FontFamily::Proportional].clone();
        let base =
            std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_default()).join("Fonts");
        for (name, file) in [("Segoe", "segoeui.ttf"), ("Semibold", "seguisb.ttf")] {
            if let Ok(data) = std::fs::read(base.join(file)) {
                fonts
                    .font_data
                    .insert(name.into(), egui::FontData::from_owned(data).into());
                family.insert(0, name.into());
            }
            fonts.families.insert(
                if name == "Segoe" {
                    FontFamily::Proportional
                } else {
                    FontFamily::Name(name.into())
                },
                family.clone(),
            );
        }
        ctx.set_fonts(fonts);
        let image = egui::ColorImage::from_rgba_unmultiplied([64, 64], &icon().rgba);
        let controller = Controller::start(cc);
        let live = controller.live.lock().unwrap().clone();
        let panel = Self {
            controller,
            live,
            page: Page::Dictation,
            entries: vec![],
            totals: Totals::default(),
            failure: None,
            unsaved: vec![],
            confirming: None,
            mark: ctx.load_texture("RustWhisper", image, Default::default()),
            binding: false,
            right_ctrl: false,
            feedback: String::new(),
            changed: Instant::now(),
            copied: None,
        };
        panel.apply_theme(ctx);
        panel
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let dark = self.live.settings.dark;
        ctx.set_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        let mut v = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.panel_fill = if dark {
            Color32::from_rgb(21, 26, 32)
        } else {
            Color32::from_rgb(244, 248, 248)
        };
        v.override_text_color = Some(if dark {
            Color32::from_rgb(242, 246, 248)
        } else {
            INK
        });
        v.widgets.inactive.weak_bg_fill = if dark {
            Color32::from_rgb(45, 54, 63)
        } else {
            Color32::from_rgb(226, 235, 235)
        };
        v.widgets.hovered.weak_bg_fill = if dark {
            Color32::from_rgb(60, 74, 82)
        } else {
            Color32::from_rgb(205, 225, 222)
        };
        v.selection.bg_fill = Color32::from_rgb(29, 102, 90);
        v.widgets.inactive.corner_radius = 8.into();
        v.widgets.hovered.corner_radius = 8.into();
        v.widgets.active.corner_radius = 8.into();
        ctx.set_visuals(v);
        ctx.style_mut(|s| {
            s.animation_time = if self.controller.desktop.motion {
                0.18
            } else {
                0.
            };
            s.spacing.item_spacing = vec2(8., 5.);
            s.spacing.button_padding = vec2(14., 7.);
            s.text_styles
                .insert(egui::TextStyle::Body, FontId::proportional(16.));
            s.text_styles.insert(egui::TextStyle::Button, bold(15.));
        });
    }
    fn send(&mut self, action: Action) {
        if self.controller.actions.send(action).is_err() {
            self.failure = Some("O ditado parou. Reabra o aplicativo.".into());
        }
    }
    fn navigate(&mut self, page: Page) {
        if page != self.page {
            if self.binding {
                self.finish_binding(None);
            }
            self.page = page;
            self.confirming = None;
            self.feedback.clear();
            self.changed = Instant::now();
        }
    }
    fn registered(&self) -> bool {
        self.controller
            .hotkey
            .as_ref()
            .is_some_and(|h| h.is_registered())
    }
    fn receive(&mut self, ctx: &egui::Context) {
        let live = self.controller.live.lock().unwrap().clone();
        let theme = self.live.settings.dark != live.settings.dark;
        let stage = self.live.stage != live.stage;
        self.live = live;
        if theme {
            self.apply_theme(ctx);
        }
        if stage {
            if self.live.stage != Stage::Idle {
                self.navigate(Page::Dictation);
            }
            let label = match self.live.stage {
                Stage::Recording => "Gravando • RustWhisper",
                Stage::Review => "Revisar • RustWhisper",
                Stage::Transcribing => "Transcrevendo • RustWhisper",
                Stage::Idle => "RustWhisper",
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(label.into()));
        }
        while let Ok(event) = self.controller.updates.try_recv() {
            match event {
                Update::History(entries, totals) => {
                    self.entries = entries;
                    self.totals = totals;
                }
                Update::Unsaved(text) => self.unsaved.push(text),
                Update::Failure(msg) => self.failure = Some(msg),
            }
        }
    }
}

impl eframe::App for Panel {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.receive(ctx);
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.binding {
                self.finish_binding(None);
            }
            self.controller.desktop.close(ctx);
        }
        if self.binding {
            self.capture(ctx);
        } else if self.live.stage != Stage::Idle && ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.send(Action::Cancel);
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(ctx.style().visuals.panel_fill))
            .show(ctx, |ui| {
                self.header(ui);
                let gap =
                    ((ui.available_width() - 940.) * 0.5).max(if ui.available_width() > 600. {
                        37.
                    } else {
                        20.
                    }) as i8;
                Frame::new()
                    .inner_margin(Margin::symmetric(gap, 0))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt(self.page as u8)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let k = if self.controller.desktop.motion {
                                    (self.changed.elapsed().as_secs_f32() / 0.2).min(1.)
                                } else {
                                    1.
                                };
                                if k < 1. {
                                    ui.ctx().request_repaint();
                                    ui.set_opacity(0.5 + 0.5 * k);
                                }
                                ui.add_space(13. + (1. - k).powi(2) * 8.);
                                if let Some(err) = &self.failure {
                                    ui.colored_label(ui.visuals().error_fg_color, err);
                                }
                                if !self.controller.desktop.can_hide() {
                                    ui.label("Bandeja indisponível. Fechar encerra o aplicativo.");
                                }
                                for text in &self.unsaved {
                                    ui.label(text);
                                    if ui.button("Copiar texto não salvo").clicked() {
                                        ctx.copy_text(text.clone());
                                    }
                                }
                                match self.page {
                                    Page::Dictation => self.dictation(ui),
                                    Page::History => self.history(ui, false),
                                    Page::Settings => self.preferences(ui),
                                }
                                ui.add_space(22.);
                            });
                    });
                chrome::resize(ui);
            });
    }
}
