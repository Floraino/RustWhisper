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

#[derive(Clone, Copy)]
enum Switch {
    New,
    Note(i64),
    Conversation(i64),
    Archive,
}

#[derive(Default)]
pub(super) struct Chat {
    generation: i64,
    switching: Option<Switch>,
    changed_sources: Vec<(Origin, i64)>,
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
        self.switching = None;
        self.deleting = false;
        if self.busy() {
            self.cancel();
        }
    }

    pub(super) fn ask_about(&mut self, id: i64) {
        self.switch(Switch::Note(id));
    }

    fn switch(&mut self, target: Switch) {
        if self.draft.trim().is_empty() {
            self.switch_now(target);
        } else {
            self.switching = Some(target);
        }
    }

    fn switch_now(&mut self, target: Switch) {
        self.new_chat();
        self.stale = true;
        match target {
            Switch::New | Switch::Note(_) => {
                self.archive = false;
                self.search = None;
                if let Switch::Note(id) = target {
                    self.filter.scope = Scope::Note(id);
                }
            }
            Switch::Conversation(id) => self.id = Some(id),
            Switch::Archive => {
                self.archive = !self.archive;
                self.sidebar = true;
            }
        }
    }

    pub(super) fn voice_target(&self) -> i64 {
        if self.busy()
            || self.switching.is_some()
            || self.deleting
            || self.reading.is_some()
            || self.archive && self.id.is_some()
        {
            i64::MIN
        } else {
            self.field()
        }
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
        self.sidebar = false;
        self.focus = true;
        true
    }

    pub(super) fn new_chat(&mut self) {
        self.generation += 1;
        self.draft.clear();
        self.id = None;
        self.switching = None;
        self.changed_sources.clear();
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
        if self.live.meeting.id.is_some() {
            self.notify("Encerre a reunião antes de ditar uma pergunta.");
            return;
        }
        if self.chat.voice_target() == i64::MIN {
            self.notify("Conclua a consulta ou abra um novo chat para ditar.");
            return;
        }
        if self.live.stage == Stage::Idle {
            self.chat.sidebar = false;
            self.send(Action::StartField(self.chat.field()));
        }
    }

    pub(super) fn chat_page(&mut self, ui: &mut Ui) {
        if self.live.question.is_some() {
            egui::ScrollArea::vertical().show(ui, |ui| {
                Frame::new().inner_margin(18).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(title("Ditando uma pergunta neste dispositivo", 18.));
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
        if let Some(next) = self.switching {
            let modal = egui::Modal::new("discard-question".into()).show(ui.ctx(), |ui| {
                ui.label(title("Descartar a pergunta não enviada?", 16.));
                ui.horizontal(|ui| {
                    if ui.button("Manter rascunho").clicked() {
                        self.switching = None;
                        self.sidebar = false;
                    }
                    if ui.button("Descartar e continuar").clicked() {
                        self.switch_now(next);
                    }
                });
            });
            if modal.should_close() {
                self.switching = None;
            }
            if self.stale {
                self.reload(db)?;
            }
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
                    self.switch(Switch::New);
                }
            });
            rect.min.y += 38.;
        }
        let key = ui.id().with("question-height");
        let height = ui.ctx().data(|d| d.get_temp::<f32>(key)).unwrap_or(111.);
        let mut bottom = rect;
        bottom.min.y = bottom.max.y - height;
        let mut footer = ui.new_child(egui::UiBuilder::new().max_rect(bottom));
        let mic = footer
            .add_enabled_ui(idle, |ui| self.composer(ui, db, book))
            .inner?;
        let measured = footer.min_rect().height().ceil();
        if (measured - height).abs() > 0.5 {
            ui.ctx().data_mut(|d| d.insert_temp(key, measured));
            ui.ctx().request_discard("Ajustar altura da pergunta");
        }
        let mut messages = rect.shrink2(vec2(0., 6.));
        messages.max.y = (bottom.top() - 8.).max(messages.min.y);
        let mut body = ui.new_child(egui::UiBuilder::new().max_rect(messages));
        body.set_clip_rect(messages);
        let open = self.thread(&mut body, db);
        Ok((open, mic))
    }
}
