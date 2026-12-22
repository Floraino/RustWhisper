use super::*;
use crate::models::MODELS;
use std::cell::RefCell;

fn speech(model: Model) -> Speech {
    (model, Language::default())
}

#[test]
fn a_new_language_reloads_both_engines_only_after_the_current_recording() -> Result<()> {
    let english = Language::from_tag("en-US").unwrap();
    let (tx, rx) = mpsc::channel();
    tx.send(Request::Begin(1))?;
    tx.send(Request::Configure((DEFAULT, english), 5))?;
    tx.send(Request::Finish(vec![0.2; RATE]))?;
    tx.send(Request::Begin(2))?;
    tx.send(Request::BeginNemotron(3, Arc::default()))?;
    drop(tx);
    let starts = RefCell::new(Vec::new());
    run_with(
        rx,
        |_, _| (),
        |(_, language), _| {
            starts.borrow_mut().push(language);
            anyhow::bail!("Sem modelo")
        },
        |language, _| -> Result<Engine> {
            starts.borrow_mut().push(language);
            anyhow::bail!("Sem modelo")
        },
    );
    assert_eq!(starts.into_inner(), [Language::default(), english, english]);
    Ok(())
}

#[test]
fn comparison_can_be_cancelled_while_loading() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let (reply, response) = mpsc::channel();
    let flag = Arc::new(AtomicBool::new(false));
    tx.send(Request::Compare(
        speech(DEFAULT),
        vec![0.1; RATE],
        String::new(),
        reply,
        flag.clone(),
    ))?;
    drop(tx);
    run(
        rx,
        |_, _| panic!(),
        |_, cancel| {
            flag.store(true, Ordering::Relaxed);
            assert!(cancel.unwrap().load(Ordering::Relaxed));
            anyhow::bail!("Comparação cancelada.")
        },
    );
    assert!(response.try_recv()?.is_err());
    Ok(())
}

#[test]
fn closed_comparison_does_not_start_the_model() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let (reply, _) = mpsc::channel();
    tx.send(Request::Compare(
        speech(DEFAULT),
        vec![0.2; RATE],
        String::new(),
        reply,
        Arc::new(AtomicBool::new(true)),
    ))?;
    drop(tx);
    run(
        rx,
        |_, _| panic!(),
        |_, _| panic!("Não deve carregar o modelo"),
    );
    Ok(())
}

#[test]
fn optional_preview_failure_never_consumes_the_final_result() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    tx.send(Request::BeginPreview(10, "fala".into()))?;
    tx.send(Request::Cancel)?;
    tx.send(Request::BeginPreview(11, "fala".into()))?;
    tx.send(Request::Finish(vec![0.15; RATE]))?;
    drop(tx);
    let delivered = RefCell::new(Vec::new());
    let starts = std::cell::Cell::new(0);
    run(
        rx,
        |id, result| delivered.borrow_mut().push((id, result.is_err())),
        |_, _| {
            starts.set(starts.get() + 1);
            anyhow::bail!("Sem memória para a prévia")
        },
    );
    assert_eq!(delivered.into_inner(), [(11, true)]);
    assert_eq!(starts.get(), 3);
    Ok(())
}

#[test]
fn timeout_counts_from_last_use_and_zero_keeps_the_model_loaded() {
    assert_eq!(idle_timeout(0, Duration::from_secs(9000)), None);
    for minutes in [1, 5, 15, 30] {
        assert_eq!(
            idle_timeout(minutes, Duration::from_secs(12)),
            Some(Duration::from_secs(u64::from(minutes) * 60 - 12))
        );
    }
    assert_eq!(
        idle_timeout(1, Duration::from_secs(61)),
        Some(Duration::ZERO)
    );
    assert_eq!(
        idle_timeout(99, Duration::ZERO),
        Some(Duration::from_secs(300))
    );
}

#[test]
fn comparison_does_not_change_preferences_or_deliver_dictation() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let (reply, comparison) = mpsc::channel();
    tx.send(Request::Configure(speech(MODELS[1]), 0))?;
    tx.send(Request::Compare(
        speech(MODELS[0]),
        vec![0.2; RATE],
        String::new(),
        reply,
        Arc::default(),
    ))?;
    tx.send(Request::Begin(7))?;
    drop(tx);
    let starts = RefCell::new(Vec::new());
    let delivered = RefCell::new(Vec::new());
    run(
        rx,
        |id, _| delivered.borrow_mut().push(id),
        |(model, _), _| {
            starts.borrow_mut().push(model);
            anyhow::bail!("Sem modelo")
        },
    );
    assert!(comparison.try_recv()?.is_err());
    assert_eq!(starts.into_inner(), [MODELS[0], MODELS[1]]);
    assert_eq!(delivered.into_inner(), [7]);
    Ok(())
}

#[test]
#[ignore = "Requer o motor e a voz artificial de scripts/bench.ps1"]
fn switching_and_comparing_wait_for_the_current_recording() -> Result<()> {
    let audio = hound::WavReader::open(data_dir()?.join("bench/pt.wav"))?
        .samples::<i16>()
        .map(|s| s.map(|v| v as f32 / 32768.))
        .collect::<Result<Vec<_>, _>>()?;
    let (tx, rx) = mpsc::channel();
    let (reply, comparison) = mpsc::channel();
    tx.send(Request::Begin(1))?;
    tx.send(Request::Configure(speech(MODELS[0]), 1))?;
    tx.send(Request::Compare(
        speech(DEFAULT),
        audio.clone(),
        String::new(),
        reply.clone(),
        Arc::default(),
    ))?;
    tx.send(Request::Finish(audio.clone()))?;
    tx.send(Request::Compare(
        speech(DEFAULT),
        audio,
        "equipe".into(),
        reply,
        Arc::default(),
    ))?;
    tx.send(Request::Begin(2))?;
    tx.send(Request::Cancel)?;
    drop(tx);
    let starts = RefCell::new(Vec::new());
    let (tx, result) = mpsc::channel();
    run(
        rx,
        |id, text| tx.send((id, text)).unwrap(),
        |(model, _), _| {
            starts.borrow_mut().push(model);
            if model == MODELS[0] {
                anyhow::bail!("Modelo de teste ausente");
            }
            Engine::start_for(model)
        },
    );
    assert_eq!(starts.into_inner(), [DEFAULT, DEFAULT, MODELS[0]]);
    assert!(comparison.try_recv()?.is_err());
    assert!(comparison.try_recv()??.contains("equipe"));
    let (id, text) = result.try_recv()?;
    assert_eq!(id, 1);
    assert!(text?.contains("equipe"));
    let (id, text) = result.try_recv()?;
    assert_eq!(id, 2);
    assert!(text.is_err());
    assert!(result.try_recv().is_err());
    Ok(())
}

#[test]
#[ignore = "Requer os motores e a voz artificial de scripts/bench.ps1"]
fn installed_engines_receive_the_chosen_language() -> Result<()> {
    let audio = hound::WavReader::open(data_dir()?.join("bench/pt.wav"))?
        .samples::<i16>()
        .map(|s| s.map(|v| v as f32 / 32768.))
        .collect::<Result<Vec<_>, _>>()?;
    for tag in ["auto", "pt-PT"] {
        let language = Language::from_tag(tag).unwrap();
        let text = Engine::load((DEFAULT, language), None)?.transcribe(&audio)?;
        assert!(text.contains("equipe"));
        if cfg!(windows) {
            let flag = Arc::default();
            let start = |flag: &Arc<AtomicBool>| nemotron::load(language, flag);
            let text = nemotron::batch(&mut None, start, &audio, &flag)?;
            assert!(text.contains("equipe"));
        }
    }
    Ok(())
}
