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
