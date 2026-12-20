use super::*;
use rustwhisper::windows::Shortcut;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F1, VK_RCONTROL};

fn candidate(key: egui::Key, m: egui::Modifiers) -> anyhow::Result<Shortcut> {
    let name = key.name();
    let vk = if let Some(n) = name
        .strip_prefix('F')
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|n| (1..=24).contains(n))
    {
        VK_F1 + n - 1
    } else if name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric() {
        u16::from(name.as_bytes()[0])
    } else {
        0
    };
    Shortcut::new(m.ctrl, m.alt, m.shift, vk)
}

impl Panel {
    pub(super) fn finish_binding(&mut self, new: Option<Shortcut>) {
        self.binding = false;
        self.right_ctrl = false;
        let Some(h) = &self.controller.hotkey else {
            return;
        };
        let change = new.map(|key| h.change(key)).transpose();
        let resumed = h.suspend(false);
        self.feedback = match change.and(resumed) {
            Err(e) => e.to_string(),
            Ok(()) => {
                if let Some(key) = new {
                    self.send(Action::Shortcut(key));
                    "Atalho atualizado.".into()
                } else {
                    String::new()
                }
            }
        };
    }

    pub(super) fn capture(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| !i.focused || i.key_pressed(egui::Key::Escape)) {
            self.finish_binding(None);
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(16));
        let old = self.controller.hotkey.as_ref().and_then(|h| h.recorded());
        let pressed = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } = e
                {
                    Some(candidate(*key, *modifiers))
                } else {
                    None
                }
            })
        });
        let right = unsafe { GetAsyncKeyState(VK_RCONTROL.into()) } < 0;
        let old = old.filter(|shortcut| shortcut.code() >> 16 != u32::from(VK_RCONTROL));
        let key = pressed.or_else(|| old.map(Ok)).or_else(|| {
            (self.right_ctrl && !right).then(|| Shortcut::new(false, false, false, VK_RCONTROL))
        });
        self.right_ctrl = right && key.is_none();
        match key {
            Some(Ok(k)) => self.finish_binding(Some(k)),
            Some(Err(e)) => self.feedback = e.to_string(),
            None => {}
        }
    }

    pub(super) fn preferences(&mut self, ui: &mut Ui) {
        let settings = self.live.settings;
        ui.add_space(8.);
        ui.label(title("Preferências", 27.));
        ui.add_space(13.);
        ui.label(title("Atalho de ditado", 18.));
        ui.horizontal_wrapped(|ui| {
            ui.label(
                title(settings.shortcut.to_string().replace('+', " + "), 17.).color(accent(ui)),
            );
            ui.add_space(8.);
            let available = self.live.stage == Stage::Idle && self.controller.hotkey.is_some();
            if ui
                .add_enabled(
                    available,
                    egui::Button::new(if self.binding {
                        "Cancelar"
                    } else {
                        "Alterar atalho"
                    }),
                )
                .clicked()
            {
                if self.binding {
                    self.finish_binding(None);
                } else if let Some(h) = &self.controller.hotkey {
                    match h.suspend(true) {
                        Ok(()) => {
                            self.binding = true;
                            self.feedback.clear();
                            ui.ctx().request_repaint();
                        }
                        Err(e) => self.feedback = e.to_string(),
                    }
                }
            }
            if !self.binding
                && settings.shortcut != Shortcut::default()
                && ui
                    .add_enabled(available, egui::Button::new("Restaurar padrão"))
                    .clicked()
            {
                self.finish_binding(Some(Shortcut::default()));
            }
        });
        let help = if self.binding {
            "Pressione o novo atalho. Esc cancela."
        } else if !self.registered() {
            "Atalho indisponível. Escolha outro ou use o microfone no painel."
        } else if settings.shortcut.code() >> 16 == u32::from(VK_RCONTROL) {
            "Ctrl direito também grava ao copiar ou colar. Prefira outra tecla se usa essas combinações."
        } else {
            "Use Ctrl direito, uma tecla de F1 a F24 ou combine Ctrl ou Alt com uma letra ou número."
        };
        ui.label(RichText::new(help).size(15.).color(muted(ui)));
        if !self.feedback.is_empty() {
            ui.label(&self.feedback);
        }
        let ready = !self.binding && self.live.stage == Stage::Idle;
        ui.add_enabled_ui(ready, |ui| {
            row(ui, "Como gravar", |ui| {
                if let Some(i) = selector(
                    ui,
                    "hold",
                    &["Alternar", "Segurar"],
                    Some(usize::from(settings.hold)),
                ) {
                    self.send(Action::Hold(i == 1));
                }
            });
            ui.label(
                RichText::new(if settings.hold {
                    "Segure para falar e solte para colar."
                } else {
                    "Pressione uma vez para falar e outra para colar."
                })
                .size(15.)
                .color(muted(ui)),
            );
        });
        row(ui, "Posição da bolinha", |ui| {
            let pos = [[0., 0.], [1., 0.], [0., 1.], [1., 1.]];
            for (i, name) in [
                "Superior esquerdo",
                "Superior direito",
                "Inferior esquerdo",
                "Inferior direito",
            ]
            .iter()
            .enumerate()
            {
                let (rect, _) = ui.allocate_exact_size(vec2(48., 36.), egui::Sense::hover());
                let r = control(ui, rect, ("corner", i), name).on_hover_text(*name);
                if r.clicked() {
                    self.send(Action::Position(pos[i]));
                }
                let active = settings.pos == pos[i];
                let color = if active || r.hovered() {
                    accent(ui)
                } else {
                    muted(ui)
                };
                ui.painter().rect_filled(
                    rect,
                    7.,
                    if active {
                        color.gamma_multiply(0.1)
                    } else {
                        surface(ui)
                    },
                );
                ui.painter()
                    .rect_stroke(rect, 7., Stroke::new(1.3_f32, color), StrokeKind::Inside);
                let c = rect.shrink(9.).lerp_inside(vec2(pos[i][0], pos[i][1]));
                ui.painter().circle_filled(c, 4.2, color);
            }
        });
        ui.label(
            RichText::new("Você também pode arrastar a bolinha pela tela.")
                .size(15.)
                .color(muted(ui)),
        );
        row(ui, "Aparência", |ui| {
            if let Some(i) = selector(
                ui,
                "dark",
                &["Claro", "Escuro"],
                Some(usize::from(settings.dark)),
            ) {
                self.send(Action::Dark(i == 1));
            }
        });
        ui.add_space(14.);
        if self.live.stage != Stage::Idle {
            ui.label("Termine o ditado para alterar o atalho e o modo de gravação.");
        }
        if self.live.notice.starts_with("Preferência") {
            ui.label(&self.live.notice);
        }
    }
}

fn row(ui: &mut Ui, name: &str, render: impl FnOnce(&mut Ui)) {
    ui.add_space(14.);
    line(ui);
    ui.add_space(13.);
    ui.horizontal_wrapped(|ui| {
        let width = (ui.available_width() - 224.).max(154.);
        ui.allocate_ui_with_layout(
            vec2(width, 38.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.set_min_width(width);
                ui.label(title(name, 18.));
            },
        );
        render(ui);
    });
}

fn selector(ui: &mut Ui, id: &str, options: &[&str], selected: Option<usize>) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(vec2(216., 38.), egui::Sense::hover());
    let mut picked = None;
    let width = rect.width() / options.len() as f32;
    ui.painter().rect_filled(rect, 9., surface(ui));
    if let Some(i) = selected {
        let t = ui.style().animation_time;
        let slide = if t > 0. {
            ui.ctx()
                .animate_value_with_time(ui.id().with(id), i as f32, t)
        } else {
            i as f32
        };
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min + vec2(width * slide, 0.), vec2(width, 38.)).shrink(3.),
            7.,
            MINT,
        );
    }
    for (i, name) in options.iter().enumerate() {
        let b = Rect::from_min_size(rect.min + vec2(width * i as f32, 0.), vec2(width, 38.));
        let r = control(ui, b, name, name);
        if r.clicked() {
            picked = Some(i);
        }
        let fg = if Some(i) == selected {
            INK
        } else if r.hovered() {
            accent(ui)
        } else {
            muted(ui)
        };
        ui.painter()
            .text(b.center(), Align2::CENTER_CENTER, *name, bold(15.), fg);
    }
    picked
}

#[test]
fn shortcut_keys_include_function_keys_and_digits_but_not_bare_letters() {
    use egui::{Key, Modifiers};
    assert_eq!(
        candidate(Key::F9, Modifiers::CTRL | Modifiers::ALT).unwrap(),
        Shortcut::default()
    );
    assert_eq!(
        candidate(Key::Num6, Modifiers::CTRL).unwrap().to_string(),
        "Ctrl+6"
    );
    assert!(candidate(Key::A, Modifiers::NONE).is_err());
    assert!(candidate(Key::F25, Modifiers::NONE).is_err());
}
