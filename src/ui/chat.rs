use super::*;
use rustwhisper::{
    chat::{Filter, Origin, Period, Preview, Scope, Source},
    cloud::Provider,
    history::{
        History,
        chats::{Conversation, Turn},
    },
};
mod composer;
mod content;
mod library;
mod work;

#[derive(Default)]
pub(super) struct Chat {
    generation: i64,
    pub(super) draft: String,
    focus: bool,
    pub(super) stale: bool,
    id: Option<i64>,
    list: Vec<Conversation>,
    turns: Vec<Turn>,
    archive: bool,
    has_archived: bool,
    search: Option<String>,
    sidebar: bool,
    deleting: bool,
    filter: Filter,
    service: Option<Provider>,
    preview: Option<Preview>,
    job: Option<work::Job>,
    problem: Option<String>,
    reading: Option<(String, String)>,
    reveal: Option<Instant>,
}

impl Chat {
    pub(super) fn leave(&mut self) {
        self.stale = true;
        self.reading = None;
        self.deleting = false;
        if self.busy() {
            self.cancel();
        }
    }

    pub(super) fn ask_about(&mut self, id: i64) {
        self.new_chat();
        self.filter.scope = Scope::Note(id);
        self.archive = false;
        self.search = None;
        self.stale = true;
    }

    pub(super) fn field(&self) -> i64 {
        -1 - self.generation
    }

    pub(super) fn has_focus(&self, ctx: &egui::Context) -> bool {
        ctx.memory(|m| m.has_focus(egui::Id::new(("question", self.field()))))
    }

    pub(super) fn accept_voice(&mut self, field: i64, text: &str) -> bool {
        if self.field() != field || self.busy() {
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
        self.id = None;
        self.turns.clear();
        self.reading = None;
        self.filter = Filter::default();
        self.service = None;
        self.deleting = false;
        self.problem = None;
        self.sidebar = false;
        self.focus = true;
    }

    pub(super) fn editor(&mut self, ui: &mut Ui) -> bool {
        let send = self.has_focus(ui.ctx())
            && ui.input_mut(|i| {
                i.modifiers.is_none() && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
            });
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
        send
    }
}

impl Panel {
    pub(super) fn start_question(&mut self) {
        if self.chat.busy() || (self.chat.archive && self.chat.id.is_some()) {
            self.notify("Conclua a consulta ou abra um novo chat para ditar.");
            return;
        }
        if self.live.stage == Stage::Idle {
            self.send(Action::StartField(self.chat.field()));
        }
    }

    pub(super) fn chat_page(&mut self, ui: &mut Ui) {
        if self.live.question.is_some() {
            egui::ScrollArea::vertical().show(ui, |ui| {
                Frame::new().inner_margin(18).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(title("Ditando uma pergunta neste PC", 18.));
                    self.recorder(ui);
                });
            });
            return;
        }
        if !self.notes.ready() {
            ui.label("Não consegui abrir o histórico.");
            return;
        }
        if self.chat.job.is_some()
            && let Some(db) = &mut self.notes.db
            && self.chat.poll(db, ui.ctx()).is_err()
        {
            self.chat.problem =
                Some("Não consegui salvar a resposta. Confira as fontes e tente de novo.".into());
            self.chat.stale = true;
        }
        let (open, mic) = match self
            .chat
            .page(ui, &self.notes, self.live.stage == Stage::Idle)
        {
            Ok(actions) => actions,
            Err(_) => {
                self.notify("Não consegui consultar ou alterar a conversa.");
                self.chat.stale = true;
                return;
            }
        };
        if let Some(id) = open {
            self.visit_note(id);
        }
        if mic {
            self.start_question();
        }
    }
}

impl Chat {
    fn page(
        &mut self,
        ui: &mut Ui,
        book: &notes::Notebook,
        idle: bool,
    ) -> anyhow::Result<(Option<i64>, bool)> {
        let db = book.db.as_ref().unwrap();
        if self.stale {
            self.reload(db)?;
        }
        let mut rect = ui.available_rect_before_wrap();
        let compact = rect.width() < 750.;
        if !compact || self.sidebar {
            let mut side = rect;
            if !compact {
                side.set_width(224.);
            }
            ui.painter()
                .vline(side.right(), side.y_range(), Stroke::new(1_f32, border(ui)));
            let mut nav = ui.new_child(egui::UiBuilder::new().max_rect(side.shrink(10.)));
            nav.set_clip_rect(side);
            nav.add_enabled_ui(!self.busy() && idle, |ui| -> anyhow::Result<()> {
                if compact && ui.button("Voltar ao chat").clicked() {
                    self.sidebar = false;
                }
                self.library(ui, db)
            })
            .inner?;
            if compact {
                return Ok((None, false));
            }
            rect.min.x = side.right() + 1.;
        }
        rect = rect.shrink2(vec2(16., 4.));
        if rect.width() > 672. {
            rect = Rect::from_center_size(rect.center(), vec2(672., rect.height()));
        }
        if compact && !self.busy() {
            let mut header = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            header.horizontal(|ui| {
                if ui.button("Conversas").clicked() {
                    self.sidebar = true;
                }
                if ui.button("+ Novo chat").clicked() {
                    self.new_chat();
                    self.archive = false;
                }
            });
            rect.min.y += 38.;
        }
        let mut column = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::bottom_up(Align::Min)),
        );
        let mic = column
            .allocate_ui_with_layout(vec2(rect.width(), 0.), Layout::top_down(Align::Min), |ui| {
                ui.add_enabled_ui(idle, |ui| self.composer(ui, db, book))
                    .inner
            })
            .inner?;
        let messages = column.available_rect_before_wrap().shrink2(vec2(0., 6.));
        let mut body = ui.new_child(egui::UiBuilder::new().max_rect(messages));
        body.set_clip_rect(messages);
        let open = self.thread(&mut body, db);
        Ok((open, mic))
    }
}
