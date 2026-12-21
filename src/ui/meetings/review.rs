use super::*;
use crate::controller::Cancel;
use anyhow::{Context, Result, ensure};
use preview::Pending;
use rustwhisper::{
    cloud::{Route, chat::complete},
    correction::{meeting_chat, minutes},
    history::{
        History,
        insights::{Record, Reply},
    },
};

mod preview;
mod speech;
mod summary;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(in crate::ui) struct Review {
    panel: crate::desktop::PanelWindow,
    record: Option<Record>,
    tab: usize,
    templates: Vec<(String, String)>,
    template: String,
    editing: Option<(String, String)>,
    confirm: bool,
    existing_template: bool,
    removing_template: bool,
    question: String,
    answers: Vec<Reply>,
    clear: bool,
    original: bool,
    page: usize,
    target: Option<usize>,
    scroll: bool,
    rename: Option<(usize, String)>,
    job: Option<Job>,
    preview: Option<Pending>,
}

struct Job {
    id: i64,
    state: &'static str,
    cancel: Option<Cancel>,
    result: mpsc::Receiver<(String, String, Result<Output>)>,
}
enum Output {
    Summary(String, String),
    Question(String, meeting_chat::Answer),
}

impl Review {
    pub(super) fn active(&self) -> bool {
        self.record.is_some()
    }
    pub(in crate::ui) fn busy(&self) -> bool {
        self.job.is_some()
    }
    pub(in crate::ui) fn question_focused(&self, ctx: &egui::Context) -> bool {
        self.record.as_ref().is_some_and(|r| {
            ctx.memory(|m| m.has_focus(egui::Id::new(("meeting-question", r.note.id))))
        })
    }
    fn take_local_job(&mut self) -> Option<Job> {
        // A nota pode ser apagada após sair. Soltar Cancel impede o envio das próximas partes.
        self.job.take().filter(|job| job.cancel.is_none())
    }
    pub(super) fn leave(&mut self) {
        if self.active() {
            *self = Self {
                job: self.take_local_job(),
                ..Default::default()
            };
        }
    }

    pub(super) fn open(&mut self, db: &History, id: i64) -> Result<()> {
        let record = db.insight(id)?;
        let templates = db.templates()?;
        let answers = db.questions(id)?;
        let template = if minutes::TEMPLATES.contains(&record.template.as_str())
            || templates.iter().any(|(name, _)| name == &record.template)
        {
            record.template.clone()
        } else {
            "Geral".into()
        };
        *self = Self {
            record: Some(record),
            template,
            templates,
            answers,
            job: self.take_local_job(),
            ..Default::default()
        };
        Ok(())
    }

    fn jump(&mut self, index: usize) {
        self.tab = 1;
        self.target = Some(index);
        self.page = index / speech::PAGE;
        self.scroll = true;
        self.original = true;
        self.rename = None;
    }

    fn launch(&mut self, ctx: &egui::Context, question: bool, cloud: Option<Pending>) {
        let Some(record) = &self.record else { return };
        if self.busy() || self.preview.is_some() {
            return;
        }
        let (send, result) = mpsc::channel();
        let cancel = Cancel::default();
        let flag = cancel.0.clone();
        self.job = Some(Job {
            id: record.note.id,
            cancel: cloud.is_some().then_some(cancel),
            state: if question {
                "Conferindo as falas…"
            } else {
                "Escrevendo o resumo…"
            },
            result,
        });
        let ctx = ctx.clone();
        let panel = self.panel;
        let query = self.question.trim().to_owned();
        let notes = record.note.body.clone();
        let transcript = record.transcript();
        let summary = record.summary.clone();
        let template = self.template.clone();
        let instructions = self
            .templates
            .iter()
            .find(|(name, _)| *name == template)
            .map(|t| t.1.clone())
            .unwrap_or_default();
        std::thread::spawn(move || {
            let reply = if let Some(pending) = cloud {
                pending.send(query, template, &flag)
            } else if question {
                meeting_chat::ask(&query, &transcript, &notes, &summary)
                    .map(|a| Output::Question(query, a))
            } else {
                minutes::generate(&notes, &transcript, &template, &instructions)
                    .map(|s| Output::Summary(template, s))
            };
            let _ = send.send((notes, transcript, reply));
            panel.wake(&ctx);
        });
    }
}

#[test]
fn a_source_opens_the_original_page_even_for_a_long_meeting() {
    let mut view = Review::default();
    view.jump(302);
    assert!(view.original && view.scroll && view.tab == 1);
    assert_eq!(view.target, Some(302));
    assert_eq!(view.page, 302 / speech::PAGE);
}

impl Review {
    pub(super) fn poll(&mut self, db: &History) -> Result<Option<&'static str>> {
        let Some(job) = &self.job else {
            return Ok(None);
        };
        let id = job.id;
        let finished = job.result.try_recv();
        if matches!(finished, Err(mpsc::TryRecvError::Empty)) {
            return Ok(None);
        }
        self.job = None;
        let (notes, transcript, reply) = finished?;
        let current = self.record.as_mut().filter(|r| r.note.id == id);
        let rec = db
            .insight(id)
            .map_err(|_| anyhow::anyhow!("Não consegui reabrir a reunião. Nada foi gravado."))?;
        ensure!(
            notes == rec.note.body && transcript == rec.transcript(),
            "As falas ou as anotações mudaram. Peça novamente para usar o texto atual."
        );
        let message = match reply? {
            Output::Summary(template, text) => {
                db.save_minutes(id, &template, &text)?;
                "Resumo salvo na reunião."
            }
            Output::Question(query, answer) => {
                db.answer(id, &query, &answer.text, &answer.sources)?;
                if current.is_some() && self.question.trim() == query {
                    self.question.clear();
                }
                "Resposta salva na reunião."
            }
        };
        if let Some(r) = current {
            *r = db.insight(id)?;
            self.answers = db.questions(id)?;
        }
        Ok(Some(message))
    }

    pub(super) fn refresh_names(&mut self, db: &History, prev: &Live, next: &Live) {
        if let Some(r) = &mut self.record
            && prev.analyzing.contains(&r.note.id)
            && !next.analyzing.contains(&r.note.id)
        {
            self.record = db.insight(r.note.id).ok();
        }
    }
}

impl Panel {
    pub(in crate::ui) fn view_summary(&mut self, id: i64) {
        if !self.notes.save() || !self.notes.ready() {
            return;
        }
        self.meetings.leave();
        if self
            .meetings
            .review
            .open(self.notes.db.as_ref().unwrap(), id)
            .is_err()
        {
            self.notify("Não consegui abrir a reunião. Confira se ela já terminou.");
            return;
        }
        self.page = Page::Meetings;
        self.meetings.tab = 1;
        self.meetings.reveal = Some(Instant::now());
    }

    pub(super) fn review_page(&mut self, ui: &mut Ui) {
        let review = &mut self.meetings.review;
        review.panel = self.controller.desktop.panel;
        let r = review.record.as_ref().unwrap();
        let id = r.note.id;
        let mut back = false;
        let mut edit = false;
        ui.horizontal_wrapped(|ui| {
            back = ui.link("‹  Histórico").clicked();
            ui.label(
                RichText::new(format!(
                    "  ·  {}   ·   {} {}",
                    r.note.created,
                    r.labels.len(),
                    if r.labels.len() == 1 { "fala" } else { "falas" }
                ))
                .color(muted(ui)),
            );
            edit = ui.button("Abrir nota").clicked();
        });
        ui.add_space(7.);
        ui.label(title(notes::display(&r.note.title), 22.));
        ui.add_space(12.);
        if back || edit {
            review.leave();
            if edit {
                self.visit_note(id)
            }
            return;
        }
        let db = self.notes.db.as_ref().unwrap();
        if review.preview.is_some() {
            if let Err(e) = review.review_cloud(ui, db) {
                self.notify(e.to_string());
            }
            return;
        }
        if let Some(i) = preferences::selector(
            ui,
            "meeting-review",
            &["Resumo", "Transcrição", "Perguntar"],
            review.tab,
        ) {
            review.tab = i;
            review.confirm = false;
            self.meetings.reveal = Some(Instant::now());
        }
        ui.add_space(16.);
        let analyzing = self.live.analyzing.contains(&id);
        if analyzing || review.busy() {
            let mut cancel = false;
            ui.horizontal_wrapped(|ui| {
                ui.spinner();
                ui.label(if analyzing {
                    "Separando vozes neste dispositivo…"
                } else if let Some(j) = &review.job
                    && j.id == id
                {
                    j.state
                } else {
                    "Terminando outra reunião…"
                });
                if review.job.as_ref().is_some_and(|j| j.cancel.is_some()) {
                    cancel = ui.button("Interromper envio").clicked();
                    ui.label("Sair da reunião também interrompe o envio.");
                }
            });
            if cancel {
                review.job = None;
                self.notify("O serviço pode já ter recebido parte do texto.");
                return;
            }
            ui.add_space(10.);
        }
        if self.controller.desktop.motion
            && let Some(t) = self.meetings.reveal
        {
            let f = (t.elapsed().as_secs_f32() / 0.18).min(1.);
            if f < 1. {
                ui.set_opacity(0.5 + 0.5 * f);
                ui.add_space(5. * (1. - f));
                ui.ctx().request_repaint();
            }
        }
        let ready = !analyzing && !review.busy();
        let output = match review.tab {
            0 => review.summary(ui, db, ready, self.live.correction_available),
            1 => review.speech(ui, db, ready),
            _ => review.chat(ui, db, ready, self.live.correction_available),
        };
        if let Err(e) = output {
            self.notify(e.to_string())
        }
    }
}
