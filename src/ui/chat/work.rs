use super::*;
use crate::controller::Cancel;
use anyhow::{Result, ensure};
use rustwhisper::{
    chat::{Answer, Decision, NO_EVIDENCE, decide},
    cloud::chat as cloud,
    correction::chat as ai,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};

pub(super) struct Job {
    output: Receiver<Result<Outcome>>,
    _cancelled: Cancel,
    pub(super) sent: bool,
}

enum Outcome {
    Review(Preview),
    Done(Answer),
}

fn search(
    db: &History,
    question: &str,
    filter: Filter,
    previous: &[Source],
) -> Result<Vec<Source>> {
    // Para uma pergunta curta de continuação, reutilize só os trechos ainda disponíveis.
    // A conversa anterior e as respostas nunca viram evidência.
    let short = question
        .trim_end_matches(['?', '.', '!'])
        .trim()
        .to_lowercase();
    if filter == Filter::default()
        && !previous.is_empty()
        && matches!(
            short.as_str(),
            "e quando"
                | "quando"
                | "e onde"
                | "onde"
                | "quem"
                | "e quem"
                | "e o horário"
                | "e a data"
                | "e o prazo"
                | "e o valor"
                | "e as tarefas"
                | "resuma isso"
                | "e o que ficou decidido"
        )
    {
        let mut sources = vec![];
        for s in previous {
            if db.source_current(s)? {
                sources.push(s.clone());
            }
        }
        return Ok(sources);
    }
    db.chat_sources(question, filter)
}

fn prepare(
    question: &str,
    filter: Filter,
    provider: Option<Provider>,
    previous: &[Source],
    cancel: &AtomicBool,
) -> Result<Outcome> {
    let db = notes::database()?;
    let sources = search(&db, question, filter, previous)?;
    ensure!(!cancel.load(Ordering::Relaxed), "Pergunta cancelada.");
    Ok(match decide(question, sources, provider)? {
        Decision::Empty => Outcome::Done(Answer {
            text: NO_EVIDENCE.into(),
            sources: vec![],
        }),
        Decision::Review(preview) => Outcome::Review(preview),
        Decision::Local(sources) => Outcome::Done(ai::local(question, &sources)?),
    })
}

fn confirmed(preview: Preview, cancel: &AtomicBool) -> Result<Outcome> {
    preview.validate(&notes::database()?)?;
    let messages = ai::messages(&preview.question, &preview.sources)?;
    let raw = cloud::ask_confirmed(preview.provider, messages, cancel)?;
    Ok(Outcome::Done(ai::parse(&raw, &preview.sources)?))
}

impl Chat {
    pub(in crate::ui) fn busy(&self) -> bool {
        self.job.is_some() || self.preview.is_some()
    }

    pub(super) fn submit(&mut self, ctx: &egui::Context, confirm: bool) {
        if self.job.is_some()
            || self.switching.is_some()
            || self.reading.is_some()
            || confirm != self.preview.is_some()
        {
            return;
        }
        let question = self.draft.trim().to_owned();
        if question.is_empty() || question.len() > 2048 {
            self.problem = Some("Escreva uma pergunta de até 2 KB.".into());
            return;
        }
        let preview = self.preview.take();
        if let Some(p) = &preview
            && (p.question != question || Some(p.provider) != self.service)
        {
            self.problem = Some("A pergunta mudou. Confira a prévia novamente.".into());
            return;
        }
        let (tx, output) = mpsc::channel();
        let cancelled = Cancel::default();
        let flag = cancelled.0.clone();
        let provider = self.service;
        let filter = self.filter;
        let previous = self
            .turns
            .last()
            .map(|t| t.answer.sources.clone())
            .unwrap_or_default();
        self.job = Some(Job {
            output,
            _cancelled: cancelled,
            sent: confirm,
        });
        self.problem = None;
        self.deleting = false;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = match preview {
                Some(p) => confirmed(p, &flag),
                None => prepare(&question, filter, provider, &previous, &flag),
            };
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }

    pub(in crate::ui) fn cancel(&mut self) {
        let sent = self.job.take().is_some_and(|j| j.sent);
        self.preview = None;
        self.problem = sent.then(|| {
            "Envio interrompido. O serviço pode já ter recebido a pergunta e os trechos.".into()
        });
        self.focus = true;
    }

    pub(super) fn poll(&mut self, db: &mut History, ctx: &egui::Context) -> Result<()> {
        let Some(job) = &self.job else { return Ok(()) };
        let result = match job.output.try_recv() {
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(180));
                return Ok(());
            }
            Err(TryRecvError::Disconnected) => {
                Err(anyhow::anyhow!("O processamento parou. Tente novamente."))
            }
            Ok(result) => result,
        };
        self.job = None;
        match result {
            Err(e) => self.problem = Some(e.to_string()),
            Ok(Outcome::Review(p)) => {
                self.reading = None;
                self.preview = Some(p);
            }
            Ok(Outcome::Done(answer)) => {
                let id = db.save_turn(self.id, self.draft.trim(), &answer)?;
                self.archive = false;
                self.id = Some(id);
                self.generation += 1;
                self.focus = true;
                self.draft.clear();
                self.search = None;
                self.reveal = Some(Instant::now());
                self.stale = true;
            }
        }
        ctx.request_repaint();
        Ok(())
    }
}

#[test]
fn cloud_cannot_skip_review_or_use_an_edited_preview() {
    let mut chat = Chat {
        draft: "Pergunta?".into(),
        service: Some(Provider::Groq),
        ..Default::default()
    };
    let ctx = egui::Context::default();
    chat.submit(&ctx, true);
    assert!(chat.job.is_none());
    chat.preview = Some(Preview {
        question: "Outra?".into(),
        provider: Provider::Groq,
        sources: vec![],
    });
    chat.submit(&ctx, true);
    assert!(!chat.busy());
    assert_eq!(chat.draft, "Pergunta?");
    assert!(chat.problem.is_some());
}
#[test]
fn follow_up_reuses_only_current_sources_without_crossing_filters() -> Result<()> {
    let db = History::open(":memory:".as_ref())?;
    let n = db.create_note(None, "O encontro de astronomia será às oito.")?;
    let all = Filter::default();
    let previous = db.chat_sources("astronomia", all)?;
    assert_eq!(previous.len(), 1);
    assert_eq!(search(&db, "E quando?", all, &previous)?, previous);
    let narrow = Filter {
        scope: Scope::Folder(27),
        ..all
    };
    assert!(search(&db, "E quando?", narrow, &previous)?.is_empty());
    assert!(search(&db, "E ontem?", all, &previous)?.is_empty());
    assert!(search(&db, "E o projeto oceano?", all, &previous)?.is_empty());
    db.delete_note(n.id)?;
    assert!(search(&db, "E quando?", all, &previous)?.is_empty());
    Ok(())
}
#[test]
fn while_previewing_do_not_open_a_source_or_start_dictation() -> Result<()> {
    let mut chat = Chat {
        draft: "Teste?".into(),
        ..Default::default()
    };
    assert_eq!(chat.voice_target(), chat.field());
    let (tx, output) = mpsc::channel();
    chat.job = Some(Job {
        output,
        _cancelled: Cancel::default(),
        sent: false,
    });
    assert_eq!(chat.voice_target(), i64::MIN);
    chat.reading = Some(("data".into(), "texto".into()));
    tx.send(Ok(Outcome::Review(Preview {
        question: "Teste?".into(),
        provider: Provider::Groq,
        sources: vec![],
    })))
    .ok();
    let mut db = History::open(":memory:".as_ref())?;
    chat.poll(&mut db, &egui::Context::default())?;
    assert!(chat.reading.is_none() && chat.preview.is_some());
    assert_eq!(chat.voice_target(), i64::MIN);
    chat.cancel();
    assert_eq!(chat.draft, "Teste?");
    Ok(())
}

#[test]
fn protect_draft_before_switch_and_activate_new_question() -> Result<()> {
    let mut chat = Chat {
        draft: "Teste?".into(),
        ..Default::default()
    };
    chat.ask_about(12);
    assert_eq!(chat.draft, "Teste?");
    assert_eq!(chat.filter, Filter::default());
    chat.switch_now(Switch::Note(12));
    assert_eq!(chat.filter.scope, Scope::Note(12));
    chat.archive = true;
    chat.draft = "Pergunta?".into();
    let (tx, output) = mpsc::channel();
    chat.job = Some(Job {
        output,
        _cancelled: Cancel::default(),
        sent: false,
    });
    tx.send(Ok(Outcome::Done(Answer {
        text: NO_EVIDENCE.into(),
        sources: vec![],
    })))
    .ok();
    let mut db = History::open(":memory:".as_ref())?;
    chat.poll(&mut db, &egui::Context::default())?;
    assert!(!chat.archive);
    Ok(())
}

#[test]
fn edited_badge_belongs_only_to_the_older_citation() -> Result<()> {
    let mut db = History::open(":memory:".as_ref())?;
    let mut note = db.create_note(None, "A oficina começa às dez.")?;
    let mut chat = Chat::default();
    for time in ["dez", "onze"] {
        note.body = format!("A oficina começa às {time}.");
        db.save_note(&note)?;
        let sources = db.chat_sources("oficina", Filter::default())?;
        let answer = Answer {
            text: time.into(),
            sources,
        };
        chat.id = Some(db.save_turn(chat.id, "Quando começa a oficina?", &answer)?);
    }
    chat.reload(&db)?;
    let is_changed = |turn: &Turn| chat.changed(&turn.answer.sources[0]);
    assert!(is_changed(&chat.turns[0]));
    assert!(!is_changed(&chat.turns[1]));
    Ok(())
}

#[test]
fn a_spoken_draft_returns_to_the_composer_from_the_compact_list() {
    let mut chat = Chat {
        sidebar: true,
        ..Default::default()
    };
    assert!(chat.accept_voice(chat.field(), "Olá"));
    assert!(!chat.sidebar);
}
