use super::*;
use rustwhisper::models::DEFAULT;

#[test]
fn capture_preempts_the_file_chunk_and_refuses_more_until_idle() -> Result<()> {
    let history = History::open(std::path::Path::new(":memory:"))?;
    let (engine, requests) = mpsc::channel();
    let (reply, _answer) = mpsc::channel();
    let mut slot = Slot::default();
    let first = Arc::new(AtomicBool::new(false));
    let clip = |pause: Arc<AtomicBool>| {
        Command::Read(Clip {
            audio: vec![0.1],
            model: DEFAULT,
            pause,
            reply: reply.clone(),
        })
    };
    slot.handle(
        clip(first.clone()),
        false,
        false,
        &engine,
        &history,
        String::new,
    );
    assert!(matches!(requests.try_recv()?, Request::Compare(..)));
    slot.interrupt();
    assert!(first.load(Acquire));

    let second = Arc::new(AtomicBool::new(false));
    slot.handle(
        clip(second.clone()),
        true,
        false,
        &engine,
        &history,
        String::new,
    );
    assert!(second.load(Acquire));
    assert!(requests.try_recv().is_err());
    let resumed = Arc::new(AtomicBool::new(false));
    slot.handle(
        clip(resumed.clone()),
        false,
        false,
        &engine,
        &history,
        String::new,
    );
    assert!(!resumed.load(Acquire));
    assert!(matches!(requests.try_recv()?, Request::Compare(..)));
    Ok(())
}

#[test]
fn cancelling_before_save_leaves_no_note_and_save_commits_only_once() -> Result<()> {
    let history = History::open(std::path::Path::new(":memory:"))?;
    let (engine, _requests) = mpsc::channel();
    let (reply, answer) = mpsc::channel();
    let cancelled = Arc::new(Control::default());
    cancelled.cancel();
    let save = |control| {
        Command::Save(Save {
            folder: None,
            title: "Conversa".into(),
            body: "**00:00:00** Reunião fictícia.".into(),
            control,
            reply: reply.clone(),
        })
    };
    let mut slot = Slot::default();
    slot.handle(
        save(cancelled),
        false,
        false,
        &engine,
        &history,
        String::new,
    );
    assert!(answer.recv()?.is_err());
    assert!(history.notes("")?.is_empty());

    let control = Arc::new(Control::default());
    slot.handle(
        save(control.clone()),
        false,
        false,
        &engine,
        &history,
        String::new,
    );
    let id = answer.recv()??;
    control.cancel();
    assert!(!control.stop.load(Acquire));
    slot.handle(save(control), false, false, &engine, &history, String::new);
    assert!(answer.recv()?.is_err());
    assert_eq!(history.notes("fictícia")?[0].id, id);
    assert_eq!(history.notes("")?.len(), 1);
    Ok(())
}

#[test]
fn worker_saves_an_editable_note_after_the_last_chunk() -> Result<()> {
    let history = History::open(std::path::Path::new(":memory:"))?;
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("Conversa de teste.wav");
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(&path, spec)?;
    for _ in 0..16_000 {
        wav.write_sample(4096_i16)?;
    }
    wav.finalize()?;
    let folder = history.add_folder(None, "Arquivos")?;
    let (actions, pending) = mpsc::channel();
    let (engine, requests) = mpsc::channel();
    let job = Job::start(path, Some(folder), DEFAULT, actions)?;
    let mut slot = Slot::default();
    let Action::Media(clip @ Command::Read(_)) = pending.recv_timeout(Duration::from_secs(5))?
    else {
        anyhow::bail!("O arquivo não chegou ao motor.");
    };
    slot.handle(clip, false, false, &engine, &history, String::new);
    assert!(history.notes("")?.is_empty());
    let Request::Compare(_, audio, _, reply, _) = requests.try_recv()? else {
        anyhow::bail!("Foi enviado um comando diferente para o motor.");
    };
    assert_eq!(audio.len(), 16_000);
    reply.send(Ok("Frase sintética de teste.".into()))?;
    let Action::Media(save @ Command::Save(_)) = pending.recv_timeout(Duration::from_secs(5))?
    else {
        anyhow::bail!("O texto completo não chegou ao banco.");
    };
    slot.handle(save, false, false, &engine, &history, String::new);
    assert!(matches!(
        job.events.recv_timeout(RETRY * 10)?,
        Event::Progress(Some(_))
    ));
    let Event::Finished(saved) = job.events.recv_timeout(RETRY * 10)? else {
        anyhow::bail!("Não houve resposta do salvamento.");
    };
    let note = history.note(saved?)?;
    assert_eq!(note.folder, Some(folder));
    assert_eq!(note.title, "Conversa de teste");
    assert_eq!(note.body, "**00:00:00** Frase sintética de teste.");
    Ok(())
}
