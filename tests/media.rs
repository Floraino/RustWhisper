use anyhow::{Context, Result};
use rustwhisper::{engine::Engine, history::History, media};
use std::{
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

fn fixtures() -> Result<PathBuf> {
    Ok(std::env::var_os("RUSTWHISPER_MEDIA_FIXTURES")
        .context("Gere os arquivos sintéticos com scripts/test_media.ps1.")?
        .into())
}

#[test]
#[ignore = "Requer mídia sintética de scripts/test_media.ps1 e o motor local"]
fn audio_and_video_become_searchable_notes() -> Result<()> {
    let root = fixtures()?;
    let mut engine = Engine::start()?;
    let history = History::open(Path::new(":memory:"))?;
    let before = history.totals()?;
    for ext in ["wav", "mp3", "m4a", "ogg", "opus", "mp4", "mov", "webm"] {
        let path = root.join(format!("fala.{ext}"));
        let text = media::transcribe(
            &path,
            &AtomicBool::new(false),
            |samples| engine.transcribe(samples),
            |_| {},
        )
        .with_context(|| format!("Transcrição sintética em {ext}"))?;
        assert!(text.starts_with("**00:00:00**"), "{ext}");
        assert!(text.to_lowercase().contains("reunião"), "{ext}: {text}");
        history.create_media_note(None, &media::title(&path), &text)?;
    }
    assert_eq!(history.notes("reuniao")?.len(), 8);
    assert_eq!(history.totals()?, before);
    Ok(())
}

#[test]
#[ignore = "Requer mídia sintética de scripts/test_media.ps1"]
fn empty_long_and_cancelled_files_do_not_return_a_transcript() -> Result<()> {
    let root = fixtures()?;
    for (file, expected) in [
        ("sem-audio.mp4", "faixa de áudio"),
        ("longo.flac", "duas horas"),
    ] {
        let error = media::transcribe(
            &root.join(file),
            &AtomicBool::new(false),
            |_| panic!("O arquivo não deveria chegar ao Whisper."),
            |_| {},
        )
        .unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }
    let cancel = AtomicBool::new(false);
    let result = media::transcribe(
        &root.join("fala.wav"),
        &cancel,
        |_| {
            cancel.store(true, std::sync::atomic::Ordering::Release);
            Ok("Transcrição que deve ser descartada.".into())
        },
        |_| panic!("Não deve confirmar progresso após cancelar."),
    );
    assert!(result.unwrap_err().to_string().contains("cancelada"));
    let silence = media::transcribe(
        &root.join("silencio.wav"),
        &AtomicBool::new(false),
        |samples| {
            rustwhisper::engine::validate(samples)?;
            unreachable!("O silêncio não passa pela validação do motor.");
        },
        |_| {},
    );
    assert!(silence.unwrap_err().to_string().contains("fala"));
    Ok(())
}
