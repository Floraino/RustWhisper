use super::*;
use rustwhisper::correction::notes as ai;
use rustwhisper::history::{
    History,
    notes::{Folder, Note, Summary},
};
use std::sync::mpsc::{self, Receiver, TryRecvError};

mod library;
mod page;
#[cfg(test)]
mod tests;
mod transfer;

pub(super) use transfer::Transfer;

pub(super) fn database() -> anyhow::Result<History> {
    History::open(&rustwhisper::engine::data_dir()?.join("history.sqlite3"))
}

#[derive(Default)]
pub(super) struct Notebook {
    pub(super) db: Option<History>,
    pub(super) folders: Vec<Folder>,
    pub(super) list: Vec<Summary>,
    current: Option<Note>,
    dirty: Option<Instant>,
    save_failed: bool,
    error: Option<&'static str>,
    filter: Option<i64>,
    pub(super) show_list: bool,
    new_folder: Option<library::FolderEdit>,
    remove: bool,
    remove_chats: bool,
    ask_chat: bool,
    meeting: bool,
    review: bool,
    tab: usize,
    focus: bool,
    job: Option<Job>,
    reveal: Option<Instant>,
}

struct Job {
    id: i64,
    output: Receiver<(String, anyhow::Result<String>)>,
}

pub(super) fn display(name: &str) -> &str {
    if name.trim().is_empty() {
        "Sem título"
    } else {
        name
    }
}

impl Notebook {
    pub(super) fn processing(&self) -> bool {
        self.job.is_some()
    }

    pub(super) fn sync_transcript(&mut self, id: i64) {
        if let Some(current) = &mut self.current
            && current.id == id
            && let Some(db) = &self.db
            && let Ok(saved) = db.note(id)
        {
            current.transcript = saved.transcript;
        }
    }

    pub(super) fn id(&self) -> Option<i64> {
        self.current.as_ref().map(|n| n.id)
    }

    pub(super) fn ready(&mut self) -> bool {
        if self.db.is_some() {
            return true;
        }
        self.db = database().ok();
        self.reload()
    }

    pub(super) fn reload(&mut self) -> bool {
        if let Some(h) = &self.db
            && let (Ok(folders), Ok(list)) = (h.folders(), h.notes(""))
        {
            self.folders = folders;
            self.list = list;
            return true;
        }
        self.error = Some("Não consegui ler as notas. Tente novamente.");
        false
    }

    fn changed(&mut self) {
        self.dirty = Some(Instant::now());
        self.save_failed = false;
        self.error = None;
    }

    pub(super) fn save(&mut self) -> bool {
        if self.dirty.is_none() {
            return true;
        }
        if let (Some(h), Some(note)) = (&self.db, &self.current)
            && h.save_note(note).is_ok()
        {
            self.dirty = None;
            if self.save_failed {
                self.error = None;
            }
            self.save_failed = false;
            self.reload();
            return true;
        }
        self.save_failed = true;
        self.error = Some(
            "A nota não foi salva. Confira o espaço em disco e o limite de 2 MB. Copie seu texto antes de sair.",
        );
        false
    }

    fn activate(&mut self, n: Note, focus: bool) {
        self.meeting = self
            .db
            .as_ref()
            .is_some_and(|db| db.is_meeting(n.id).unwrap_or(false));
        self.current = Some(n);
        self.tab = 0;
        self.focus = focus;
        self.show_list = false;
        self.remove = false;
        self.new_folder = None;
        self.error = None;
        self.reveal = Some(Instant::now());
    }

    fn select(&mut self, id: i64) {
        if !self.save() || !self.ready() {
            return;
        }
        match self.db.as_ref().unwrap().note(id) {
            Ok(note) => self.activate(note, false),
            Err(_) => self.error = Some("Não consegui abrir a nota."),
        }
    }

    fn create(&mut self, text: &str) {
        if !self.save() || !self.ready() {
            return;
        }
        match self.db.as_ref().unwrap().create_note(self.filter, text) {
            Ok(note) => {
                self.activate(note, true);
                self.reload();
            }
            Err(_) => self.error = Some("Não consegui criar a nota."),
        }
    }

    pub(super) fn insert(&mut self, ctx: &egui::Context, id: i64, text: &str) -> bool {
        if let Some(note) = self.current.as_mut().filter(|n| n.id == id) {
            editor::insert(ctx, id, &mut note.body, text);
            self.tab = 0;
            self.changed();
            return self.save();
        }
        false
    }

    fn ask(&mut self, action: ai::Action, ctx: &egui::Context) {
        if self.job.is_some() || !self.save() {
            return;
        }
        let Some(n) = &self.current else { return };
        let input = n.body.clone();
        let (tx, output) = mpsc::channel();
        self.job = Some(Job { id: n.id, output });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = ai::suggest(action, &input);
            let _ = tx.send((input, result));
            ctx.request_repaint();
        });
    }

    fn suggested(&mut self, id: i64, input: &str, text: String) -> bool {
        if let Some(n) = self
            .current
            .as_mut()
            .filter(|n| n.id == id && n.body == input)
        {
            n.suggestion = text;
            self.tab = 3;
            self.changed();
            return self.save();
        }
        false
    }

    pub(super) fn poll(&mut self, ctx: &egui::Context) {
        if let Some(t) = self.dirty
            && !self.save_failed
        {
            let wait = Duration::from_millis(800).saturating_sub(t.elapsed());
            if wait.is_zero() {
                self.save();
            } else {
                ctx.request_repaint_after(wait);
            }
        }
        if let Some(job) = &self.job {
            let id = job.id;
            let response = job.output.try_recv();
            if matches!(response, Err(TryRecvError::Empty)) {
                return;
            }
            self.job = None;
            if self.save_failed {
                return;
            }
            match response {
                Ok((source, Ok(text))) => {
                    if !self.suggested(id, &source, text) && self.dirty.is_none() {
                        self.error = Some("A nota mudou. Peça novamente para usar a versão atual.");
                    }
                }
                _ => {
                    self.error = Some(
                        "A IA local não terminou. Confira o modelo e tente com um texto menor.",
                    )
                }
            }
        }
    }
}

impl Panel {
    pub(super) fn new_note(&mut self, text: &str) {
        if self.live.stage != Stage::Idle {
            return;
        }
        self.open(Dialog::None);
        self.page = Page::Notes;
        self.notes.create(text);
    }
    pub(super) fn visit_note(&mut self, id: i64) {
        self.open(Dialog::None);
        self.page = Page::Notes;
        self.notes.filter = None;
        self.notes.select(id);
    }
}
