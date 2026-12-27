use super::*;
use rustwhisper::platform::Shortcut;

#[test]
fn searching_does_not_use_the_dictation_hotkey() {
    assert_eq!(search_key(Shortcut::default()), egui::Key::K);
    let custom = Shortcut::new(true, false, false, b'K' as u16).unwrap();
    assert_eq!(search_key(custom), egui::Key::F);
    assert_eq!(
        search_key(Shortcut::new(true, false, false, b'F' as u16).unwrap()),
        egui::Key::K
    );
}
#[test]
fn a_late_spoken_question_cannot_land_in_the_next_chat() {
    let mut chat = chat::Chat::default();
    let field = chat.field();
    assert!(chat.accept_voice(field, "Resumo?"));
    assert_eq!(chat.draft, "Resumo?");
    chat.new_chat();
    assert!(!chat.accept_voice(field, "Antes?"));
    assert_eq!(chat.draft, "");
}
#[test]
fn chat_enter_submits_and_shift_enter_keeps_editing() {
    use egui::{Event, Key, Modifiers, RawInput};
    let ctx = egui::Context::default();
    fonts(&ctx);
    apply(&ctx, true, false);
    let mut chat = chat::Chat::default();
    chat.new_chat();
    chat.draft = "Quando?".into();
    let mut press = |modifiers: Option<Modifiers>| {
        let mut input = RawInput::default();
        if let Some(m) = modifiers {
            input.modifiers = m;
            input.events.push(Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: m,
            });
        }
        let mut send = false;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                send |= chat.editor(ui);
            });
        });
        send
    };
    assert!(!press(None));
    assert!(!press(Some(Modifiers::SHIFT)));
    assert!(press(Some(Modifiers::NONE)));
    assert!(chat.draft.contains('\n'));
}

fn proposal() -> rustwhisper::dev::Proposal {
    rustwhisper::dev::Proposal {
        speech: "faz uma janelinha que abre por cima".into(),
        request: "Crie um modal.".into(),
        suggestions: vec!["Fechar com Esc".into(), "Manter o foco".into()],
        notice: "",
    }
}

#[test]
fn unchecked_suggestions_and_the_original_speech_control_the_final_text() {
    let mut form = dev::Form::default();
    form.receive(7, &proposal());
    form.picks[0].1 = false;
    let text = form.text();
    assert!(text.starts_with("Crie um modal.") && text.contains("1) Manter o foco"));
    assert!(!text.contains("Esc"));
    form.original(&proposal());
    assert_eq!(form.text(), proposal().speech);
    form.request = "  ".into();
    form.picks[0].1 = true;
    assert_eq!(form.text(), "");
}
