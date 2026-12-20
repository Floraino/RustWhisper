use crate::session::{Session, Stage};
use anyhow::{Context, Result};
use eframe::egui;
use rustwhisper::{
    audio::Recorder,
    engine::{self, RATE, Request},
    history::{Entry, History, Totals},
    windows::{self, Target},
};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

pub enum Action {
    Toggle(Option<Target>),
    Cancel,
    Delete(i64),
    Recognized(u64, Result<String>),
    Quit,
}

pub enum Update {
    State(Stage, String),
    Meter(f32, u64),
    History(Vec<Entry>, Totals),
    Unsaved(String),
    Failure(String),
    Notice(String),
}

pub struct Controller {
    pub actions: Sender<Action>,
    pub updates: Receiver<Update>,
    pub hotkey: Option<windows::Hotkey>,
}

impl Controller {
    pub fn start(ctx: egui::Context) -> Self {
        let (actions, inbox) = mpsc::channel();
        let (updates, output) = mpsc::channel();
        let shortcut = actions.clone();
        let hotkey = windows::listen(move |target| {
            let _ = shortcut.send(Action::Toggle(target));
        })
        .ok();
        let (engine_tx, engine_rx) = mpsc::channel();
        let result = actions.clone();
        std::thread::spawn(move || {
            engine::listen(engine_rx, |id, text| {
                let _ = result.send(Action::Recognized(id, text));
            })
        });
        std::thread::spawn(move || {
            let notify = |update| {
                let _ = updates.send(update);
                ctx.request_repaint();
            };
            if let Err(err) = run(inbox, engine_tx, &notify) {
                notify(Update::Failure(format!("{err:#}")));
            }
        });
        Self {
            actions,
            updates: output,
            hotkey,
        }
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        let _ = self.actions.send(Action::Quit);
    }
}

fn run(inbox: Receiver<Action>, engine: Sender<Request>, notify: &impl Fn(Update)) -> Result<()> {
    let root = engine::data_dir()?;
    std::fs::create_dir_all(&root).context("Não foi possível criar a pasta local.")?;
    let mut history =
        History::open(&root.join("history.sqlite3")).context("Falha ao abrir o histórico.")?;
    let refresh = |history: &History| -> Result<()> {
        notify(Update::History(history.recent()?, history.totals()?));
        Ok(())
    };
    refresh(&history)?;
    let mut session = Session::default();
    let mut recorder: Option<Recorder> = None;
    let mut target: Option<Target> = None;
    let mut started = Instant::now();
    let mut duration_ms = 0;
    let mut generation = 0;
    let send = |request| {
        engine
            .send(request)
            .map_err(|_| anyhow::anyhow!("O serviço de ditado foi encerrado."))
    };
    let idle = |message: String| notify(Update::State(Stage::Idle, message));

    loop {
        let mut limit = false;
        let event = if session.stage == Stage::Idle {
            inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            let received = inbox.recv_timeout(Duration::from_millis(40));
            session.observe(target.is_some_and(|t| t.is_current()));
            received
        };
        let action = match event {
            Err(RecvTimeoutError::Timeout) => {
                let Some(mic) = &recorder else { continue };
                notify(Update::Meter(mic.level(), started.elapsed().as_secs()));
                if !mic.finished() {
                    continue;
                }
                limit = true;
                Action::Toggle(None)
            }
            Err(RecvTimeoutError::Disconnected) | Ok(Action::Quit) => return Ok(()),
            Ok(event) => event,
        };
        match action {
            Action::Toggle(destination) if session.stage == Stage::Idle => {
                match Recorder::start() {
                    Ok(mic) => {
                        target = destination;
                        started = Instant::now();
                        session.begin(target.is_some());
                        recorder = Some(mic);
                        generation += 1;
                        send(Request::Begin(generation))?;
                        notify(Update::State(Stage::Recording, String::new()));
                    }
                    Err(err) => idle(format!("Não consegui iniciar o microfone. {err}")),
                }
            }
            Action::Cancel if session.stage == Stage::Recording => {
                recorder = None;
                session.complete();
                send(Request::Cancel)?;
                idle("Ditado cancelado.".into());
            }
            Action::Toggle(destination) if session.stage == Stage::Recording => {
                let Some(mic) = recorder.take() else { continue };
                session.finish(!limit && destination.is_some() && destination == target);
                match mic.stop() {
                    Ok(samples) => {
                        duration_ms = (samples.len() * 1000 / RATE) as u64;
                        send(Request::Finish(samples))?;
                        notify(Update::State(Stage::Transcribing, String::new()));
                    }
                    Err(err) => {
                        session.complete();
                        send(Request::Cancel)?;
                        idle(format!("{err}"));
                    }
                }
            }
            Action::Recognized(id, result) if id == generation && session.stage != Stage::Idle => {
                recorder = None;
                let insert = session.complete();
                let text = match result {
                    Ok(text) => text,
                    Err(err) => {
                        idle(format!("{err:#}"));
                        continue;
                    }
                };
                if history.save(&text, duration_ms).is_err() {
                    notify(Update::Unsaved(text));
                    idle("Falha ao salvar. Copie o texto antes de sair.".into());
                    continue;
                }
                let message = match target.take() {
                    Some(t) if insert => match t.insert(&text) {
                        Ok(()) => "Texto enviado à janela de origem.".to_owned(),
                        Err(err) => err.to_string(),
                    },
                    Some(_) => {
                        "O destino mudou ou a gravação foi interrompida. Copie o texto abaixo."
                            .to_owned()
                    }
                    None => "Texto salvo no histórico. Use Copiar para levá-lo a outro aplicativo."
                        .to_owned(),
                };
                idle(message);
                refresh(&history)?;
            }
            Action::Delete(id) if session.stage == Stage::Idle => {
                if history.delete(id).is_err() {
                    notify(Update::Notice("Não consegui apagar o ditado.".into()));
                    continue;
                }
                refresh(&history)?;
            }
            _ => {}
        }
    }
}
