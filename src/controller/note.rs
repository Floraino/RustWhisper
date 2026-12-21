use super::*;

pub(crate) fn note_target(external: bool, foreground: bool, focused: i64) -> Option<i64> {
    if external {
        return None;
    }
    (foreground && focused > 0).then_some(focused)
}

pub(super) fn send_note(
    updates: &Sender<Update>,
    note: Option<i64>,
    choice: Choice,
    text: &str,
) -> bool {
    if let (Some(id), Choice::Save) = (note, choice) {
        return updates.send(Update::IntoNote(id, text.to_owned())).is_ok();
    }
    false
}

#[test]
fn note_input_never_falls_through_to_a_different_target() {
    let start = Action::Key(true, None, note_target(false, true, 4));
    let next = note_target(false, true, 9);
    assert!(matches!(start, Action::Key(true, None, Some(4))));
    assert_eq!(next, Some(9));
    assert_eq!(note_target(true, true, 4), None);
    assert_eq!(note_target(false, false, 4), None);
    assert_eq!(note_target(false, true, 0), None);
    let (tx, rx) = mpsc::channel();
    assert!(!send_note(&tx, Some(8), Choice::Copy, "Teste"));
    assert!(!send_note(&tx, None, Choice::Save, "Teste"));
    assert!(rx.try_recv().is_err());
    assert!(send_note(&tx, Some(8), Choice::Save, "Um\ntexto."));
    assert!(matches!(rx.try_recv(),Ok(Update::IntoNote(8,text)) if text=="Um\ntexto."));
}
