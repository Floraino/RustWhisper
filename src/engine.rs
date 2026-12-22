mod hints;
mod nemotron;
pub use nemotron::nemotron_available;
#[cfg(test)]
mod models_tests;

use crate::{
    language::Language,
    models::{DEFAULT, Model},
};
use anyhow::Context;
use anyhow::{Result, ensure};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

#[test]
fn mac_profile_is_per_user_and_never_relative() {
    assert_eq!(
        mac_profile("/Users/synthetic".into()).unwrap(),
        PathBuf::from("/Users/synthetic/Library/Application Support/RustWhisper")
    );
    assert!(mac_profile("".into()).is_err());
    assert!(mac_profile("dir".into()).is_err());
}

#[cfg(any(test, target_os = "macos"))]
fn mac_profile(home: PathBuf) -> Result<PathBuf> {
    ensure!(home.starts_with("/"), "Pasta de dados indisponível.");
    Ok(home.join("Library/Application Support/RustWhisper"))
}

#[cfg(target_os = "macos")]
pub fn data_dir() -> Result<PathBuf> {
    mac_profile(
        std::env::var_os("HOME")
            .context("Pasta de dados indisponível.")?
            .into(),
    )
}

#[cfg(windows)]
pub fn data_dir() -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").context("Pasta de dados indisponível.")?;
    Ok(PathBuf::from(base).join("RustWhisper"))
}

/// Modelo do Whisper e idioma da fala. Mudar um deles recarrega o motor.
pub type Speech = (Model, Language);

pub struct Engine {
    child: Child,
    input: ChildStdin,
    output: ChildStdout,
    cancel: Option<Arc<AtomicBool>>,
}

impl Engine {
    pub fn start() -> Result<Self> {
        Self::start_for(DEFAULT)
    }

    pub fn start_for(model: Model) -> Result<Self> {
        Self::load((model, Language::default()), None)
    }

    fn load((model, language): Speech, cancel: Option<Arc<AtomicBool>>) -> Result<Self> {
        ensure!(
            model.installed(),
            "Baixe o modelo {} antes de usar.",
            model.name
        );
        let root = data_dir()?;
        #[cfg(windows)]
        let runtime = root.join("b5907/Release");
        #[cfg(target_os = "macos")]
        let runtime = {
            let mut dir = std::env::current_exe()?;
            dir.pop();
            if dir.ends_with("Contents/MacOS") {
                dir
            } else {
                root.join("b5907/Release")
            }
        };
        let program = runtime
            .join("rw-engine-v4")
            .with_extension(std::env::consts::EXE_EXTENSION);
        Self::spawn(
            &program,
            &root.join("models").join(model.file),
            (language != Language::default()).then(|| language.code().unwrap_or("auto")),
            cancel,
        )
        .context("Não foi possível carregar o Whisper.")
    }

    fn spawn(
        program: &std::path::Path,
        model: &std::path::Path,
        // Sem idioma, o motor usa português, inclusive o de versões anteriores.
        language: Option<&str>,
        cancel: Option<Arc<AtomicBool>>,
    ) -> Result<Self> {
        let mut command = Command::new(program);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        let mut child = command
            .current_dir(program.parent().context("Pasta do motor indisponível.")?)
            .arg(model)
            .args(language)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("Motor local indisponível. Confira a instalação do RustWhisper.")?;
        let mut engine = Self {
            cancel,
            input: child.stdin.take().unwrap(),
            output: child.stdout.take().unwrap(),
            child,
        };
        engine.exchange(|_, output| {
            ensure!(read_u32(output)? == 1, "Falha ao iniciar o motor.");
            Ok(())
        })?;
        Ok(engine)
    }

    // O processo nativo pode travar no driver. Encerrá-lo também desbloqueia os pipes.
    fn exchange<T: Send>(
        &mut self,
        operation: impl FnOnce(&mut ChildStdin, &mut ChildStdout) -> Result<T> + Send,
    ) -> Result<T> {
        std::thread::scope(|scope| {
            let (tx, rx) = mpsc::sync_channel(1);
            let (input, output) = (&mut self.input, &mut self.output);
            scope.spawn(move || {
                let _ = tx.send(operation(input, output));
            });
            let deadline = Instant::now() + Duration::from_secs(120);
            loop {
                let wait = match &self.cancel {
                    Some(flag) if flag.load(Ordering::Relaxed) => {
                        let _ = self.child.kill();
                        anyhow::bail!("Transcrição cancelada.");
                    }
                    Some(_) => Duration::from_millis(80),
                    None => Duration::from_secs(120),
                };
                match rx.recv_timeout(wait) {
                    Ok(value) => break value,
                    Err(RecvTimeoutError::Timeout) if Instant::now() < deadline => continue,
                    _ => {
                        let _ = self.child.kill();
                        anyhow::bail!("O motor parou de responder.");
                    }
                }
            }
        })
    }

    pub fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
        self.transcribe_with_hints(samples, "")
    }

    pub fn transcribe_with_hints(&mut self, samples: &[f32], hints: &str) -> Result<String> {
        hints::decode(hints, false, |prompt| self.recognize(samples, prompt))
    }

    fn recognize(&mut self, samples: &[f32], hints: &str) -> Result<String> {
        validate(samples)?;
        self.exchange(|input, output| {
            hints::write_audio(input, samples, hints)?;
            read_text(output)
        })
        .context("Não consegui transcrever o ditado.")
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub enum Request {
    Configure(Speech, u32),
    Compare(
        Speech,
        Vec<f32>,
        String,
        mpsc::Sender<Result<String>>,
        Arc<AtomicBool>,
    ),
    Begin(u64),
    BeginWithHints(u64, String),
    BeginPreview(u64, String),
    Preview(u64, Vec<f32>, mpsc::Sender<(u64, String)>),
    BeginNemotron(u64, Arc<AtomicBool>),
    FeedNemotron(u64, Vec<f32>, mpsc::Sender<(u64, String)>),
    CompareNemotron(Vec<f32>, mpsc::Sender<Result<String>>, Arc<AtomicBool>),
    DropModels,
    Finish(Vec<f32>),
    Cancel,
}

pub fn listen(commands: mpsc::Receiver<Request>, deliver: impl Fn(u64, Result<String>)) {
    run(commands, deliver, Engine::load);
}

fn idle_timeout(minutes: u32, elapsed: Duration) -> Option<Duration> {
    let minutes = match minutes {
        0 => return None,
        1 | 5 | 15 | 30 => minutes,
        _ => 5,
    };
    Some(Duration::from_secs(u64::from(minutes) * 60).saturating_sub(elapsed))
}

fn finish(
    engine: &mut Option<Engine>,
    start: impl FnOnce() -> Result<Engine>,
    audio: &[f32],
    hints: &str,
    cancel: Option<Arc<AtomicBool>>,
) -> Result<String> {
    let transcribe = |ready: &mut Engine| {
        ready.cancel = cancel.clone();
        let result = ready.transcribe_with_hints(audio, hints);
        ready.cancel = None;
        result
    };
    // Se o processo caiu durante uma prévia, o áudio completo ainda está disponível.
    let result = match engine.as_mut().map(transcribe) {
        Some(Ok(text)) => Ok(text),
        Some(Err(err)) if !err.is::<std::io::Error>() => Err(err),
        _ => {
            *engine = None;
            start().and_then(|ready| transcribe(engine.insert(ready)))
        }
    };
    if result.as_ref().is_err_and(|e| !e.is::<NoSpeech>()) {
        *engine = None;
    }
    result
}

fn run(
    commands: mpsc::Receiver<Request>,
    deliver: impl Fn(u64, Result<String>),
    start: impl Fn(Speech, Option<Arc<AtomicBool>>) -> Result<Engine>,
) {
    run_with(commands, deliver, start, nemotron::load);
}

fn run_with<N: nemotron::Port>(
    commands: mpsc::Receiver<Request>,
    deliver: impl Fn(u64, Result<String>),
    start: impl Fn(Speech, Option<Arc<AtomicBool>>) -> Result<Engine>,
    start_nemotron: impl Fn(Language, &Arc<AtomicBool>) -> Result<N>,
) {
    let mut engine = None;
    let mut recording = None;
    let mut nemotron = None;
    let mut stream: Option<nemotron::Stream> = None;
    let mut pending = None;
    let mut current = (DEFAULT, Language::default());
    let mut selected = current;
    let mut minutes = 5;
    let mut idle_since = Instant::now();
    loop {
        // Até a última tentativa da fala em curso deve usar o modelo do início.
        let is_idle = recording.is_none() && stream.is_none();
        if is_idle && current != selected {
            engine = None;
            if current.1 != selected.1 {
                nemotron = None;
            }
            current = selected;
        }
        let language = current.1;
        let open_nemotron = |flag: &Arc<AtomicBool>| start_nemotron(language, flag);
        let message = if let Some(request) = pending.take() {
            Ok(request)
        } else if is_idle
            && (engine.is_some() || nemotron.is_some())
            && let Some(delay) = idle_timeout(minutes, idle_since.elapsed())
        {
            commands.recv_timeout(delay)
        } else {
            commands.recv().map_err(|_| RecvTimeoutError::Disconnected)
        };
        match message {
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) | Ok(Request::DropModels) if is_idle => {
                engine = None;
                nemotron = None;
            }
            Err(RecvTimeoutError::Timeout) | Ok(Request::DropModels) => {}
            Ok(Request::Configure(model, delay)) => {
                selected = model;
                minutes = delay;
            }
            Ok(Request::Compare(model, audio, hints, reply, flag)) => {
                if flag.load(Ordering::Relaxed) {
                    continue;
                }
                if !is_idle {
                    let _ = reply.send(Err(anyhow::anyhow!("Conclua o ditado antes de comparar.")));
                    continue;
                }
                nemotron = None;
                if model != current {
                    engine = None;
                }
                let result = finish(
                    &mut engine,
                    || start(model, Some(flag.clone())),
                    &audio,
                    &hints,
                    Some(flag.clone()),
                );
                if model != current {
                    engine = None;
                }
                idle_since = Instant::now();
                let _ = reply.send(result);
            }
            Ok(Request::CompareNemotron(audio, reply, flag)) => {
                if flag.load(Ordering::Relaxed) {
                    continue;
                }
                if !is_idle {
                    let _ = reply.send(Err(anyhow::anyhow!("Conclua o ditado antes de comparar.")));
                    continue;
                }
                engine = None;
                let result = nemotron::batch(&mut nemotron, open_nemotron, &audio, &flag);
                idle_since = Instant::now();
                let _ = reply.send(result);
            }
            Ok(Request::BeginNemotron(id, flag)) if is_idle => {
                if !flag.load(Ordering::Relaxed) {
                    engine = None;
                    stream = Some(nemotron::Stream::begin(
                        id,
                        flag,
                        &mut nemotron,
                        open_nemotron,
                    ));
                }
            }
            Ok(Request::BeginNemotron(..)) => {}
            Ok(Request::FeedNemotron(id, audio, reply)) => {
                let text = stream
                    .as_mut()
                    .filter(|active| active.id == id)
                    .map_or_else(String::new, |active| active.feed(&mut nemotron, &audio));
                let _ = reply.send((id, text));
            }
            Ok(Request::Cancel) => {
                recording = None;
                if stream.take().is_some() {
                    nemotron = None;
                }
                idle_since = Instant::now();
            }
            Ok(Request::Begin(id)) => pending = Some(Request::BeginWithHints(id, String::new())),
            Ok(Request::BeginPreview(id, hints)) => {
                stream = None;
                nemotron = None;
                // A prévia opcional não conclui a sessão. Finish pode tentar o motor local de novo.
                if engine.is_none() {
                    engine = start(current, None).ok();
                }
                recording = Some((id, hints));
            }
            Ok(Request::BeginWithHints(id, hints)) => {
                stream = None;
                nemotron = None;
                if engine.is_none() {
                    match start(current, None) {
                        Ok(ready) => engine = Some(ready),
                        Err(err) => {
                            recording = None;
                            deliver(id, Err(err));
                            continue;
                        }
                    }
                }
                recording = Some((id, hints));
            }
            Ok(Request::Preview(id, audio, reply)) => {
                // Com uma prévia por vez, um novo comando torna o texto pendente obsoleto.
                let mut text = String::new();
                pending = commands.try_recv().ok();
                if pending.is_none()
                    && let Some((current, hints)) = &recording
                    && id == *current
                    && audio.len() <= PREVIEW_SAMPLES
                    && let Some(ready) = engine.as_mut()
                {
                    let result =
                        hints::decode(hints, true, |prompt| ready.recognize(&audio, prompt));
                    if let Err(err) = &result
                        && (err.is::<std::io::Error>()
                            || !matches!(ready.child.try_wait(), Ok(None)))
                    {
                        engine = None;
                    }
                    pending = commands.try_recv().ok();
                    if pending.is_none() {
                        text = result.unwrap_or_default();
                    }
                }
                let _ = reply.send((id, text));
            }
            Ok(Request::Finish(audio)) => {
                if let Some(active) = stream.take() {
                    let result = active.finish(&mut nemotron, open_nemotron, &audio);
                    idle_since = Instant::now();
                    if !active.flag.load(Ordering::Relaxed) {
                        deliver(active.id, result);
                    }
                    continue;
                }
                let Some((id, hints)) = recording.take() else {
                    continue;
                };
                let result = finish(&mut engine, || start(current, None), &audio, &hints, None);
                idle_since = Instant::now();
                deliver(id, result);
            }
        }
    }
}

pub const RATE: usize = 16_000;
pub const MAX_SAMPLES: usize = RATE * 600;
pub(crate) const PREVIEW_SAMPLES: usize = RATE * 9;

pub(crate) fn has_audio(samples: &[f32]) -> bool {
    samples.iter().any(|s| s.abs() > 0.001)
}

pub fn validate(samples: &[f32]) -> Result<()> {
    ensure!(
        samples.len() <= MAX_SAMPLES,
        "O ditado ultrapassou 10 minutos."
    );
    ensure!(
        samples.iter().all(|s| s.abs() <= 1.0),
        "O áudio contém amostras inválidas."
    );
    ensure!(
        has_audio(samples),
        "Não detectei áudio. Confira o microfone."
    );
    Ok(())
}

fn read_u32(reader: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

#[derive(Debug)]
pub struct NoSpeech;
impl std::fmt::Display for NoSpeech {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Não foi possível identificar a fala.")
    }
}
impl std::error::Error for NoSpeech {}

fn read_text(mut reader: impl Read) -> Result<String> {
    let n = read_u32(&mut reader)? as usize;
    ensure!(n <= 256 * 1024, "Resposta muito extensa.");
    let mut bytes = vec![0; n];
    reader.read_exact(&mut bytes)?;
    let text = std::str::from_utf8(&bytes)?.trim();
    ensure!(!text.is_empty(), NoSpeech);
    ensure!(!text.contains('\0'), "Texto inválido.");
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requer o motor e a voz artificial de scripts/bench.ps1"]
    fn final_retries_a_broken_pipe_once() -> Result<()> {
        let audio = hound::WavReader::open(data_dir()?.join("bench/pt.wav"))?
            .samples::<i16>()
            .map(|s| s.map(|v| v as f32 / 32768.))
            .collect::<Result<Vec<_>, _>>()?;
        let (tx, rx) = mpsc::channel();
        tx.send(Request::Begin(1))?;
        tx.send(Request::Finish(audio))?;
        drop(tx);
        let mut dead = Engine::start()?;
        dead.child.kill()?;
        dead.child.wait()?;
        let first = std::cell::Cell::new(Some(dead));
        let (tx, result) = mpsc::channel();
        run(
            rx,
            |_, text| tx.send(text).unwrap(),
            |speech, _| first.take().map_or_else(|| Engine::load(speech, None), Ok),
        );
        assert!(result.try_recv()??.contains("equipe"));
        assert!(result.try_recv().is_err());
        Ok(())
    }

    #[test]
    fn missing_model_reports_before_finish() {
        let (tx, rx) = mpsc::channel();
        let (reply, previews) = mpsc::channel();
        tx.send(Request::Begin(1)).unwrap();
        tx.send(Request::Preview(1, vec![0.2; RATE], reply))
            .unwrap();
        drop(tx);
        let error = std::cell::Cell::new(false);
        run(
            rx,
            |id, result| error.set(id == 1 && result.is_err()),
            |_, _| anyhow::bail!("Sem modelo"),
        );
        assert!(error.get());
        assert_eq!(previews.try_recv().unwrap(), (1, String::new()));
    }

    #[test]
    #[ignore = "Requer o motor e a voz artificial de scripts/bench.ps1"]
    fn failed_preview_process_does_not_lose_the_final_recording() -> Result<()> {
        let audio = hound::WavReader::open(data_dir()?.join("bench/pt.wav"))?
            .samples::<i16>()
            .map(|s| s.map(|v| v as f32 / 32768.0))
            .collect::<Result<Vec<_>, _>>()?;
        let (tx, rx) = mpsc::channel();
        let (reply, preview) = mpsc::channel();
        tx.send(Request::Begin(1))?;
        tx.send(Request::Preview(1, audio[..RATE].to_vec(), reply))?;
        let sender = std::thread::spawn(move || {
            let (id, text) = preview.recv_timeout(Duration::from_secs(150)).unwrap();
            assert_eq!(id, 1);
            assert!(text.is_empty());
            tx.send(Request::Finish(audio)).unwrap();
        });
        let mut dead = Engine::start()?;
        dead.child.kill()?;
        dead.child.wait()?;
        let first = std::cell::Cell::new(Some(dead));
        let (tx, result) = mpsc::channel();
        run(
            rx,
            |_, text| tx.send(text).unwrap(),
            |speech, _| first.take().map_or_else(|| Engine::load(speech, None), Ok),
        );
        sender.join().unwrap();
        assert!(result.try_recv()??.contains("equipe"));
        Ok(())
    }

    #[test]
    fn finish_after_cancel_cannot_submit_audio() {
        let (tx, rx) = mpsc::channel();
        tx.send(Request::Cancel).unwrap();
        tx.send(Request::Finish(vec![0.2; RATE])).unwrap();
        drop(tx);
        let count = std::cell::Cell::new(0);
        run(
            rx,
            |_, _| count.set(count.get() + 1),
            |_, _| anyhow::bail!("Sem modelo"),
        );
        assert_eq!(count.get(), 0);
    }

    #[test]
    fn only_deliver_complete_valid_responses() {
        assert!(read_text(&[0, 0, 0, 0][..]).is_err());
        assert!(read_text(&[255, 255, 255, 255][..]).is_err());
        assert!(read_text(&[3, 0, 0, 0, b'a'][..]).is_err());
        assert!(read_text(&[1, 0, 0, 0, 255][..]).is_err());
        assert_eq!(
            read_text(&[3, 0, 0, 0, b' ', b'O', b'i'][..]).unwrap(),
            "Oi"
        );
    }

    #[test]
    fn refuse_silence_and_invalid_samples_before_recognition() {
        assert!(validate(&[]).is_err());
        assert!(validate(&[0.0; 16000]).is_err());
        assert!(validate(&[0.1, f32::NAN]).is_err());
        assert!(validate(&[0.1, 1.2]).is_err());
        assert!(validate(&[0.1, -0.1]).is_ok());
    }
}
