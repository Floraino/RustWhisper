use eframe::egui::{
    self, Context, FontFamily, FontId, Id, Key, RichText, TextBuffer, TextEdit, Ui,
    text::{CCursor, CCursorRange},
    vec2,
};

#[path = "editor/markdown.rs"]
mod markdown;
use markdown::{format, toggle_task};

#[cfg(test)]
#[path = "editor/tests.rs"]
mod tests;

fn body_id(id: i64) -> Id {
    Id::new(("note-body", id))
}

fn change(
    ctx: &Context,
    id: Id,
    body: &mut String,
    action: impl FnOnce(&mut String, CCursorRange) -> CCursorRange,
) {
    let mut state = TextEdit::load_state(ctx, id).unwrap_or_default();
    let end = body.chars().count();
    let selection = state
        .cursor
        .char_range()
        .filter(|r| r.primary.index <= end && r.secondary.index <= end)
        .unwrap_or_else(|| CCursorRange::one(CCursor::new(end)));

    // O egui só registra automaticamente as edições feitas pelo próprio campo.
    let mut undo = state.undoer();
    undo.add_undo(&(selection, body.clone()));
    state.set_undoer(undo);
    state.cursor.set_char_range(Some(action(body, selection)));
    state.store(ctx, id);
    ctx.request_repaint();
}

pub fn insert(ctx: &Context, id: i64, body: &mut String, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    change(ctx, body_id(id), body, |body, selection| {
        let mut cursor = selection.primary;
        let at = body.byte_index_from_char_index(cursor.index);
        let needs_space = |c: char| !c.is_whitespace() && !"([*{“".contains(c);
        let before = body[..at].ends_with(needs_space) && text.starts_with(char::is_alphanumeric);
        let after = body[at..].starts_with(char::is_alphanumeric) && text.ends_with(needs_space);
        let mut addition = String::new();
        if before {
            addition.push(' ');
        }
        addition.push_str(text);
        if after {
            addition.push(' ');
        }
        body.insert_str(at, &addition);
        cursor.index += addition.chars().count();
        CCursorRange::one(cursor)
    });
}

fn toolbar(ui: &mut Ui, id: Id, bold: &FontFamily, preview: &mut bool) -> Option<&'static str> {
    let mut command = None;
    if !*preview && ui.memory(|m| m.has_focus(id)) {
        for (key, mark) in [(Key::B, "**"), (Key::I, "*")] {
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key)) {
                command = Some(mark);
            }
        }
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 3.;
        ui.spacing_mut().button_padding = vec2(6., 4.);
        if *preview {
            ui.label(RichText::new("Prévia").color(ui.visuals().weak_text_color()));
        } else {
            for (caption, name, mark) in [
                ("H1", "Título", "# "),
                ("H2", "Subtítulo", "## "),
                ("N", "Negrito (Ctrl+B)", "**"),
                ("I", "Itálico (Ctrl+I)", "*"),
                ("Lista", "Lista com marcadores", "- "),
                ("Tarefa", "Lista de tarefas", "- [ ] "),
            ] {
                let mut label = RichText::new(caption);
                if mark == "**" {
                    label = label.font(FontId::new(15., bold.clone()));
                }
                if mark == "*" {
                    label = label.italics();
                }
                let button = egui::Button::new(label).min_size(vec2(27., 28.));
                let response = ui.add(button).on_hover_text(name);
                ui.ctx()
                    .accesskit_node_builder(response.id, |n| n.set_label(name));
                if response.clicked() {
                    command = Some(mark);
                }
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(if *preview { "Editar" } else { "Prévia" })
                .clicked()
            {
                *preview = !*preview;
                ui.data_mut(|d| d.insert_temp(id, *preview));
            }
        });
    });
    command
}

pub fn show(ui: &mut Ui, id: i64, body: &mut String) -> bool {
    let id = body_id(id);
    ui.push_id(id, |ui| show_body(ui, id, body)).inner
}

fn show_body(ui: &mut Ui, id: Id, body: &mut String) -> bool {
    let mut preview = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));
    let was_preview = preview;
    let mut bold = FontFamily::Name("Bold".into());
    if !ui.fonts(|f| f.families().contains(&bold)) {
        bold = FontFamily::Proportional;
    }
    let command = toolbar(ui, id, &bold, &mut preview);
    ui.separator();
    let height = ui.available_height();
    egui::ScrollArea::vertical()
        .id_salt((id, preview))
        .auto_shrink([false, false])
        .animated(ui.style().animation_time > 0.)
        .show(ui, |ui| {
            if preview {
                if let Some(at) = markdown::preview(ui, body, bold) {
                    change(ui.ctx(), id, body, |body, cursor| {
                        toggle_task(body, at);
                        cursor
                    });
                    return true;
                }
                return false;
            }
            let response = ui.add(
                TextEdit::multiline(body)
                    .id(id)
                    .hint_text("Escreva ou dite sua nota…")
                    .font(FontId::proportional(15.))
                    .frame(false)
                    .margin(3)
                    .desired_width(f32::INFINITY)
                    .desired_rows(1)
                    .min_size(vec2(0., height)),
            );
            ui.ctx()
                .accesskit_node_builder(id, |n| n.set_label("Corpo da nota"));
            if was_preview || command.is_some() {
                response.request_focus();
            }
            if let Some(mark) = command {
                change(ui.ctx(), id, body, |body, cursor| {
                    format(body, cursor, mark)
                });
                true
            } else {
                response.changed()
            }
        })
        .inner
}
