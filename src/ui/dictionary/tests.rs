use super::*;
#[test]
fn paste_and_enter_request_a_batch_only_once() {
    let ctx = egui::Context::default();
    fonts(&ctx);
    apply(&ctx, true, false);
    let mut d = Dictionary {
        focus: true,
        ..Default::default()
    };
    let mut commands = vec![];
    for events in [
        vec![],
        vec![egui::Event::Paste("Sol, Lua\nNévoa".into())],
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        vec![],
    ] {
        let _ = ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width(430.);
                        if let Some(edit) = d.show(ui) {
                            commands.push(edit);
                        }
                        assert!(
                            ui.min_rect().width() <= 431.,
                            "width {}",
                            ui.min_rect().width()
                        );
                    });
                });
            },
        );
    }
    assert!(matches!(&commands[..],[Edit::Words(s)] if s=="Sol, Lua\nNévoa"));
}
#[test]
fn search_includes_content_but_respects_tabs() {
    let word = Rule {
        id: 1,
        kind: Kind::Word,
        trigger: "Árvore".into(),
        value: String::new(),
    };
    let snippet = Rule {
        id: 2,
        kind: Kind::Snippet,
        trigger: "atalho".into(),
        value: "Uma\nárvore".into(),
    };
    assert!(matches(&word, false, "árvo"));
    assert!(!matches(&word, true, "árvo"));
    assert!(matches(&snippet, true, "árvo"));
    assert!(!matches(&snippet, false, ""));
}
#[test]
fn deleting_an_entry_does_not_erase_a_list_in_progress() {
    let mut d = Dictionary {
        words: "teste".into(),
        deleting: Some(1),
        ..Default::default()
    };
    d.saved();
    assert!(d.deleting.is_none());
    assert_eq!(d.words, "teste");
    d.saved();
    assert!(d.words.is_empty());
}
