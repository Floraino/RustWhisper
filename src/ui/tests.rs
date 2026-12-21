use super::*;
use rustwhisper::windows::Shortcut;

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
