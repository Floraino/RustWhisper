use super::*;
use crate::engine::NoSpeech;

#[test]
fn keeps_file_timestamps_across_silent_chunks() {
    let mut transcript = Transcript::default();
    transcript.add(0, Ok("Primeira frase.".into())).unwrap();
    transcript.add(20, Err(NoSpeech.into())).unwrap();
    transcript.add(3_661, Ok("Segunda frase.".into())).unwrap();
    assert_eq!(
        transcript.finish().unwrap(),
        "**00:00:00** Primeira frase.\n\n**01:01:01** Segunda frase."
    );
}

#[test]
fn silence_and_invalid_results_never_become_notes() {
    let mut transcript = Transcript::default();
    transcript.add(0, Ok(" \n ".into())).unwrap();
    assert!(transcript.add(20, Ok("resposta\0inválida".into())).is_err());
    assert!(transcript.add(40, Err(anyhow::anyhow!("falha"))).is_err());
    assert!(transcript.finish().is_err());
}

#[test]
fn title_uses_only_a_safe_file_name() {
    assert_eq!(
        title(std::path::Path::new("C:/Equipe/Fala de teste.mp4")),
        "Fala de teste"
    );
    assert_eq!(title(std::path::Path::new("/")), "Transcrição de arquivo");
}
