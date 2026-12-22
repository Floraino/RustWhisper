use super::*;
use rustwhisper::history::meetings::Status;

fn fake_call(days: u32) -> Result<(Call, View, History)> {
    let mut db = History::open(std::path::Path::new(":memory:"))?;
    let id = db.begin_meeting("Lago", None, days)?;
    Ok((
        Call::default(),
        View {
            id: Some(id),
            days,
            ..Default::default()
        },
        db,
    ))
}

#[test]
fn no_parallel_capture_no_silent_start_and_pause_freezes_clock() -> Result<()> {
    let (mut call, mut view, _) = fake_call(0)?;
    assert!(!view.can_start(Stage::Idle));
    assert!(!View::default().can_start(Stage::Recording));
    assert!(View::default().can_start(Stage::Idle));
    let now = Instant::now();
    call.changed = now;
    call.control(Command::Pause, &mut view, now + Duration::from_secs(4));
    assert!(view.paused);
    call.control(Command::Mute(1), &mut view, now + Duration::from_secs(8));
    call.control(Command::Pause, &mut view, now + Duration::from_secs(14));
    assert!(view.muted[1] && !view.paused);
    assert_eq!(call.elapsed(now + Duration::from_secs(16)).as_secs(), 6);
    Ok(())
}

#[test]
fn stop_waits_for_last_reply_and_opt_out_keeps_no_samples() -> Result<()> {
    let (mut call, mut view, mut db) = fake_call(0)?;
    let (engine, rx) = mpsc::channel();
    let mut service = Service {
        db: &mut db,
        engine: &engine,
        speech: Settings::default().speech(),
    };
    call.tracks[0].push(vec![0.02; 1600], Duration::from_millis(100));
    call.control(Command::Stop, &mut view, Instant::now());
    assert!(!call.tick(&mut view, &mut service)?);
    assert!(call.queue.front().unwrap().audio.is_empty());
    let Request::Compare(_, _, _, reply, _) = rx.try_recv()? else {
        panic!()
    };
    reply.send(Ok("Trecho final".into())).unwrap();
    assert!(call.tick(&mut view, &mut service)?);
    let id = view.id.unwrap();
    assert!(db.note(id)?.transcript.contains("Microfone · Trecho final"));
    assert!(db.meeting_clips(id)?.is_empty());
    assert_eq!(db.meetings()?[0].status, Status::Completed);
    Ok(())
}

#[test]
fn engine_failure_keeps_optional_audio_and_marks_interruption() -> Result<()> {
    let (mut call, mut view, mut db) = fake_call(1)?;
    let (engine, rx) = mpsc::channel();
    let mut service = Service {
        db: &mut db,
        engine: &engine,
        speech: Settings::default().speech(),
    };
    call.tracks[1].push(vec![0.02; 1600], Duration::from_millis(100));
    call.control(Command::Stop, &mut view, Instant::now());
    assert!(!call.tick(&mut view, &mut service)?);
    drop(rx);
    assert!(call.tick(&mut view, &mut service)?);
    assert_eq!(db.meeting_clips(view.id.unwrap())?.len(), 1);
    assert_eq!(db.meetings()?[0].status, Status::Interrupted);
    Ok(())
}

#[test]
#[ignore = "Requer Whisper local e a voz sintética de scripts/bench.ps1"]
fn synthetic_speech_reaches_meeting_note_through_local_engine() -> Result<()> {
    let (mut call, mut view, mut db) = fake_call(1)?;
    let mut wav = hound::WavReader::open(rustwhisper::engine::data_dir()?.join("bench/pt.wav"))?;
    assert_eq!((wav.spec().channels, wav.spec().sample_rate), (1, 16000));
    let audio = wav
        .samples::<i16>()
        .map(|s| s.map(|v| v as f32 / 32768.))
        .collect::<Result<Vec<_>, _>>()?;
    let (engine, rx) = mpsc::channel();
    let task = std::thread::spawn(move || rustwhisper::engine::listen(rx, |_, _| panic!()));
    let mut service = Service {
        db: &mut db,
        engine: &engine,
        speech: Settings::default().speech(),
    };
    for (i, part) in audio.chunks(1600).enumerate() {
        let t = Duration::from_millis((i as u64 + 1) * 100);
        if let Some(chunk) = call.tracks[1].push(part.to_vec(), t) {
            call.enqueue(&view, &service, 1, chunk)?;
        }
    }
    call.changed = Instant::now() - Duration::from_secs(audio.len() as u64 / 16000 + 1);
    call.control(Command::Stop, &mut view, Instant::now());
    let started = Instant::now();
    while !call.tick(&mut view, &mut service)? {
        assert!(started.elapsed() < Duration::from_secs(180));
        std::thread::sleep(Duration::from_millis(30));
    }
    drop(engine);
    task.join().unwrap();
    let id = view.id.unwrap();
    let text = db.note(id)?.transcript.to_lowercase();
    assert!(text.contains("pc ·") && text.contains("reunião") && text.contains("equipe"));
    assert!(db.meeting_clips(id)?.len() > 1);
    assert_eq!(db.totals()?.words, 0);
    Ok(())
}

#[test]
fn noise_does_not_end_a_meeting_and_dropping_a_call_cancels_the_queue() -> Result<()> {
    let (mut call, mut v, mut db) = fake_call(0)?;
    let (engine, rx) = mpsc::channel();
    let mut service = Service {
        db: &mut db,
        engine: &engine,
        speech: Settings::default().speech(),
    };
    for _ in 0..2 {
        call.enqueue(&v, &service, 0, (0, vec![0.1; 1600]))?;
    }
    let Request::Compare(_, _, _, tx, _) = rx.try_recv()? else {
        panic!()
    };
    tx.send(Err(
        anyhow::Error::new(engine::NoSpeech).context("Transcrição")
    ))
    .unwrap();
    assert!(!call.tick(&mut v, &mut service)?);
    assert!(!v.finishing);
    let Request::Compare(_, _, _, _, flag) = rx.try_recv()? else {
        panic!()
    };
    drop(call);
    assert!(flag.load(std::sync::atomic::Ordering::Relaxed));
    Ok(())
}

#[test]
fn simultaneous_speech_and_last_packets_are_written_in_order() -> Result<()> {
    let (mut call, mut v, mut db) = fake_call(0)?;
    let (engine, rx) = mpsc::channel();
    let mut service = Service {
        db: &mut db,
        engine: &engine,
        speech: Settings::default().speech(),
    };
    call.changed = Instant::now() - Duration::from_secs(3);
    call.tracks[1].push(vec![0.1; 16000], Duration::from_secs(1));
    call.enqueue(&v, &service, 0, (2, vec![0.1; 1600]))?;
    let Request::Compare(_, _, _, tx, _) = rx.try_recv()? else {
        panic!()
    };
    tx.send(Ok("Depois".into())).unwrap();
    assert!(!call.tick(&mut v, &mut service)?);
    call.tracks[1].append(vec![0.2; 800], Duration::from_secs(3));
    call.control(Command::Stop, &mut v, Instant::now());
    assert!(!call.tick(&mut v, &mut service)?);
    let Request::Compare(_, data, _, tx, _) = rx.try_recv()? else {
        panic!()
    };
    assert!(data.ends_with(&[0.2; 800]));
    tx.send(Ok("Antes".into())).unwrap();
    assert!(call.tick(&mut v, &mut service)?);
    let text = db.note(v.id.unwrap())?.transcript;
    assert!(text.ends_with("Depois") && text.contains("Antes"));
    Ok(())
}

#[test]
fn a_calendar_invite_waits_two_minutes_and_a_mic_hint_waits_thirty_seconds() {
    let mut v = View::default();
    let now = Instant::now();
    v.invite(now, false);
    assert!(!v.expired(now + Duration::from_secs(29)));
    assert!(v.expired(now + Duration::from_secs(30)));
    let mut v = View::default();
    v.invite(now, true);
    v.invite(now + Duration::from_secs(2), false);
    assert!(!v.expired(now + Duration::from_secs(119)));
    assert!(v.expired(now + Duration::from_secs(120)));
    assert!(v.id.is_none());
}

#[test]
fn automatic_analysis_never_turns_on_optional_audio_retention() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "rw-call-{}-{}",
        std::process::id(),
        jiff::Timestamp::now().as_nanosecond()
    ));
    std::fs::create_dir(&root)?;
    let (mut call, mut view, mut db) = fake_call(0)?;
    let id = view.id.unwrap();
    call.audio = Some(analysis::Audio::create(&root, id)?);
    let (engine, rx) = mpsc::channel();
    let mut service = Service {
        db: &mut db,
        engine: &engine,
        speech: Settings::default().speech(),
    };
    for text in ["Uma frase", "   ", "Outra frase"] {
        call.enqueue(&view, &service, 0, (0, vec![0.1; RATE]))?;
        let Request::Compare(_, _, _, reply, _) = rx.try_recv()? else {
            panic!()
        };
        reply.send(Ok(text.to_owned())).unwrap();
    }
    call.control(Command::Stop, &mut view, Instant::now());
    assert!(call.tick(&mut view, &mut service)?);
    assert!(db.meeting_clips(id)?.is_empty());
    assert_eq!(db.insight(id)?.labels.len(), 2);
    let folder = root.join("temporary-speech");
    assert_eq!(
        std::fs::metadata(folder.join(format!("{id}.wav")))?.len(),
        64044
    );
    drop(call);
    std::fs::remove_dir(folder)?;
    std::fs::remove_dir(root)?;
    Ok(())
}
