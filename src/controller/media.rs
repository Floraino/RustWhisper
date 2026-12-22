use super::{Action, History, Request};
use anyhow::{Context, Result, ensure};
use rustwhisper::{
    engine,
    media::{self, links::Link},
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, Ordering::*},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::JoinHandle,
    time::Duration,
};

const WORKING: u8 = 0;
const CANCELLED: u8 = 1;
const SAVING: u8 = 2;
const RETRY: Duration = Duration::from_millis(100);

#[derive(Default)]
struct Control {
    state: AtomicU8,
    stop: AtomicBool,
}

impl Control {
    fn cancel(&self) {
        if self
            .state
            .compare_exchange(WORKING, CANCELLED, AcqRel, Acquire)
            .is_ok()
        {
            self.stop.store(true, Release);
        }
    }

    fn begin_save(&self) -> Result<()> {
        self.state
            .compare_exchange(WORKING, SAVING, AcqRel, Acquire)
            .map(|_| ())
            .map_err(|_| anyhow::anyhow!("Transcrição cancelada."))
    }
}

pub enum Event {
    Download(Option<f32>),
    Progress(Option<f32>),
    Paused,
    Finished(Result<i64>),
}

pub struct Job {
    control: Arc<Control>,
    pub events: Receiver<Event>,
    worker: Option<JoinHandle<()>>,
}

impl Job {
    pub fn start(
        source: Source,
        folder: Option<i64>,
        speech: engine::Speech,
        actions: Sender<Action>,
    ) -> Result<Self> {
        let (report, events) = mpsc::channel();
        let control = Arc::new(Control::default());
        let worker = control.clone();
        let downloads = matches!(&source, Source::Link(_));
        let handle = std::thread::Builder::new()
            .name("transcricao-de-arquivo".into())
            .spawn(move || {
                let result = run(
                    source,
                    folder,
                    speech,
                    &actions,
                    &report,
                    &worker,
                    Link::download,
                );
                let _ = report.send(Event::Finished(result));
            })
            .context("Não consegui iniciar a transcrição do arquivo.")?;
        Ok(Self {
            control,
            events,
            worker: downloads.then_some(handle),
        })
    }

    pub fn cancel(&self) {
        self.control.cancel();
    }

    pub fn saving(&self) -> bool {
        self.control.state.load(Acquire) == SAVING
    }

    pub fn cancelled(&self) -> bool {
        self.control.state.load(Acquire) == CANCELLED
    }
}

pub enum Source {
    File(PathBuf),
    Link(Link),
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
        // Ao sair, dê ao download tempo para remover a mídia temporária.
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run(
    source: Source,
    folder: Option<i64>,
    speech: engine::Speech,
    actions: &Sender<Action>,
    report: &Sender<Event>,
    control: &Arc<Control>,
    download: impl FnOnce(
        &Link,
        &Path,
        &AtomicBool,
        &mut dyn FnMut(Option<f32>),
    ) -> Result<(PathBuf, String)>,
) -> Result<i64> {
    let mut temporary = None;
    let (path, title) = match source {
        Source::File(path) => {
            let title = media::title(&path);
            (path, title)
        }
        Source::Link(link) => {
            ensure!(!control.stop.load(Acquire), "Transcrição cancelada.");
            let dir = tempfile::Builder::new()
                .prefix("rustwhisper-link-")
                .tempdir()
                .context("Não consegui preparar espaço para o download.")?;
            let _ = report.send(Event::Download(None));
            let downloaded = download(&link, dir.path(), &control.stop, &mut |progress| {
                let _ = report.send(Event::Download(progress));
            })?;
            temporary = Some(dir);
            let _ = report.send(Event::Progress(None));
            downloaded
        }
    };
    let body = media::transcribe(
        &path,
        &control.stop,
        |audio| recognize(actions, report, speech, &control.stop, audio),
        |progress| {
            let _ = report.send(Event::Progress(progress));
        },
    )?;
    if let Some(dir) = temporary {
        dir.close()
            .context("Não consegui remover a mídia temporária.")?;
    }
    let (reply, saved) = mpsc::channel();
    actions
        .send(Action::Media(Command::Save(Save {
            folder,
            title,
            body,
            control: control.clone(),
            reply,
        })))
        .map_err(|_| anyhow::anyhow!("Não consegui entregar a nota para salvar."))?;
    saved.recv().context("Não consegui salvar a nota.")?
}

fn recognize(
    actions: &Sender<Action>,
    report: &Sender<Event>,
    speech: engine::Speech,
    cancelled: &AtomicBool,
    audio: &[f32],
) -> Result<String> {
    let mut paused = false;
    loop {
        ensure!(!cancelled.load(Acquire), "Transcrição cancelada.");
        let (reply, result) = mpsc::channel();
        let pause = Arc::new(AtomicBool::new(false));
        actions
            .send(Action::Media(Command::Read(Clip {
                audio: audio.to_vec(),
                speech,
                pause: pause.clone(),
                reply,
            })))
            .map_err(|_| anyhow::anyhow!("O serviço de transcrição foi encerrado."))?;
        loop {
            if cancelled.load(Acquire) {
                pause.store(true, Release);
                anyhow::bail!("Transcrição cancelada.");
            }
            match result.recv_timeout(RETRY) {
                _ if pause.load(Acquire) => break,
                Ok(result) => return result,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    anyhow::bail!("O motor de transcrição foi encerrado.")
                }
            }
        }
        if !paused {
            paused = true;
            let _ = report.send(Event::Paused);
        }
        std::thread::sleep(RETRY);
    }
}

pub enum Command {
    Read(Clip),
    Save(Save),
}

pub struct Clip {
    audio: Vec<f32>,
    speech: engine::Speech,
    pause: Arc<AtomicBool>,
    reply: Sender<Result<String>>,
}

pub struct Save {
    folder: Option<i64>,
    title: String,
    body: String,
    control: Arc<Control>,
    reply: Sender<Result<i64>>,
}

#[derive(Default)]
pub(super) struct Slot(Option<Arc<AtomicBool>>);

impl Slot {
    pub(super) fn interrupt(&mut self) {
        if let Some(flag) = self.0.take() {
            flag.store(true, Release);
        }
    }

    pub(super) fn handle(
        &mut self,
        command: Command,
        capturing: bool,
        transferring: bool,
        engine: &Sender<Request>,
        history: &History,
        hints: impl FnOnce() -> String,
    ) {
        match command {
            Command::Read(clip) if capturing || transferring => clip.pause.store(true, Release),
            Command::Read(clip) if !clip.pause.load(Acquire) => {
                self.0 = Some(clip.pause.clone());
                let _ = engine.send(Request::Compare(
                    clip.speech,
                    clip.audio,
                    hints(),
                    clip.reply,
                    clip.pause,
                ));
            }
            Command::Read(_) => {}
            Command::Save(note) => {
                let result = (|| {
                    ensure!(
                        !transferring,
                        "Conclua o backup antes de salvar a transcrição."
                    );
                    note.control.begin_save()?;
                    Ok(history
                        .create_media_note(note.folder, &note.title, &note.body)?
                        .id)
                })();
                let _ = note.reply.send(result);
            }
        }
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.interrupt();
    }
}

#[cfg(test)]
mod tests;
