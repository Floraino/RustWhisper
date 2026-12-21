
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
