use super::*;

struct Screen {
    ctx: egui::Context,
    overlay: Overlay,
    form: dev::Form,
    proposal: Proposal,
    size: egui::Vec2,
}

impl Screen {
    fn new(dark: bool, size: egui::Vec2) -> Self {
        let ctx = egui::Context::default();
        fonts(&ctx);
        apply(&ctx, dark, false);
        let proposal = Proposal {
            speech: "faz uma janelinha por cima".into(),
            request: "Crie um modal.".into(),
            suggestions: vec!["Fechar com Esc".into(), "Manter o foco".into()],
            notice: "",
        };
        let mut form = dev::Form::default();
        form.receive(1, &proposal);
        Self {
            overlay: Overlay {
                #[cfg(windows)]
                area: None,
                texture: None,
                size,
                focused: Instant::now().checked_sub(Duration::from_secs(5)),
                #[cfg(windows)]
                raises: 0,
            },
            ctx,
            form,
            proposal,
            size,
        }
    }

    fn frame(&mut self, events: Vec<egui::Event>, can_insert: bool) -> Option<Reply> {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), self.size)),
            events,
            ..Default::default()
        };
        let mut reply = None;
        let _ = self.ctx.clone().run(input, |ctx| {
            reply = self
                .overlay
                .contents(ctx, &mut self.form, &self.proposal, can_insert);
        });
        reply
    }

    fn key(&mut self, key: egui::Key) -> Option<Reply> {
        self.press(key, egui::Modifiers::NONE, true)
    }

    fn press(
        &mut self,
        key: egui::Key,
        modifiers: egui::Modifiers,
        can_insert: bool,
    ) -> Option<Reply> {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let reply = self.frame(vec![event(true)], can_insert);
        reply.or(self.frame(vec![event(false)], can_insert))
    }
}

const SEND: Option<Reply> = Some(Reply::Send);

fn ready() -> Screen {
    let mut s = Screen::new(true, vec2(1280., 720.));
    for _ in 0..3 {
        assert_eq!(s.frame(vec![], true), None);
    }
    s.ctx
        .memory_mut(|m| m.request_focus(egui::Id::new("dev-message")));
    s.frame(vec![], true);
    s
}

#[test]
fn enter_sends_once_and_only_when_it_was_meant() {
    use egui::{Key::Enter, Modifiers};
    assert_eq!(ready().key(Enter), SEND);
    // Tecla segurada desde outra janela: continua presa depois da espera inicial.
    let mut s = ready();
    let held = || {
        vec![egui::Event::Key {
            key: Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]
    };
    let settled = s.overlay.focused.replace(Instant::now());
    assert_eq!(s.frame(held(), true), None);
    s.overlay.focused = settled;
    assert_eq!(s.frame(held(), true), None);
    // Com Shift, ou sem destino.
    assert_eq!(ready().press(Enter, Modifiers::SHIFT, true), None);
    assert_eq!(ready().press(Enter, Modifiers::NONE, false), None);
    let mut s = ready();
    s.overlay.focused = Some(Instant::now());
    assert_eq!(s.key(Enter), None);
    s.overlay.focused = None;
    assert_eq!(s.key(Enter), None);
    let mut s = ready();
    s.form.request = "  ".into();
    assert_eq!(s.key(Enter), None);
    // O Enter não deixa quebra no texto.
    let mut s = ready();
    s.press(Enter, Modifiers::SHIFT, true);
    assert_eq!(s.form.request, "Crie um modal.");
}

#[test]
fn escape_hides_without_touching_the_message() {
    let mut s = ready();
    let before = s.form.text();
    assert_eq!(s.key(egui::Key::Escape), Some(Reply::Hide));
    assert_eq!(s.form.text(), before);
}

#[test]
fn tab_reaches_every_control_and_enter_respects_the_focused_one() {
    let mut s = ready();
    // Mensagem, duas sugestões, fala, e então Enviar.
    s.key(egui::Key::Tab);
    assert_eq!(s.key(egui::Key::Enter), None);
    assert!(!s.form.picks[0].1, "o Enter devia alternar a sugestão");
    for _ in 0..3 {
        s.key(egui::Key::Tab);
    }
    assert_eq!(s.key(egui::Key::Enter), SEND);
    // Depois do Enviar o foco volta para a mensagem: não há outro botão.
    let mut s = ready();
    for _ in 0..5 {
        s.key(egui::Key::Tab);
    }
    let field = egui::Id::new("dev-message");
    assert!(s.ctx.memory(|m| m.has_focus(field)));
}

#[test]
fn typing_in_the_box_changes_what_is_sent() {
    let mut s = ready();
    s.press(egui::Key::End, egui::Modifiers::CTRL, true);
    s.frame(vec![egui::Event::Text(" Com sombra.".into())], true);
    assert_eq!(s.key(egui::Key::Enter), SEND);
    assert_eq!(s.form.request, "Crie um modal. Com sombra.");
    assert!(s.form.text().starts_with("Crie um modal. Com sombra."));
}

#[test]
fn the_card_fits_common_monitors_and_scales() {
    for (w, h, scale) in [
        (1024., 600., 1.),
        (1366., 768., 1.),
        (1920., 1080., 1.),
        (1920., 1080., 1.5),
        (2560., 1440., 1.25),
        (3440., 1440., 1.),
        (3840., 2160., 2.),
        (1080., 1920., 1.),
        (1080., 1920., 2.),
    ] {
        let screen = vec2(w, h) / scale;
        let limit = card_size(screen);
        assert!(limit.x <= screen.x - 32. && limit.y <= screen.y - 32.);
        let mut s = Screen::new(false, screen);
        s.form.request = "Mensagem longa. ".repeat(200);
        for _ in 0..3 {
            s.frame(vec![], true);
        }
        let area = s
            .ctx
            .memory(|m| m.area_rect(egui::Id::new("dev-card")))
            .unwrap();
        let inside = Rect::from_min_size(pos2(0., 0.), screen);
        assert!(inside.contains_rect(area), "{w}x{h} em {scale}: {area:?}");
        let off = area.center() - inside.center();
        assert!(off.length() < 2., "{w}x{h} em {scale}: {off:?} {area:?}");
    }
}

#[test]
fn text_keeps_enough_contrast_in_both_themes() {
    let light = |c: Color32| {
        let f = |v: u8| {
            let v = f32::from(v) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let ratio = |a, b| {
        let (a, b): (f32, f32) = (light(a), light(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    for dark in [true, false] {
        let ctx = egui::Context::default();
        fonts(&ctx);
        apply(&ctx, dark, false);
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let back = surface(ui);
                // O cartão é opaco: o fundo desfocado nunca fica atrás do texto.
                assert!(back.is_opaque());
                for text in [ui.visuals().text_color(), muted(ui), accent(ui)] {
                    assert!(ratio(text, back) >= 4.5, "{text:?} em {back:?}");
                }
                assert!(ratio(ui.visuals().text_color(), ui.visuals().extreme_bg_color) >= 4.5);
                assert!(ratio(Color32::WHITE, Color32::from_rgb(61, 111, 224)) >= 4.5);
            });
        });
    }
}

/// Abre a janela por instantes em cada monitor deste computador. Nada é enviado nem gravado.
#[cfg(windows)]
#[test]
#[ignore = "abre uma janela na tela"]
fn covers_each_real_monitor() {
    use winit::platform::windows::EventLoopBuilderExtWindows;
    struct App {
        areas: Vec<backdrop::Area>,
        screen: Screen,
        started: Instant,
        escaped: bool,
        done: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    }
    impl eframe::App for App {
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            let Some(&area) = self.areas.first() else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            };
            if self.screen.overlay.area != Some(area) {
                self.screen.overlay = Overlay::on(ctx, Some(area));
                self.started = Instant::now();
                self.escaped = false;
            }
            let s = &mut self.screen;
            let reply = s.overlay.show(ctx, &mut s.form, &s.proposal, false);
            self.escaped |= reply == Some(Reply::Hide);
            if self.started.elapsed() > Duration::from_millis(1500) {
                let window = backdrop::own_window(TITLE).and_then(backdrop::window_area);
                self.done.lock().unwrap().push(format!(
                    "{area:?} coberto={} foco={} fundo={} teclado={}",
                    window == Some(area),
                    s.overlay.focused.is_some(),
                    s.overlay.texture.is_some(),
                    self.escaped
                ));
                self.areas.remove(0);
            }
        }
    }
    let areas = backdrop::monitors();
    let count = areas.len();
    let done = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let result = done.clone();
    // Como no aplicativo na bandeja: a janela principal fica oculta.
    let post = |title: &str, message, key| {
        if let Some(window) = backdrop::own_window(title) {
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                    window as _,
                    message,
                    key,
                    0,
                )
            };
        }
    };
    let _drawing = keep_drawing(move || post("ensaio-conferencia", 15, 0));
    // Esc na própria janela de teste, depois que ela já está na tela.
    std::thread::spawn(move || {
        for _ in 0..40 {
            std::thread::sleep(Duration::from_millis(500));
            post(TITLE, 0x100, 0x1B);
            post(TITLE, 0x101, 0x1B);
        }
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_visible(false),
        event_loop_builder: Some(Box::new(|b| {
            b.with_any_thread(true);
        })),
        ..Default::default()
    };
    eframe::run_native(
        "ensaio-conferencia",
        options,
        Box::new(move |cc| {
            fonts(&cc.egui_ctx);
            apply(&cc.egui_ctx, true, false);
            Ok(Box::new(App {
                areas,
                screen: Screen::new(true, vec2(1280., 720.)),
                started: Instant::now(),
                escaped: false,
                done: result,
            }))
        }),
    )
    .unwrap();
    let done = done.lock().unwrap();
    println!("{done:#?}");
    assert_eq!(done.len(), count);
    assert!(done.iter().all(|d| !d.contains("false")), "{done:#?}");
}
