use super::*;
use markdown::task;

fn range(a: usize, b: usize) -> CCursorRange {
    CCursorRange::two(CCursor::new(a), CCursor::new(b))
}

#[test]
fn dictation_keeps_selection_text_and_does_not_mix_notes_or_undo() {
    let ctx = Context::default();
    let mut a = String::from("Ação 🚀 rápida");
    let mut b = String::from("Café.");
    let mut state = egui::text_edit::TextEditState::default();
    state.cursor.set_char_range(Some(range(4, 0)));
    state.store(&ctx, body_id(1));

    insert(&ctx, 1, &mut a, "Outra");
    insert(&ctx, 2, &mut b, "Chá.");
    assert_eq!(a, "Outra Ação 🚀 rápida");
    assert_eq!(b, "Café. Chá.");
    let state = TextEdit::load_state(&ctx, body_id(1)).unwrap();
    let range_after = state.cursor.char_range().unwrap();
    assert_eq!(range_after, range(6, 6));
    let mut undo = state.undoer();
    assert_eq!(
        undo.undo(&(range_after, a)),
        Some(&(range(4, 0), String::from("Ação 🚀 rápida")))
    );
}

#[test]
fn formatting_keeps_the_selected_accented_characters_and_toggles_bold() {
    let mut body = String::from("🥭 café, chá");
    let after = format(&mut body, range(6, 2), "**");
    assert_eq!(body, "🥭 **café**, chá");
    assert_eq!(after.slice_str(&body), "café");
    assert_eq!(after, range(8, 4));
    let after = format(&mut body, after, "**");
    assert_eq!(body, "🥭 café, chá");
    assert_eq!(after, range(6, 2));
    assert_eq!(after.slice_str(&body), "café");
    let after = format(&mut body, range(2, 2), "*");
    assert_eq!(body, "🥭 **café, chá");
    assert_eq!(after, range(3, 3));
}

#[test]
fn list_uses_whole_lines_and_skips_an_unselected_line_after_a_newline() {
    let mut body = String::from("Água\nPão\nChá");
    let selected = format(&mut body, range(2, 9), "- ");
    assert_eq!(body, "- Água\n- Pão\nChá");
    let selected = format(&mut body, selected, "- [ ] ");
    assert_eq!(body, "- [ ] Água\n- [ ] Pão\nChá");
    format(&mut body, selected, "- [ ] ");
    assert_eq!(body, "Água\nPão\nChá");
}

#[test]
fn task_changes_only_its_marker() {
    let first = "Ação 🚀\r\n- [x] Café\r\n";
    let mut body = format!("{first}- [ ] Pão\n");
    assert_eq!(task("- [ ] Pão"), Some((false, "Pão")));
    assert_eq!(task("- [X] Café"), Some((true, "Café")));
    assert_eq!(task("- [A] Café"), None);
    toggle_task(&mut body, first.len());
    assert_eq!(body, format!("{first}- [x] Pão\n"));
    toggle_task(&mut body, first.len());
    assert_eq!(body, format!("{first}- [ ] Pão\n"));
}

fn frame(
    ctx: &Context,
    body: &mut String,
    event: Option<egui::Event>,
) -> (bool, egui::accesskit::TreeUpdate) {
    let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(300., 180.));
    let input = egui::RawInput {
        screen_rect: Some(bounds),
        events: event.into_iter().collect(),
        ..Default::default()
    };
    let mut changed = false;
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                changed |= show(ui, 1, body);
                assert!(bounds.contains_rect(ui.min_rect()), "{:?}", ui.min_rect());
            });
    });
    (changed, output.platform_output.accesskit_update.unwrap())
}

#[test]
fn keyboard_formats_and_undoes_in_the_narrow_editor() {
    let ctx = Context::default();
    ctx.enable_accesskit();
    let mut body = String::from("Ação");
    frame(&ctx, &mut body, None);
    let id = body_id(1);
    ctx.memory_mut(|m| m.request_focus(id));
    let key = |key| {
        Some(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        })
    };
    frame(&ctx, &mut body, key(Key::A));
    assert!(frame(&ctx, &mut body, key(Key::B)).0);
    assert_eq!(body, "**Ação**");
    assert!(frame(&ctx, &mut body, key(Key::Z)).0);
    assert_eq!(body, "Ação");
}

#[test]
fn preview_has_a_named_clickable_task_and_marks_the_editor_dirty() {
    use egui::accesskit::{Action, ActionRequest, TreeUpdate};
    let ctx = Context::default();
    ctx.set_theme(egui::Theme::Light);
    ctx.enable_accesskit();
    let mut body = String::from("# Compras\n- [ ] **Café**\n- [x] Pão");
    let click = |tree: TreeUpdate, name: &str| {
        let (target, _) = tree
            .nodes
            .into_iter()
            .find(|(_, node)| node.label() == Some(name))
            .unwrap();
        Some(egui::Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target,
            data: None,
        }))
    };
    let (_, edit) = frame(&ctx, &mut body, None);
    let (changed, preview) = frame(&ctx, &mut body, click(edit, "Prévia"));
    assert!(!changed);
    let (changed, _) = frame(&ctx, &mut body, click(preview, "Café"));
    assert!(changed);
    assert_eq!(body, "# Compras\n- [x] **Café**\n- [x] Pão");
}

#[test]
fn multiple_lines_keep_windows_newlines_and_checked_tasks() {
    let mut body = String::from("- [x] Feita\r\nCafé");
    let end = body.chars().count();
    format(&mut body, range(0, end), "- [ ] ");
    assert_eq!(body, "- [x] Feita\r\n- [ ] Café");
    let mut body = String::from("Café\r\nChá");
    let after = format(&mut body, range(0, 9), "**");
    assert_eq!(body, "**Café**\r\n**Chá**");
    format(&mut body, after, "**");
    assert_eq!(body, "Café\r\nChá");
}
