use super::*;

fn speech() -> engine::Speech {
    rustwhisper::settings::Settings::default().speech()
}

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
            speech: speech(),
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
    let job = Job::start(Source::File(path), Some(folder), speech(), actions)?;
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

#[test]
fn downloaded_link_uses_the_same_note_path_and_removes_temporary_media() -> Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    let (actions, pending) = mpsc::channel();
    let (engine, requests) = mpsc::channel();
    let (report, events) = mpsc::channel();
    let (temp, directory) = mpsc::channel();
    let worker = std::thread::spawn(move || -> Result<i64> {
        let source = Source::Link(Link::parse(
            "https://example.test/fala.wav?chave=segredo-ficticio",
        )?);
        run(
            source,
            None,
            speech(),
            &actions,
            &report,
            &Arc::new(Control::default()),
            |_, dir, _, progress| {
                temp.send(dir.to_owned())?;
                let file = dir.join("mídia.wav");
                let mut wav = hound::WavWriter::create(
                    &file,
                    hound::WavSpec {
                        channels: 1,
                        sample_rate: 16_000,
                        bits_per_sample: 16,
                        sample_format: hound::SampleFormat::Int,
                    },
                )?;
                for _ in 0..16_000 {
                    wav.write_sample(4096_i16)?;
                }
                wav.finalize()?;
                progress(Some(1.));
                Ok((file, "Conversa pública".into()))
            },
        )
    });
    let wait = Duration::from_secs(5);
    let dir = directory.recv_timeout(wait)?;
    assert!(matches!(events.recv_timeout(wait)?, Event::Download(None)));
    assert!(matches!(
        events.recv_timeout(wait)?,
        Event::Download(Some(1.))
    ));
    assert!(matches!(events.recv_timeout(wait)?, Event::Progress(None)));
    let mut slot = Slot::default();
    let Action::Media(clip @ Command::Read(_)) = pending.recv_timeout(wait)? else {
        anyhow::bail!("A mídia do link não chegou ao motor.");
    };
    slot.handle(clip, false, false, &engine, &history, String::new);
    let Request::Compare(_, _, _, reply, _) = requests.recv_timeout(wait)? else {
        anyhow::bail!("A mídia do link não usou o Whisper selecionado.");
    };
    reply.send(Ok("Frase sintética.".into()))?;
    let Action::Media(save @ Command::Save(_)) = pending.recv_timeout(wait)? else {
        anyhow::bail!("A transcrição não chegou para salvar.");
    };
    assert!(!dir.exists());
    slot.handle(save, false, false, &engine, &history, String::new);
    let note = history.note(worker.join().unwrap()?)?;
    assert_eq!(note.title, "Conversa pública");
    assert_eq!(note.body, "**00:00:00** Frase sintética.");
    assert!(history.notes("segredo-ficticio")?.is_empty());
    Ok(())
}

#[test]
fn cancelled_link_never_enters_the_download_or_saves_a_note() -> Result<()> {
    let control = Arc::new(Control::default());
    control.cancel();
    let (actions, pending) = mpsc::channel();
    let (report, events) = mpsc::channel();
    let source = Source::Link(Link::parse("https://example.test/fala.wav")?);
    assert!(
        run(
            source,
            None,
            speech(),
            &actions,
            &report,
            &control,
            |_, _, _, _| {
                panic!("A gravação cancelada não pode chegar ao downloader.");
            }
        )
        .is_err()
    );
    assert!(pending.try_recv().is_err());
    assert!(events.try_recv().is_err());
    Ok(())
}

#[test]
fn closing_during_download_cancels_and_waits_for_media_cleanup() -> Result<()> {
    let control = Arc::new(Control::default());
    let worker_control = control.clone();
    let (actions, pending) = mpsc::channel();
    let (report, events) = mpsc::channel();
    let (started, temp_dir) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let source = Source::Link(Link::parse("https://example.test/fala.wav").unwrap());
        let result = run(
            source,
            None,
            speech(),
            &actions,
            &report,
            &worker_control,
            |_, dir, stop, _| {
                std::fs::write(dir.join("parcial.wav"), b"parcial")?;
                started.send(dir.to_owned())?;
                let deadline = std::time::Instant::now() + Duration::from_secs(5);
                while !stop.load(Acquire) && std::time::Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(5));
                }
                anyhow::bail!("Download interrompido.");
            },
        );
        assert!(result.is_err());
    });
    let job = Job {
        control: control.clone(),
        events,
        worker: Some(worker),
    };
    let dir = temp_dir.recv_timeout(Duration::from_secs(5))?;
    assert!(dir.join("parcial.wav").is_file());
    drop(job);
    assert!(control.stop.load(Acquire));
    assert!(!dir.exists());
    assert!(pending.try_recv().is_err());
    Ok(())
}
