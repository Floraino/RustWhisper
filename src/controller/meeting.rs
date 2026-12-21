use super::*;
use rustwhisper::{capture::Capture, detection::AutoEnd, history::meetings::Channel};
use std::collections::VecDeque;

pub mod agenda;
pub(super) mod analysis;
mod stream;
#[cfg(test)]
mod tests;

#[derive(Clone, Default)]
pub struct View {
    pub id: Option<i64>,
    pub title: String,
    pub days: u32,
    pub seconds: u64,
    pub enabled: [bool; 2],
    pub muted: [bool; 2],
    pub levels: [f32; 2],
    pub paused: bool,
    pub finishing: bool,
    pub version: u64,
    pub warning: String,
    pub prompt: Option<Instant>,
    pub scheduled: bool,
    pub dismissed: Option<Instant>,
}

impl View {
    pub fn invite(&mut self, now: Instant, scheduled: bool) {
        if self.prompt.is_none() || (scheduled && !self.scheduled) {
            self.prompt = Some(now);
            self.scheduled = scheduled;
        }
    }
    pub fn expired(&self, now: Instant) -> bool {
        let limit = Duration::from_secs(if self.scheduled { 120 } else { 30 });
        self.prompt
            .is_some_and(|start| now.duration_since(start) >= limit)
    }
    pub fn can_start(&self, stage: Stage) -> bool {
        stage == Stage::Idle && self.id.is_none()
    }
}

pub struct Options {
    pub title: String,
    pub folder: Option<i64>,
    pub devices: [Option<String>; 2],
    pub enabled: [bool; 2],
    pub days: u32,
}

pub enum Command {
    Start(Options),
    Pause,
    Mute(usize),
    Stop,
    Open,
    Dismiss,
    Detect(bool),
    Monitor(Option<bool>),
}

pub(super) struct Service<'a> {
    pub db: &'a mut History,
    pub engine: &'a Sender<Request>,
    pub model: rustwhisper::models::Model,
}

struct Pending {
    at: u64,
    channel: Channel,
    audio: Vec<f32>,
    reply: Receiver<Result<String>>,
}

pub(super) struct Call {
    capture: [Option<Capture>; 2],
    changed: Instant,
    total: Duration,
    frozen: bool,
    tracks: [stream::Track; 2],
    queue: VecDeque<Pending>,
    auto: AutoEnd,
    checkpoint: u64,
    cancel: Cancel,
    audio: Option<analysis::Audio>,
}

impl Default for Call {
    fn default() -> Self {
        Self {
            capture: [None, None],
            changed: Instant::now(),
            total: Duration::ZERO,
            frozen: false,
            tracks: Default::default(),
            queue: VecDeque::new(),
            auto: AutoEnd::default(),
            checkpoint: 0,
            cancel: Cancel::default(),
            audio: None,
        }
    }
}

impl Call {
    pub fn start(options: Options, view: &mut View, db: &mut History) -> Result<Self> {
        anyhow::ensure!(
            options.enabled.contains(&true),
            "Escolha uma fonte de áudio."
        );
        let mut call = Self::default();
        // Resolver as permissões antes de deixar o microfone acumulando amostras.
        #[cfg(target_os = "macos")]
        if options.enabled[0] {
            rustwhisper::capture::authorize_microphone()?;
        }
        let order = if cfg!(target_os = "macos") {
            [1, 0]
        } else {
            [0, 1]
        };
        for i in order {
            if options.enabled[i] {
                call.capture[i] = Some(Capture::open(i == 1, options.devices[i].as_deref())?);
            }
        }
        let id = db.begin_meeting(&options.title, options.folder, options.days)?;
        *view = View {
            id: Some(id),
            enabled: options.enabled,
            title: options.title,
            days: options.days,
            ..Default::default()
        };
        if rustwhisper::diarization::available() {
            call.audio = engine::data_dir()
                .and_then(|root| analysis::Audio::create(&root, id))
                .ok();
        }
        call.changed = Instant::now();
        Ok(call)
    }

    fn elapsed(&self, now: Instant) -> Duration {
        if self.frozen {
            self.total
        } else {
            self.total + now.duration_since(self.changed)
        }
    }

    pub fn control(&mut self, cmd: Command, v: &mut View, now: Instant) {
        if v.finishing {
            return;
        }
        match cmd {
            Command::Pause => v.paused = !v.paused,
            Command::Mute(i) if i < 2 => v.muted[i] = !v.muted[i],
            Command::Stop => v.finishing = true,
            Command::Monitor(external) if !v.paused && v.enabled[1] && !v.muted[1] => {
                let [mic, pc] = &mut self.tracks;
                if !self.auto.tick(
                    now,
                    external,
                    std::mem::take(&mut mic.heard),
                    std::mem::take(&mut pc.heard),
                    v.muted[0] || !v.enabled[0],
                ) {
                    return;
                }
                v.finishing = true;
            }
            _ => return,
        }
        self.total = self.elapsed(now);
        self.changed = now;
        self.frozen = v.paused || v.finishing;
        self.auto = AutoEnd::default();
        for (i, slot) in self.capture.iter_mut().enumerate() {
            if let Some(source) = slot {
                match source.mute(self.frozen || v.muted[i]) {
                    Ok(tail) if !tail.is_empty() => self.tracks[i].append(tail, self.total),
                    Err(e) => v.warning = e.to_string(),
                    _ => {}
                }
            }
            self.tracks[i].heard = false;
        }
    }

    fn enqueue(
        &mut self,
        v: &View,
        service: &Service,
        i: usize,
        (at, samples): (u64, Vec<f32>),
    ) -> Result<()> {
        anyhow::ensure!(
            self.queue.len() < 16,
            "O motor local não acompanhou o áudio. A reunião foi interrompida."
        );
        let (tx, reply) = mpsc::channel();
        let audio = if v.days == 0 && self.audio.is_none() {
            Vec::new()
        } else {
            samples.clone()
        };
        let pos = self.queue.partition_point(|p| p.at <= at);
        self.queue.insert(
            pos,
            Pending {
                at,
                channel: [Channel::Mic, Channel::Pc][i],
                audio,
                reply,
            },
        );
        let _ = service.engine.send(Request::Compare(
            service.model,
            samples,
            String::new(),
            tx,
            self.cancel.0.clone(),
        ));
        Ok(())
    }

    fn save(&mut self, v: &mut View, db: &mut History) -> Result<()> {
        while let Some(first) = self.queue.front() {
            // Uma resposta curta pode terminar antes da fala que a iniciou no outro canal.
            if self.tracks.iter().any(|t| t.before(first.at)) {
                break;
            }
            let text = match first.reply.try_recv() {
                Err(mpsc::TryRecvError::Empty) => break,
                Ok(Ok(text)) => text,
                Ok(Err(e)) if e.is::<engine::NoSpeech>() => String::new(),
                _ => {
                    v.warning = "Falha ao transcrever um trecho. Confira o modelo local.".into();
                    self.control(Command::Stop, v, Instant::now());
                    String::new()
                }
            };
            let chunk = self.queue.pop_front().unwrap();
            db.meeting_chunk(
                v.id.unwrap(),
                v.seconds,
                chunk.at,
                chunk.channel,
                &text,
                &chunk.audio,
            )?;
            if !text.trim().is_empty()
                && let Some(audio) = &mut self.audio
                && audio.append(&chunk.audio).is_err()
            {
                self.audio = None;
            }
            v.version += 1;
        }
        Ok(())
    }

    pub fn tick(&mut self, v: &mut View, service: &mut Service) -> Result<bool> {
        let time = self.elapsed(Instant::now());
        v.seconds = time.as_secs();
        for i in 0..2 {
            let chunk = if self.frozen || v.muted[i] {
                v.levels[i] = 0.;
                self.tracks[i].flush()
            } else if let Some(source) = &mut self.capture[i] {
                match source.drain() {
                    Ok(samples) => {
                        let chunk = self.tracks[i].push(samples, time);
                        v.levels[i] = self.tracks[i].level;
                        chunk
                    }
                    Err(err) => {
                        v.warning = err.to_string();
                        self.control(Command::Stop, v, Instant::now());
                        self.tracks[i].flush()
                    }
                }
            } else {
                None
            };
            if let Some(chunk) = chunk
                && let Err(err) = self.enqueue(v, service, i, chunk)
            {
                v.warning = err.to_string();
                self.control(Command::Stop, v, Instant::now());
            }
        }
        let drained = v.finishing && self.tracks.iter().all(|t| !t.pending());
        self.save(v, service.db)?;
        let id = v.id.unwrap();
        if drained && self.queue.is_empty() {
            service
                .db
                .end_meeting(id, v.seconds, !v.warning.is_empty())?;
            return Ok(true);
        }
        if v.seconds >= self.checkpoint + 20 {
            self.checkpoint = v.seconds;
            service
                .db
                .meeting_chunk(id, v.seconds, v.seconds, Channel::Mic, "", &[])?;
        }
        Ok(false)
    }
}
