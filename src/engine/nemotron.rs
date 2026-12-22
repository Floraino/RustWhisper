use super::{Engine, MAX_SAMPLES, NoSpeech, data_dir, read_u32, validate};
use crate::language::Language;
use anyhow::{Context, Result, ensure};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[cfg(test)]
mod tests;

fn paths() -> Result<(PathBuf, PathBuf)> {
    let root = data_dir()?;
    Ok((
        root.join("transcribe-0.6.0/rw-nemotron-v1.exe"),
        root.join("models/nemotron-3.5-asr-streaming-0.6b-Q5_K_M.gguf"),
    ))
}

pub fn nemotron_available() -> bool {
    cfg!(windows)
        && paths().is_ok_and(|(worker, model)| {
            worker.is_file()
                && worker.with_file_name("transcribe.dll").is_file()
                && model
                    .metadata()
                    .is_ok_and(|info| info.is_file() && info.len() == 559_647_200)
        })
}

pub(super) fn load(language: Language, flag: &Arc<AtomicBool>) -> Result<Engine> {
    ensure!(
        nemotron_available(),
        "Instale o motor e o modelo do Nemotron em Voz."
    );
    let (worker, model) = paths()?;
    Engine::spawn(
        &worker,
        &model,
        (language != Language::default()).then_some(language.tag),
        Some(flag.clone()),
    )
    .context("Não consegui carregar o Nemotron.")
}

pub(super) enum Operation<'a> {
    Begin,
    Feed(&'a [f32]),
    Finish(&'a [f32]),
    Batch(&'a [f32]),
}

pub(super) trait Port: Sized {
    fn request(&mut self, operation: Operation<'_>, flag: &Arc<AtomicBool>) -> Result<String>;
}

impl Port for Engine {
    fn request(&mut self, operation: Operation<'_>, flag: &Arc<AtomicBool>) -> Result<String> {
        self.cancel = Some(flag.clone());
        let result = self.exchange(|input, output| {
            let (code, samples): (u32, Option<&[f32]>) = match operation {
                Operation::Begin => (1, None),
                Operation::Feed(pcm) => (2, Some(pcm)),
                Operation::Finish(pcm) => (3, Some(pcm)),
                Operation::Batch(pcm) => (5, Some(pcm)),
            };
            let mut request = Vec::with_capacity(8 + samples.map_or(0, |pcm| pcm.len() * 4));
            request.extend_from_slice(&code.to_le_bytes());
            if let Some(pcm) = samples {
                request.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
                request.extend(pcm.iter().flat_map(|value| value.to_le_bytes()));
            }
            input.write_all(&request)?;
            read_reply(output)
        });
        self.cancel = None;
        result.context("O Nemotron não conseguiu processar o áudio.")
    }
}

fn read_reply(mut output: impl Read) -> Result<String> {
    let size = read_u32(&mut output)? as usize;
    ensure!(size <= 256 * 1024, "Resposta inválida do Nemotron.");
    let mut bytes = vec![0; size];
    output.read_exact(&mut bytes)?;
    let text = String::from_utf8(bytes)?;
    ensure!(!text.contains('\0'), "Texto inválido do Nemotron.");
    Ok(text)
}

fn request<N: Port>(
    engine: &mut Option<N>,
    start: impl FnOnce(&Arc<AtomicBool>) -> Result<N>,
    operation: Operation<'_>,
    flag: &Arc<AtomicBool>,
) -> Result<String> {
    ensure!(!flag.load(Ordering::Relaxed), "Transcrição cancelada.");
    if engine.is_none() {
        *engine = Some(start(flag)?);
    }
    let result = engine.as_mut().unwrap().request(operation, flag);
    if result.is_err() || flag.load(Ordering::Relaxed) {
        *engine = None;
    }
    result
}

fn speech(text: String) -> Result<String> {
    ensure!(!text.trim().is_empty(), NoSpeech);
    Ok(text)
}

pub(super) fn batch<N: Port>(
    engine: &mut Option<N>,
    start: impl FnOnce(&Arc<AtomicBool>) -> Result<N>,
    audio: &[f32],
    flag: &Arc<AtomicBool>,
) -> Result<String> {
    validate(audio)?;
    speech(request(engine, start, Operation::Batch(audio), flag)?)
}

pub(super) struct Stream {
    pub(super) id: u64,
    pub(super) flag: Arc<AtomicBool>,
    fed: usize,
    healthy: bool,
}

impl Stream {
    pub(super) fn begin<N: Port>(
        id: u64,
        flag: Arc<AtomicBool>,
        engine: &mut Option<N>,
        start: impl FnOnce(&Arc<AtomicBool>) -> Result<N>,
    ) -> Self {
        let healthy = request(engine, start, Operation::Begin, &flag).is_ok();
        Self {
            id,
            flag,
            fed: 0,
            healthy,
        }
    }

    pub(super) fn feed<N: Port>(&mut self, engine: &mut Option<N>, audio: &[f32]) -> String {
        if !self.healthy {
            return String::new();
        }
        if audio.is_empty()
            || audio.len() > MAX_SAMPLES - self.fed
            || audio.iter().any(|value| !(-1.0..=1.0).contains(value))
        {
            self.healthy = false;
            *engine = None;
            return String::new();
        }
        match request(
            engine,
            |_| anyhow::bail!("Nemotron indisponível."),
            Operation::Feed(audio),
            &self.flag,
        ) {
            Ok(text) => {
                self.fed += audio.len();
                text
            }
            Err(_) => {
                self.healthy = false;
                String::new()
            }
        }
    }

    pub(super) fn finish<N: Port>(
        &self,
        engine: &mut Option<N>,
        start: impl FnOnce(&Arc<AtomicBool>) -> Result<N>,
        audio: &[f32],
    ) -> Result<String> {
        if let Err(error) = validate(audio) {
            *engine = None;
            return Err(error);
        }
        if self.healthy
            && let Some(tail) = audio.get(self.fed..)
            && let Ok(text) = request(
                engine,
                |_| anyhow::bail!("Nemotron indisponível."),
                Operation::Finish(tail),
                &self.flag,
            )
        {
            return speech(text);
        }
        *engine = None;
        batch(engine, start, audio, &self.flag)
    }
}
