use super::*;

#[derive(Default)]
pub(super) struct Chat {
    generation: i64,
    pub(super) draft: String,
    focus: bool,
}

impl Chat {
    pub(super) fn field(&self) -> i64 {
        -1 - self.generation
    }

    pub(super) fn has_focus(&self, ctx: &egui::Context) -> bool {
        ctx.memory(|m| m.has_focus(egui::Id::new(("question", self.field()))))
    }

    pub(super) fn accept_voice(&mut self, field: i64, text: &str) -> bool {
        if self.field() != field {
            return false;
        }
        if !self.draft.is_empty() && !self.draft.ends_with(char::is_whitespace) {
            self.draft.push(' ');
        }
        self.draft.push_str(text);
        self.focus = true;
        true
    }

    pub(super) fn new_chat(&mut self) {
        self.generation += 1;
        self.draft.clear();
        self.focus = true;
    }

    fn editor(&mut self, ui: &mut Ui) {
        let id = egui::Id::new(("question", self.field()));
        let response = egui::ScrollArea::vertical()
            .max_height(96.)
            .id_salt(id.with("scroll"))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.draft)
                        .id(id)
                        .hint_text("Pergunte algo…")
                        .desired_rows(1)
                        .desired_width(f32::INFINITY)
                        .frame(false),
                )
            })
            .inner;
        ui.ctx()
            .accesskit_node_builder(response.id, |n| n.set_label("Pergunta do chat"));
        if std::mem::take(&mut self.focus) {
            response.request_focus();
        }
    }
}

impl Panel {
    pub(super) fn start_question(&mut self) {
        if self.live.stage == Stage::Idle {
            self.send(Action::StartField(self.chat.field()));
        }
    }

    pub(super) fn chat_page(&mut self, ui: &mut Ui) {
        ui.add_space(12.);
        if self.live.question.is_some() {
            ui.label(title("Ditando uma pergunta neste PC", 18.));
            self.recorder(ui);
            return;
        }
        if ui.button("+ Novo chat").clicked() {
            self.chat.new_chat();
        }
        self.chat.editor(ui);
        if ui.button("Ditar pergunta").clicked() {
            self.start_question();
        }
    }
}
