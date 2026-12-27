mod dev;
pub(crate) mod media;
pub(crate) mod meeting;
pub(crate) mod note;
mod processing;
mod voice;
use crate::{
    session::{Choice, Session, Stage},
    settings::Settings,
};
use anyhow::{Context, Result};
use processing::Draft;
use rustwhisper::history::vocabulary::{self, Kind, Rule};
use rustwhisper::{recordings, tone::Tone};
use voice::Final;
pub use voice::{Cancel, CompareModel, Voice};

use rustwhisper::{
    audio::Recorder,
    engine::{self, RATE, Request},
    history::{Entry, History, Stats, backup},
    platform::{self, Shortcut, Target},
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
    pub meeting: meeting::View,
    pub analyzing: Vec<i64>,
    pub agenda: Arc<meeting::agenda::Agenda>,
    pub playing: Option<i64>,
    pub can_insert: bool,
    pub note: Option<i64>,
    pub question: Option<i64>,
    pub nemotron: bool,
    /// Texto do Modo Dev em conferência.
    pub proposal: Option<Arc<rustwhisper::dev::Proposal>>,
    /// Sobe a cada pedido de reabrir a conferência.
    pub asked: u32,
    /// Programa em foco ou, durante um ditado, aquele onde ele começou.
    pub icon: Option<rustwhisper::float_window::Icon>,
    pub stage: Stage,
    pub seconds: u64,
    pub levels: [f32; 21],
    pub text: Arc<str>,
    pub notice: String,
    pub alert: bool,
    pub id: u64,
}

impl Live {
    pub fn backup_ready(&self) -> bool {
        self.meeting.can_start(self.stage) && self.analyzing.is_empty()
    }
}

pub enum Edit {
    Words(String),
    Put(Option<i64>, Kind, String, String),
    Delete(i64),
}

impl Edit {
    fn apply(self, history: &mut History) -> Result<String> {
        Ok(match self {
            Edit::Words(text) => match history.add_words(&text)? {
                0 => anyhow::bail!("Essas palavras já estão cadastradas."),
                1 => "Palavra adicionada.".into(),
                n => format!("{n} palavras adicionadas."),
            },
            Edit::Put(id, kind, trigger, value) => {
                history.put_rule(id, kind, &trigger, &value)?;
                "Alterações salvas.".into()
            }
            Edit::Delete(id) => {
                history.delete_rule(id)?;
                "Item excluído.".into()
            }
        })
    }
}

pub enum Action {
    Backup(backup::Task),
    BackupShown,
    Media(media::Command),
    Meeting(meeting::Command),
    Speakers(i64, Result<Vec<String>>),
    Agenda(Arc<meeting::agenda::Agenda>),
    Detection(bool),
    Voice(Voice),
    Cloud(u64, Result<String>, Vec<u8>),
    Edit(Edit),

    Tone(usize, Tone),
    Poll,
    Key(bool, Option<Target>, Option<i64>),
    #[cfg(windows)]
    Front,
    #[cfg(target_os = "macos")]
    InterruptedGlobe,
    Start(Option<Target>),
    StartField(i64),
    Import(Box<rustwhisper::history::openwhispr::Batch>),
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
    Proposal(u64, rustwhisper::dev::Proposal),
    Rewrite(u64, String),
    Approve(u64, String, Choice),
    ShowProposal,
    Quit,
}

pub enum Update {
    Backup(Result<backup::Outcome, String>),
    OpenMeeting(Option<String>),
    Question(i64, String),
    IntoNote(i64, String),
    Imported(bool),
    FoundNotes(String, Result<Vec<rustwhisper::history::notes::Summary>>),
    Rules(Arc<[Rule]>, Option<Result<String>>),
    History(Vec<Entry>, Box<Stats>),
    Matches(Option<String>, usize, Result<Vec<Entry>>),
    Notice(String),
    Unsaved(String, Option<String>),
    Failure(String),
}

pub struct Controller {
    pub actions: Sender<Action>,
    pub focused_field: Arc<std::sync::atomic::AtomicI64>,
    pub updates: Receiver<Update>,
    pub calendar: Sender<meeting::agenda::Edit>,
    pub hotkey: Option<platform::Hotkey>,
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
        let live = Arc::new(Mutex::new(initial.clone()));
        meeting::agenda::watch(Arc::downgrade(&live), actions.clone());
        let calendar = meeting::agenda::worker(actions.clone());
        let focused_field = Arc::new(std::sync::atomic::AtomicI64::new(0));
        let desktop =
            crate::desktop::Desktop::new(cc, live.clone(), actions.clone(), focused_field.clone());
        let panel = desktop.panel;
        let keys = actions.clone();
        #[cfg(windows)]
        let front = actions.clone();
        let selected = focused_field.clone();
        #[cfg(target_os = "macos")]
        let (mode, interrupted) = (live.clone(), actions.clone());
        let hotkey = platform::listen(
            initial.settings.shortcut,
            move |down, target| {
                let id = note::input_target(
                    target.is_some(),
                    panel.foreground(),
                    selected.load(std::sync::atomic::Ordering::Acquire),
                );
                let _ = keys.send(Action::Key(down, target, id));
            },
            #[cfg(windows)]
            move || {
                let _ = front.send(Action::Front);
            },
            #[cfg(target_os = "macos")]
            move || mode.lock().unwrap().settings.hold,
            #[cfg(target_os = "macos")]
            move || {
                let _ = interrupted.send(Action::InterruptedGlobe);
            },
        )
        .ok();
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
        let results = actions.clone();
        std::thread::spawn(move || {
            let publish = |view: &Live| {
                *state.lock().unwrap() = view.clone();
                if let Some(w) = overlay.as_ref().and_then(|x| x.upgrade()) {
                    w.wake();
                }
                panel.wake(&ctx);
            };
            if let Err(err) = run(inbox, engine_tx, results, &updates, &mut initial, publish) {
                let _ = updates.send(Update::Failure(format!("{err:#}")));
                initial.stage = Stage::Idle;
                initial.meeting = Default::default();
                initial.analyzing.clear();
                initial.text = "".into();
                initial.notice = "O ditado parou. Reabra o aplicativo.".into();
                initial.alert = true;
                publish(&initial);
            }
        });
        Self {
            actions,
            focused_field,
            updates: output,
            calendar,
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
    results: Sender<Action>,
    updates: &Sender<Update>,
    live: &mut Live,
    publish: impl Fn(&Live),
) -> Result<()> {
    let root = engine::data_dir()?;
    if meeting::analysis::recover(&root).is_err() {
        let _ = updates.send(Update::Notice(
            "Não consegui remover todo o áudio temporário. Verifique a pasta temporary-speech."
                .into(),
        ));
    }
    let mut history =
        History::open(&root.join("history.sqlite3")).context("Falha ao abrir o histórico.")?;
    history.recover_meetings()?;
    let mut call: Option<meeting::Call> = None;
    let refresh = |history: &History| -> Result<()> {
        let _ = updates.send(Update::History(
            history.recent()?,
            Box::new(history.stats()?),
        ));
        Ok(())
    };
    refresh(&history)?;
    let mut session = Session::default();
    let mut rules: Arc<[Rule]> = history.rules()?.into();
    let _ = updates.send(Update::Rules(rules.clone(), None));
    let mut review_route = None;
    let mut draft: Option<Draft> = None;
    let mut clock = (String::new(), String::new());
    let mut original = String::new();
    let mut recorder: Option<Recorder> = None;
    let mut target: Option<Target> = None;
    let mut dev: Option<dev::Plan> = None;
    // No Mac a bolinha mantém o símbolo do RustWhisper.
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut front = None;
    let mut started = Instant::now();
    let mut duration_ms = 0;
    let (reply, previews) = mpsc::channel::<(u64, String)>();
    let mut pending = false;
    let mut streamed = 0;
    let mut stream_cancel: Option<Cancel> = None;
    let mut last = started;
    let send = |request| {
        engine
            .send(request)
            .map_err(|_| anyhow::anyhow!("O serviço de ditado foi encerrado."))
    };

    let mut player = recordings::Player::default();
    let mut cleanup = Instant::now() - Duration::from_secs(60);
    let mut upload: Option<voice::Cancel> = None;
    let mut saved: Option<Vec<u8>> = None;
    let mut transferring = false;
    let mut files = media::Slot::default();
    send(Request::Configure(
        live.settings.speech(),
        live.settings.idle,
    ))?;
    loop {
        if session.stage == Stage::Idle {
            live.note = None;
            live.question = None;
            live.nemotron = false;
            live.proposal = None;
            dev = None;
            live.icon = front.clone();
            stream_cancel = None;
            upload = None;
            saved = None;
        }
        if cleanup.elapsed() >= Duration::from_secs(60) {
            cleanup = Instant::now();
            match history
                .expire_meeting_audio()
                .and_then(|_| history.expire_recordings())
            {
                Ok(0) => {}
                Ok(_) => {
                    if live
                        .playing
                        .is_some_and(|id| history.recording(id).is_err())
                    {
                        player.stop();
                    }
                    refresh(&history)?;
                }
                Err(_) => {
                    let _ = updates.send(Update::Notice(
                        "Não consegui limpar os áudios vencidos. Vou tentar novamente.".into(),
                    ));
                }
            }
        }
        if live.playing.is_some() && !player.playing() {
            player.stop();
            live.playing = None;
        }
        if let Some(active) = call.as_mut() {
            let mut service = meeting::Service {
                db: &mut history,
                engine: &engine,
                speech: live.settings.speech(),
            };
            match active.tick(&mut live.meeting, &mut service) {
                Ok(false) => {}
                result => {
                    let v = std::mem::take(&mut live.meeting);
                    let id = v.id.unwrap();
                    if result.is_ok() && active.analyze(id, results.clone()) {
                        live.analyzing.push(id);
                    } else if result.is_ok() && v.version > 0 {
                        let _ = updates.send(Update::Notice(
                            "Sem identificação de vozes. Os canais originais estão na transcrição."
                                .into(),
                        ));
                    }
                    call = None;
                    live.alert = result.is_err() || !v.warning.is_empty();
                    live.notice = if result.is_err() {
                        let _ = history.end_meeting(v.id.unwrap(), v.seconds, true);
                        "Erro ao salvar a reunião. Confira a nota e o espaço em disco.".into()
                    } else if live.alert {
                        format!("{} A nota contém os trechos salvos.", v.warning)
                    } else {
                        "Reunião salva em Notas.".into()
                    };
                }
            }
        }
        if live.meeting.expired(Instant::now()) {
            live.meeting.prompt = None;
        }
        live.stage = session.stage;
        live.can_insert = session.can_insert;
        live.id = session.id;
        publish(live);
        let event = if session.stage == Stage::Idle {
            inbox.recv_timeout(if call.is_some() {
                Duration::from_millis(75)
            } else if live.playing.is_some() || live.meeting.prompt.is_some() {
                Duration::from_millis(180)
            } else {
                Duration::from_secs(60).saturating_sub(cleanup.elapsed())
            })
        } else {
            let delay = if session.stage == Stage::Recording || draft.is_some() {
                40
            } else {
                170
            };
            let event = inbox.recv_timeout(Duration::from_millis(delay));
            if session.can_insert {
                session.observe(target.is_some_and(|t| t.is_reachable()));
            }
            event
        };
        let mut from_key = false;
        let mut requested_field = None;
        let action = match event {
            #[cfg(windows)]
            Ok(Action::Front) => {
                front = platform::front_icon();
                continue;
            }
            Ok(Action::Quit) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
            Ok(Action::BackupShown) => {
                transferring = false;
                continue;
            }
            // Não iniciar uma captura atrasada por um clique ou atalho recebido durante a cópia.
            Ok(
                Action::Key(..)
                | Action::Start(_)
                | Action::StartField(_)
                | Action::Meeting(_)
                | Action::Position(_),
            ) if transferring => continue,
            Err(RecvTimeoutError::Timeout) if draft.is_some() => Action::Poll,
            Err(RecvTimeoutError::Timeout) => {
                let Some(mic) = &recorder else { continue };
                if !mic.finished() {
                    live.seconds = started.elapsed().as_secs();
                    live.levels.rotate_left(1);
                    *live.levels.last_mut().unwrap() = mic.level();
                    while let Ok((id, text)) = previews.try_recv() {
                        if session.preview_for(id) {
                            pending = false;
                            if live.nemotron || !text.is_empty() {
                                live.text = text.into();
                            }
                        }
                    }
                    if !pending && live.nemotron {
                        if let Some(audio) = mic.chunk(streamed, RATE * 112 / 100) {
                            streamed += audio.len();
                            send(Request::FeedNemotron(session.id, audio, reply.clone()))?;
                            pending = true;
                        }
                    } else if !pending && last.elapsed() >= Duration::from_millis(750) {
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
            Ok(Action::StartField(id)) => {
                requested_field = Some(id);
                Action::Start(None)
            }
            #[cfg(target_os = "macos")]
            Ok(Action::InterruptedGlobe) => {
                if !live.settings.hold || !session.key_stops(false, true) {
                    continue;
                }
                Action::Cancel
            }
            Ok(Action::Key(true, destination, id)) if session.stage == Stage::Idle => {
                requested_field = id;
                from_key = true;
                Action::Start(destination)
            }
            Ok(Action::Key(down, _, _)) if session.key_stops(down, live.settings.hold) => {
                Action::Finish(Choice::Paste)
            }
            Ok(Action::Cloud(id, result, wav))
                if id == session.id && session.stage == Stage::Transcribing =>
            {
                match result {
                    Ok(text) => {
                        send(Request::Cancel)?;
                        saved = (live.settings.retention > 0).then_some(wav);
                        Action::Recognized(id, Ok(text))
                    }
                    Err(_) => {
                        live.notice = "A nuvem falhou. Usei o modelo local.".into();
                        let samples = recordings::decode(&wav)?;
                        saved = (live.settings.retention > 0).then_some(wav);
                        send(Request::Finish(samples))?;
                        continue;
                    }
                }
            }
            Ok(other) => other,
        };
        let mut finish = None;
        match action {
            Action::Media(command) => files.handle(
                command,
                session.stage != Stage::Idle || call.is_some(),
                transferring,
                &engine,
                &history,
                || vocabulary::hints(&rules),
            ),
            Action::Backup(task) => {
                if !live.backup_ready() {
                    let _ = updates.send(Update::Backup(Err(
                        "Aguarde o fim do ditado, da reunião ou da análise de vozes.".into(),
                    )));
                    continue;
                }
                player.stop();
                live.playing = None;
                transferring = true;
                let result = history.backup(task, &root).map_err(|e| e.to_string());
                let restored = matches!(result, Ok(backup::Outcome::Restored(_)));
                let _ = updates.send(Update::Backup(result));
                if restored {
                    // IDs e atalhos da sessão antiga não podem ser aplicados ao novo histórico.
                    publish(live);
                    return Ok(());
                }
            }
            Action::Speakers(id, result) => {
                live.analyzing.retain(|i| *i != id);
                if result
                    .and_then(|labels| history.speakers(id, &labels))
                    .is_err()
                {
                    let _=updates.send(Update::Notice("Não consegui separar as vozes. Confira a transcrição e a pasta temporary-speech.".into()));
                }
            }
            Action::Agenda(snapshot) => live.agenda = snapshot,
            Action::Meeting(command) => {
                use meeting::Command;
                match command {
                    Command::Detect(scheduled)
                        if live.settings.detect && live.meeting.can_start(session.stage) =>
                    {
                        live.meeting.invite(Instant::now(), scheduled);
                    }
                    Command::Open => {
                        let title = live
                            .agenda
                            .imminent(jiff::Timestamp::now().as_second())
                            .map(|e| e.title.clone());
                        live.meeting.prompt = None;
                        let _ = updates.send(Update::OpenMeeting(title));
                    }
                    Command::Dismiss => {
                        live.meeting.prompt = None;
                        live.meeting.dismissed = Some(Instant::now());
                    }
                    Command::Start(options) if live.meeting.can_start(session.stage) => {
                        player.stop();
                        live.playing = None;
                        live.meeting.prompt = None;
                        if !live.settings.model.installed() {
                            let _ = updates.send(Update::Notice(
                                "Baixe o modelo local em Voz para texto antes de iniciar.".into(),
                            ));
                            continue;
                        }
                        match meeting::Call::start(options, &mut live.meeting, &mut history) {
                            Ok(active) => {
                                files.interrupt();
                                call = Some(active);
                                live.notice.clear();
                                live.alert = false;
                            }
                            Err(err) => {
                                let _ = updates.send(Update::Notice(err.to_string()));
                            }
                        }
                    }
                    Command::Start(_) => {
                        let _ = updates
                            .send(Update::Notice("Conclua a captura atual primeiro.".into()));
                    }
                    other => {
                        if let Some(active) = call.as_mut() {
                            active.control(other, &mut live.meeting, Instant::now());
                        }
                    }
                }
            }
            Action::Start(_) if requested_field == Some(i64::MIN) || call.is_some() => continue,
            Action::Start(destination) if session.stage == Stage::Idle => {
                player.stop();
                let nemotron = live.settings.uses_nemotron();
                if nemotron && !engine::nemotron_available() {
                    live.error(
                        "Nemotron indisponível. Confira a instalação ou selecione Whisper em Voz."
                            .into(),
                    );
                    continue;
                }
                *live = Live {
                    settings: live.settings,
                    agenda: live.agenda.clone(),
                    analyzing: std::mem::take(&mut live.analyzing),
                    meeting: meeting::View {
                        dismissed: live.meeting.dismissed,
                        ..Default::default()
                    },
                    note: requested_field.filter(|&id| id > 0),
                    question: requested_field.filter(|&id| id < 0),
                    nemotron,
                    ..Default::default()
                };
                session.begin(destination.is_some(), from_key);
                review_route = None;
                match Recorder::start() {
                    Ok(mic) => {
                        files.interrupt();
                        target = destination;
                        live.icon = destination.and_then(|t| t.icon());
                        started = Instant::now();
                        last = started;
                        pending = false;
                        streamed = 0;
                        recorder = Some(mic);
                        // O microfone abre antes, pois ler o título pode demorar.
                        review_route = live.remote_review(
                            rustwhisper::cloud::Route::configuration().ok().flatten(),
                            || {
                                let app = platform::front_app();
                                // Se o foco já mudou, o tom seria o de outro aplicativo.
                                app.filter(|_| target.is_none_or(|t| t.is_current()))
                            },
                        );
                        dev = dev::Plan::new(
                            live,
                            rustwhisper::dev::Config::load().ok().flatten(),
                            || target?.program(),
                        );
                        if live.nemotron {
                            let cancel = stream_cancel.insert(Cancel::default()).0.clone();
                            send(Request::BeginNemotron(session.id, cancel))?;
                        } else {
                            let begin = if live.voice_settings().provider.is_some() {
                                Request::BeginPreview
                            } else {
                                Request::BeginWithHints
                            };
                            send(begin(session.id, vocabulary::hints(&rules)))?;
                        }
                    }
                    Err(e) => {
                        session.cancel();
                        live.error(format!("Não consegui iniciar o microfone. {e}"));
                    }
                }
            }
            Action::Cancel if session.stage != Stage::Idle => {
                recorder = None;
                let external_review = draft.as_ref().is_some_and(Draft::external)
                    || session.stage != Stage::Recording
                        && dev.as_ref().is_some_and(dev::Plan::external);
                draft = None;
                original.clear();
                stream_cancel = None;
                session.cancel();
                send(Request::Cancel)?;
                live.text = "".into();
                live.notice = if upload.take().is_some() {
                    "Ditado cancelado. Parte do áudio pode já ter sido enviada."
                } else if external_review {
                    "Ditado cancelado. O serviço pode já ter recebido o texto."
                } else {
                    "Ditado cancelado."
                }
                .into();
            }
            Action::Finish(choice) if session.stage == Stage::Recording => {
                let Some(mic) = recorder.take() else { continue };
                match mic.stop() {
                    Ok(samples) => {
                        duration_ms = (samples.len() * 1000 / RATE) as u64;
                        session.stop(choice);
                        match voice::finish(live.voice_settings(), samples) {
                            Ok(Final::Local(samples, wav)) => {
                                saved = wav;
                                send(Request::Finish(samples))?;
                            }
                            Ok(Final::Cloud(provider, wav)) => {
                                let id = session.id;
                                let reply = results.clone();
                                let language = live.settings.language;
                                let flag = upload.insert(voice::Cancel::default()).0.clone();
                                std::thread::spawn(move || {
                                    let response = provider.transcribe(&wav, language, &flag);
                                    let _ = reply.send(Action::Cloud(id, response, wav));
                                });
                            }
                            Err(err) => {
                                stream_cancel = None;
                                send(Request::Cancel)?;
                                session.cancel();
                                live.error(err.to_string());
                            }
                        }
                    }
                    Err(e) => {
                        stream_cancel = None;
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
                        if live.question.is_some() {
                            live.send_question(updates, text);
                            session.cancel();
                            live.text = "".into();
                            continue;
                        }
                        if let Some(plan) = &mut dev {
                            plan.start(session.id, text, results.clone());
                            continue;
                        }
                        if !rules.is_empty() {
                            clock = history.local_clock()?;
                        }
                        draft = Some(match review_route.take() {
                            Some((route, tone)) => Draft::remote(text, route, tone),
                            None => Draft::new(text),
                        });
                    }
                    Err(err) => {
                        draft = None;
                        session.cancel();
                        live.error(format!("{err:#}"));
                    }
                    _ => {}
                }
            }
            Action::Proposal(id, proposal)
                if id == session.id && dev.is_some() && session.stage == Stage::Transcribing =>
            {
                original = proposal.speech.clone();
                live.notice = proposal.notice.into();
                live.propose(proposal);
                session.propose();
            }
            Action::Rewrite(id, text) => {
                live.rewrite(id, session.stage, &text);
            }
            Action::Approve(id, text, choice) => {
                if live.rewrite(id, session.stage, &text) {
                    finish = session.accept(choice);
                }
            }
            Action::ShowProposal => live.asked = live.asked.wrapping_add(1),
            // No Modo Dev só a sobreposição entrega, com o texto que está na tela.
            Action::Finish(_) if live.proposal.is_some() => {}
            Action::Finish(choice) => finish = session.accept(choice),
            Action::Edit(edit) => {
                let result = if session.stage == Stage::Idle {
                    edit.apply(&mut history)
                } else {
                    Err(anyhow::anyhow!("Conclua o ditado antes de editar."))
                };
                if result.is_ok() {
                    rules = history.rules()?.into();
                }
                let _ = updates.send(Update::Rules(rules.clone(), Some(result)));
            }
            Action::CheckDay(previous)
                if session.stage == Stage::Idle && previous != history.today()? =>
            {
                refresh(&history)?
            }
            Action::Refresh if session.stage == Stage::Idle => refresh(&history)?,
            Action::Import(batch) => {
                let ok = live.meeting.can_start(session.stage) && history.import(&batch).is_ok();
                let _ = updates.send(Update::Imported(ok));
                if ok {
                    refresh(&history)?;
                }
            }
            Action::Find(q, offset) if session.stage == Stage::Idle => {
                if live.playing.take().is_some() {
                    player.stop();
                }
                let page = history.search(q.as_deref().unwrap_or_default(), offset);
                if let Some(query) = &q
                    && offset == 0
                {
                    let _ = updates.send(Update::FoundNotes(query.clone(), history.notes(query)));
                }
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
            Action::Voice(action) if live.meeting.can_start(session.stage) => {
                match action.apply(live, &history, &mut player, &engine) {
                    Ok(true) => refresh(&history)?,
                    Ok(false) => {}
                    Err(e) => {
                        let _ = updates.send(Update::Notice(e.to_string()));
                    }
                }
            }
            Action::Voice(_) => {
                let _ = updates.send(Update::Notice(
                    "Conclua o ditado ou a reunião e tente de novo.".into(),
                ));
            }
            Action::Delete(id) if session.stage == Stage::Idle => {
                if live.playing == Some(id) {
                    player.stop();
                    live.playing = None;
                }
                if history.delete(id).is_err() {
                    live.error("Não consegui apagar o ditado.".into());
                }
                refresh(&history)?;
            }
            Action::Detection(_)
            | Action::Position(_)
            | Action::Shortcut(_)
            | Action::Dark(_)
            | Action::Hold(_)
            | Action::Tone(..) => {
                match action {
                    Action::Detection(enabled) => {
                        live.settings.detect = enabled;
                        if !enabled {
                            live.meeting.prompt = None;
                        }
                    }
                    Action::Position(pos) => live.settings.pos = pos,
                    Action::Shortcut(key) => live.settings.shortcut = key,
                    Action::Dark(dark) => live.settings.dark = dark,
                    Action::Tone(app, tone) if session.stage == Stage::Idle => {
                        live.settings.tones.set(app, tone)
                    }
                    Action::Hold(hold) if session.stage == Stage::Idle => live.settings.hold = hold,
                    _ => continue,
                }
                if live.settings.save().is_err() {
                    live.notice = "Preferência aplicada só até fechar o aplicativo.".into();
                }
            }
            _ => {}
        }
        if let Some(waiting) = draft.as_ref()
            && let Some((text, warning)) = waiting.poll(&rules, &clock.0, &clock.1)
        {
            original = draft.take().unwrap().original;
            live.text = text.into();
            if !warning.is_empty() {
                live.notice = format!("{} {warning}", live.notice).trim_start().into();
            }
            if session.can_insert
                && live.text.contains(['\n', '\r', '\t'])
                && !target.is_some_and(|t| t.supports_lines())
            {
                session.require_copy();
            }
            finish = session.recognized();
        }
        if let Some(choice) = finish {
            let text = std::mem::take(&mut live.text);
            if !persist(
                &mut history,
                updates,
                &mut original,
                &text,
                duration_ms,
                saved.as_deref().map(|w| (w, live.settings.retention)),
            ) {
                live.error("Falha ao salvar. Copie o texto no painel antes de sair.".into());
                continue;
            }
            if note::send_note(updates, live.note, choice, &text) {
                refresh(&history)?;
                continue;
            }
            match deliver(choice, target.take(), &text) {
                Ok(msg) => live.notice = format!("{msg} {}", live.notice).trim_end().into(),
                Err(e) => live.error(e.to_string()),
            }
            refresh(&history)?;
        }
    }
}

fn persist(
    history: &mut History,
    updates: &Sender<Update>,
    original: &mut String,
    text: &str,
    duration_ms: u64,
    audio: Option<(&[u8], u32)>,
) -> bool {
    let raw = std::mem::take(original);
    if history
        .save_with_audio(&raw, text, duration_ms, audio)
        .is_ok()
    {
        return true;
    }
    if audio.is_some() && history.save_final(&raw, text, duration_ms).is_ok() {
        let _ = updates.send(Update::Notice(
            "Texto salvo. Não consegui guardar o áudio.".into(),
        ));
        return true;
    }
    let _ = updates.send(Update::Unsaved(
        text.to_string(),
        (raw != text).then_some(raw),
    ));
    false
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
        _ if target.is_some_and(|t| !t.is_reachable()) => {
            anyhow::bail!("O destino não está mais disponível. Use Copiar no histórico.")
        }
        _ => Ok("Ditado salvo no histórico."),
    }
}

#[test]
fn backups_wait_for_dictation_meeting_and_speaker_analysis() {
    let mut live = Live::default();
    assert!(live.backup_ready());
    live.stage = Stage::Recording;
    assert!(!live.backup_ready());
    live.stage = Stage::Idle;
    live.meeting.id = Some(1);
    assert!(!live.backup_ready());
    live.meeting.id = None;
    live.analyzing.push(1);
    assert!(!live.backup_ready());
}

#[test]
fn failed_audio_write_preserves_text_and_counts_once() -> Result<()> {
    let mut history = History::open(std::path::Path::new(":memory:"))?;
    let (updates, rx) = mpsc::channel();
    let mut raw = String::from("frase de teste");
    assert!(persist(
        &mut history,
        &updates,
        &mut raw,
        "Frase de teste.",
        1000,
        Some((b"invalido", 7))
    ));
    assert!(matches!(rx.try_recv()?, Update::Notice(_)));
    assert_eq!(history.totals()?.dictations, 1);
    assert_eq!(history.totals()?.words, 3);
    assert!(!history.recent()?[0].has_audio);
    Ok(())
}

#[test]
fn failed_save_keeps_both_versions_without_changing_totals() {
    let mut history = History::open(std::path::Path::new(":memory:")).unwrap();
    let (tx, rx) = mpsc::channel();
    let mut original = "atalho".to_owned();
    assert!(!persist(
        &mut history,
        &tx,
        &mut original,
        "Equipe\nSul",
        0,
        None
    ));
    let Update::Unsaved(text, raw) = rx.try_recv().unwrap() else {
        panic!("Sem cópia da versão final")
    };
    assert_eq!(text, "Equipe\nSul");
    let raw = raw.expect("Sem cópia do original");
    assert_eq!(raw, "atalho");
    assert_eq!(history.totals().unwrap().words, 0);
}
