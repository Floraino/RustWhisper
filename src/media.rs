mod decode;
pub mod links;
mod transcript;

use crate::engine::{NoSpeech, RATE, has_audio};
use anyhow::{Result, ensure};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
use transcript::Transcript;
pub use transcript::title;

pub fn transcribe(
    path: &Path,
    cancelled: &AtomicBool,
    mut recognize: impl FnMut(&[f32]) -> Result<String>,
    mut progress: impl FnMut(Option<f32>),
) -> Result<String> {
    ensure!(path.is_absolute(), "Escolha um arquivo local.");
    #[cfg(windows)]
    ensure!(
        matches!(
            path.components().next(),
            Some(std::path::Component::Prefix(prefix))
                if matches!(prefix.kind(), std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_))
        ),
        "Escolha um arquivo em um disco deste computador."
    );
    let mut elapsed = 0;
    let mut transcript = Transcript::default();
    decode::decode(path, cancelled, |samples, ratio| {
        let result = if has_audio(&samples) {
            recognize(&samples)
        } else {
            Err(NoSpeech.into())
        };
        ensure!(!cancelled.load(Ordering::Acquire), "Transcrição cancelada.");
        transcript.add((elapsed / RATE) as u64, result)?;
        elapsed += samples.len();
        progress(ratio);
        Ok(())
    })?;
    ensure!(!cancelled.load(Ordering::Acquire), "Transcrição cancelada.");
    transcript.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_chunks_keep_the_timeline_without_reaching_the_whisper() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("intervalo.wav");
        let mut wav = hound::WavWriter::create(
            &path,
            hound::WavSpec {
                channels: 1,
                sample_rate: RATE as u32,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            },
        )?;
        for _ in 0..(20 * RATE) {
            wav.write_sample(0_i16)?;
        }
        for _ in 0..(RATE / 4) {
            wav.write_sample(4096_i16)?;
        }
        wav.finalize()?;
        let mut progress = Vec::new();
        let text = transcribe(
            &path,
            &AtomicBool::new(false),
            |samples| {
                crate::engine::validate(samples)?;
                Ok("Frase após o silêncio.".into())
            },
            |ratio| progress.push(ratio),
        )?;
        assert_eq!(text, "**00:00:20** Frase após o silêncio.");
        assert_eq!(progress.len(), 2);
        assert_eq!(progress[1], Some(1.0));
        Ok(())
    }
}
