use anyhow::Result;
use rustwhisper::engine::{self, RATE, Request};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

fn synthetic_speech() -> Result<Vec<f32>> {
    let mut wav = hound::WavReader::open(engine::data_dir()?.join("bench/pt.wav"))?;
    assert_eq!(
        (wav.spec().channels, wav.spec().sample_rate),
        (1, RATE as u32)
    );
    Ok(wav
        .samples::<i16>()
        .map(|s| s.map(|v| v as f32 / 32768.0))
        .collect::<Result<_, _>>()?)
}

#[test]
#[ignore = "Requer o motor e a voz artificial de scripts/bench.ps1"]
fn live_previews_are_separate_from_the_complete_dictation() -> Result<()> {
    let audio = synthetic_speech()?;
    let (send, inbox) = mpsc::channel();
    let (deliver, results) = mpsc::channel();
    let (reply, discarded) = mpsc::channel();
    send.send(Request::Begin(0))?;
    send.send(Request::Preview(0, audio[..3 * RATE].to_vec(), reply))?;
    send.send(Request::Cancel)?;
    let start = Instant::now();
    let worker = std::thread::spawn(move || {
        engine::listen(inbox, |id, result| deliver.send((id, result)).unwrap());
    });
    let preview = |id, samples: &[f32]| -> Result<String> {
        let (reply, replies) = mpsc::channel();
        send.send(Request::Preview(id, samples.to_vec(), reply))?;
        let (received, text) = replies.recv_timeout(Duration::from_secs(150))?;
        assert_eq!(received, id);
        Ok(text)
    };
    let (id, text) = discarded.recv_timeout(Duration::from_secs(150))?;
    assert_eq!(id, 0);
    assert!(text.is_empty());
    eprintln!("Carga e cancelamento em {} ms", start.elapsed().as_millis());
    assert!(preview(0, &audio[..3 * RATE])?.is_empty());
    send.send(Request::Begin(1))?;
    for (samples, word) in [
        (&audio[..3 * RATE / 4], "reunião"),
        (&audio[..3 * RATE], "reunião"),
        (&audio[..7 * RATE], "relatório"),
        (&audio[audio.len() - 9 * RATE..], "equipe"),
    ] {
        let start = Instant::now();
        let text = preview(1, samples)?;
        eprintln!(
            "Prévia de {} ms em {} ms",
            samples.len() * 1000 / RATE,
            start.elapsed().as_millis()
        );
        assert!(text.contains(word));
        assert!(results.try_recv().is_err());
    }
    assert!(preview(0, &audio[..3 * RATE])?.is_empty());
    assert!(preview(1, &[0.0; RATE])?.is_empty());
    assert!(preview(1, &[0.2, f32::NAN])?.is_empty());
    assert!(preview(1, &audio)?.is_empty());
    let start = Instant::now();
    send.send(Request::Finish(audio))?;
    let (id, result) = results.recv_timeout(Duration::from_secs(150))?;
    eprintln!("Final em {} ms", start.elapsed().as_millis());
    assert_eq!(id, 1);
    let text = result?;
    assert!(text.contains("reunião") && text.contains("equipe"));
    drop(send);
    worker.join().unwrap();
    assert!(results.try_recv().is_err());
    Ok(())
}

#[test]
#[ignore = "Requer o motor e a voz artificial de scripts/bench.ps1"]
fn portuguese_dictation_to_local_history() -> Result<()> {
    use rustwhisper::history::{
        History,
        vocabulary::{self, Kind},
    };
    use std::path::Path;

    let audio = synthetic_speech()?;
    let duration = (audio.len() * 1000 / RATE) as u64;
    let (send, inbox) = mpsc::channel();
    let (deliver, results) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        engine::listen(inbox, |id, result| {
            deliver.send((id, result)).unwrap();
        });
    });
    let mut history = History::open(Path::new(":memory:"))?;
    send.send(Request::Begin(0))?;
    send.send(Request::Cancel)?;
    send.send(Request::Finish(audio.clone()))?;
    let mut words = 0;
    for id in 1..=2 {
        if id == 2 {
            history.add_words("RustWhisper, Horizonte Sul, Ilhéus")?;
            history.put_rule(
                None,
                Kind::Snippet,
                "equipe",
                "grupo de teste\n{{data}} às {{hora}}",
            )?;
        }
        let rules = history.rules()?;
        send.send(if id == 1 {
            Request::Begin(id)
        } else {
            Request::BeginWithHints(id, vocabulary::hints(&rules))
        })?;
        send.send(Request::Finish(audio.clone()))?;
        let (received, result) = results.recv_timeout(Duration::from_secs(150))?;
        assert_eq!(received, id);
        let text = result?;
        assert!(text.contains("reunião") && text.contains("equipe"));
        words += text.split_whitespace().count() as u64;
        let (day, time) = history.local_clock()?;
        let expanded = vocabulary::expand(&rules, &text, &day, &time)?;
        if id == 2 {
            assert!(expanded.contains(&format!("grupo de teste\n{day} às {time}")));
        }
        history.save_final(&text, &expanded, duration)?;
    }
    drop(send);
    worker.join().unwrap();
    assert!(results.try_recv().is_err());
    let entries = history.recent()?;
    assert_eq!(entries.len(), 2);
    let totals = history.totals()?;
    assert_eq!(totals.dictations, 2);
    assert_eq!(totals.duration_ms, 2 * duration);
    assert_eq!(totals.words, words);
    assert_eq!(history.search("equipe", 0)?.len(), 2);
    assert!(entries[0].original.is_some() && entries[1].original.is_none());
    let note = history.create_note(None, &entries[0].text)?;
    assert_eq!(history.notes("reuniao")?[0].id, note.id);
    assert_eq!(history.note(note.id)?.body, entries[0].text);
    assert_eq!(history.totals()?, totals);
    history.delete(entries[0].id)?;
    assert_eq!(history.totals()?, totals);
    Ok(())
}

#[test]
#[ignore = "Requer a instalação opcional de Ollama e Qwen3 4B"]
fn local_corrector() -> Result<()> {
    let mut corrector = rustwhisper::correction::Corrector::default();
    let start = Instant::now();
    corrector.warm()?;
    eprintln!("Aquecimento em {} ms", start.elapsed().as_millis());
    let start = Instant::now();
    let value = corrector.correct("bom dia eu eu terminei o relatório")?;
    eprintln!("Correção em {} ms", start.elapsed().as_millis());
    assert!(value.contains("relatório") && !value.contains("eu eu") && value.ends_with('.'));
    Ok(())
}
