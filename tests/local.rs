use anyhow::Result;
use rustwhisper::{
    engine::{self, RATE, Request},
    history::History,
};
use std::{path::Path, sync::mpsc, time::Duration};

#[test]
#[ignore = "Requer o motor e a voz artificial de scripts/bench.ps1"]
fn portuguese_dictation_to_local_history() -> Result<()> {
    let mut wav = hound::WavReader::open(engine::data_dir()?.join("bench/pt.wav"))?;
    let audio = wav
        .samples::<i16>()
        .map(|s| s.map(|v| v as f32 / 32768.0))
        .collect::<Result<Vec<_>, _>>()?;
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
    for id in 1..=2 {
        send.send(Request::Begin(id))?;
        send.send(Request::Finish(audio.clone()))?;
        let (received, result) = results.recv_timeout(Duration::from_secs(150))?;
        assert_eq!(received, id);
        let text = result?;
        assert!(text.contains("reunião") && text.contains("equipe"));
        history.save(&text, duration)?;
    }
    drop(send);
    worker.join().unwrap();
    assert!(results.try_recv().is_err());
    let entries = history.recent()?;
    assert_eq!(entries.len(), 2);
    let totals = history.totals()?;
    assert_eq!(totals.dictations, 2);
    assert_eq!(totals.duration_ms, 2 * duration);
    assert!(totals.words > 0);
    history.delete(entries[0].id)?;
    assert_eq!(history.totals()?, totals);
    Ok(())
}
