use crate::{
    session::{Choice, Session, Stage},
    settings::Settings,
};
use anyhow::{Context, Result};

use rustwhisper::{
    audio::Recorder,
    engine::{self, RATE, Request},
    history::{Entry, History, Stats},
    windows::{self, Shortcut, Target},
};
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    time::{Duration, Instant},
};

#[derive(Default, Clone)]
pub struct Live {
    pub settings: Settings,
    pub can_insert: bool,
    pub stage: Stage,
    pub seconds: u64,
    pub levels: [f32; 21],
    pub text: Arc<str>,
    pub notice: String,
    pub alert: bool,
    pub id: u64,
}

pub enum Action {
    Key(bool, Option<Target>),
    Start(Option<Target>),
    Finish(Choice),
    Cancel,
    Delete(i64),
    Refresh,
    CheckDay(String),
    Find(Option<String>, usize),
    ResetStats,
    Position([f32; 2]),
    Hold(bool),
    Dark(bool),
    Shortcut(Shortcut),
    Recognized(u64, Result<String>),
    Quit,
}

pub enum Update {
    History(Vec<Entry>, Box<Stats>),
    Matches(Option<String>, usize, Result<Vec<Entry>>),
    Notice(String),
    Unsaved(String),
    Failure(String),
}

pub struct Controller {
    pub actions: Sender<Action>,
    pub updates: Receiver<Update>,
    pub hotkey: Option<windows::Hotkey>,
    pub live: Arc<Mutex<Live>>,
    pub desktop: crate::desktop::Desktop,
}

impl Controller {
    pub fn start(cc: &eframe::CreationContext<'_>) -> Self {
        let (actions, inbox) = mpsc::channel();
        let (updates, output) = mpsc::channel();
        let mut initial = Live::default();
        match Settings::load() {
            Ok(settings) => initial.settings = settings,
            Err(_) => initial.notice = "Não consegui ler as preferências. Usando o padrão.".into(),
        }
        let keys = actions.clone();
        let hotkey = windows::listen(initial.settings.shortcut, move |down, target| {
            let _ = keys.send(Action::Key(down, target));
        })
        .ok();
        let live = Arc::new(Mutex::new(initial.clone()));
        let desktop = crate::desktop::Desktop::new(cc, live.clone(), actions.clone());
        let overlay = desktop.window.as_ref().map(Arc::downgrade);
        let (engine_tx, engine_rx) = mpsc::channel();
        let result = actions.clone();
        std::thread::spawn(move || {
            engine::listen(engine_rx, |id, text| {
                let _ = result.send(Action::Recognized(id, text));
            })
        });
        let ctx = cc.egui_ctx.clone();
        let state = live.clone();
        std::thread::spawn(move || {
            let publish = |view: &Live| {
                *state.lock().unwrap() = view.clone();
                if let Some(w) = overlay.as_ref().and_then(|x| x.upgrade()) {
                    w.wake();
                }
                ctx.request_repaint();
            };
            if let Err(err) = run(inbox, engine_tx, &updates, &mut initial, publish) {
                let _ = updates.send(Update::Failure(format!("{err:#}")));
                initial.stage = Stage::Idle;
                initial.text = "".into();
                initial.notice = "O ditado parou. Reabra o aplicativo.".into();
                initial.alert = true;
                publish(&initial);
            }
        });
        Self {
            actions,
            updates: output,
            hotkey,
            live,
            desktop,
        }
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        let _ = self.actions.send(Action::Quit);
    }
}

fn run(
    inbox: Receiver<Action>,
    engine: Sender<Request>,
    updates: &Sender<Update>,
    live: &mut Live,
    publish: impl Fn(&Live),
) -> Result<()> {
    let root = engine::data_dir()?;
    let mut history =
        History::open(&root.join("history.sqlite3")).context("Falha ao abrir o histórico.")?;
    let refresh = |history: &History| -> Result<()> {
        let _ = updates.send(Update::History(
            history.recent()?,
            Box::new(history.stats()?),
        ));
        Ok(())
    };
    refresh(&history)?;
    let mut session = Session::default();
    let mut recorder: Option<Recorder> = None;
    let mut target: Option<Target> = None;
    let mut started = Instant::now();
    let mut duration_ms = 0;
    let (reply, previews) = mpsc::channel::<(u64, String)>();
    let mut pending = false;
    let mut last = started;
    let send = |request| {
        engine
            .send(request)
            .map_err(|_| anyhow::anyhow!("O serviço de ditado foi encerrado."))
    };

    loop {
        live.stage = session.stage;
        live.can_insert = session.can_insert;
        live.id = session.id;
        publish(live);
        let event = if session.stage == Stage::Idle {
            inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            let delay = if session.stage == Stage::Recording {
                40
            } else {
                170
            };
            let event = inbox.recv_timeout(Duration::from_millis(delay));
            if session.can_insert {
                session.observe(target.is_some_and(|t| t.is_current()));
            }
            event
        };
        let mut from_key = false;
        let action = match event {
            Ok(Action::Quit) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
            Err(RecvTimeoutError::Timeout) => {
                let Some(mic) = &recorder else { continue };
                if !mic.finished() {
                    live.seconds = started.elapsed().as_secs();
                    live.levels.rotate_left(1);
                    *live.levels.last_mut().unwrap() = mic.level();
                    while let Ok((id, text)) = previews.try_recv() {
                        pending = false;
                        if session.preview_for(id) && !text.is_empty() {
                            live.text = text.into();
                        }
                    }
                    if !pending && last.elapsed() >= Duration::from_millis(750) {
                        let audio = mic.preview();
                        if audio.len() >= RATE / 2 {
                            send(Request::Preview(session.id, audio, reply.clone()))?;
                            pending = true;
                            last = Instant::now();
                        }
                    }
                    continue;
                }
                Action::Finish(Choice::Review)
            }
            Ok(Action::Key(true, destination)) if session.stage == Stage::Idle => {
                from_key = true;
                Action::Start(destination)
            }
            Ok(Action::Key(down, _)) if session.key_stops(down, live.settings.hold) => {
                Action::Finish(Choice::Paste)
            }
            Ok(other) => other,
        };
        let mut finish = None;
        match action {
            Action::Start(destination) if session.stage == Stage::Idle => {
                *live = Live {
                    settings: live.settings,
                    ..Default::default()
                };
                session.begin(destination.is_some(), from_key);
                match Recorder::start() {
                    Ok(mic) => {
                        target = destination;
                        started = Instant::now();
                        last = started;
                        recorder = Some(mic);
                        send(Request::Begin(session.id))?;
                    }
                    Err(e) => {
                        session.cancel();
                        live.error(format!("Não consegui iniciar o microfone. {e}"));
                    }
                }
            }
            Action::Cancel if session.stage != Stage::Idle => {
                recorder = None;
                session.cancel();
                send(Request::Cancel)?;
                live.text = "".into();
                live.notice = "Ditado cancelado.".into();
            }
            Action::Finish(choice) if session.stage == Stage::Recording => {
                let Some(mic) = recorder.take() else { continue };
                match mic.stop() {
                    Ok(samples) => {
                        duration_ms = (samples.len() * 1000 / RATE) as u64;
                        session.stop(choice);
                        send(Request::Finish(samples))?;
                    }
                    Err(e) => {
                        session.cancel();
                        send(Request::Cancel)?;
                        live.error(e.to_string());
                    }
                }
            }
            Action::Recognized(id, result)
                if session.id == id
                    && matches!(session.stage, Stage::Recording | Stage::Transcribing) =>
            {
                recorder = None;
                match result {
                    Ok(text) if session.stage == Stage::Transcribing => {
                        live.text = text.into();
                        finish = session.recognized();
                    }
                    Err(err) => {
                        session.cancel();
                        live.error(format!("{err:#}"));
                    }
                    _ => {}
                }
            }
            Action::Finish(choice) => finish = session.accept(choice),
            Action::CheckDay(previous)
                if session.stage == Stage::Idle && previous != history.today()? =>
            {
                refresh(&history)?
            }
            Action::Refresh if session.stage == Stage::Idle => refresh(&history)?,
            Action::Find(q, offset) if session.stage == Stage::Idle => {
                let page = history.search(q.as_deref().unwrap_or_default(), offset);
                let _ = updates.send(Update::Matches(q, offset, page));
            }
            Action::ResetStats if session.stage == Stage::Idle => {
                let msg = if history.reset_stats().is_ok() {
                    refresh(&history)?;
                    "Estatísticas zeradas. Seus textos foram preservados."
                } else {
                    "Não consegui zerar as estatísticas."
                };
                let _ = updates.send(Update::Notice(msg.into()));
            }
            Action::Delete(id) if session.stage == Stage::Idle => {
                if history.delete(id).is_err() {
                    live.error("Não consegui apagar o ditado.".into());
                }
                refresh(&history)?;
            }
            Action::Position(_) | Action::Shortcut(_) | Action::Dark(_) | Action::Hold(_) => {
                match action {
                    Action::Position(pos) => live.settings.pos = pos,
                    Action::Shortcut(key) => live.settings.shortcut = key,
                    Action::Dark(dark) => live.settings.dark = dark,
                    Action::Hold(hold) if session.stage == Stage::Idle => live.settings.hold = hold,
                    _ => continue,
                }
                if live.settings.save().is_err() {
                    live.notice = "Preferência aplicada só até fechar o aplicativo.".into();
                }
            }
            _ => {}
        }
        if let Some(choice) = finish {
            let text = std::mem::take(&mut live.text);
            if history.save(&text, duration_ms).is_err() {
                let _ = updates.send(Update::Unsaved(text.to_string()));
                live.error("Falha ao salvar. Copie o texto no painel antes de sair.".into());
                continue;
            }
            match deliver(choice, target.take(), &text) {
                Ok(msg) => live.notice = msg.into(),
                Err(e) => live.error(e.to_string()),
            }
            refresh(&history)?;
        }
    }
}

impl Live {
    fn error(&mut self, message: String) {
        self.text = "".into();
        self.notice = message;
        self.alert = true;
    }
}

fn deliver(choice: Choice, target: Option<Target>, text: &str) -> Result<&'static str> {
    match choice {
        Choice::Copy => {
            arboard::Clipboard::new()
                .and_then(|mut c| c.set_text(text))
                .context("Não consegui copiar. O ditado está no histórico.")?;
            Ok("Ditado copiado.")
        }
        Choice::Paste | Choice::Send => {
            target
                .context("Sem destino. Use Copiar no histórico.")?
                .insert(text, choice == Choice::Send)?;
            Ok(if choice == Choice::Send {
                "Texto enviado com Enter."
            } else {
                "Texto colado."
            })
        }
        _ if target.is_some_and(|t| !t.is_current()) => {
            anyhow::bail!("O foco mudou. Use Copiar no histórico.")
        }
        _ => Ok("Ditado salvo no histórico."),
    }
}
