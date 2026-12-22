use super::*;
use crate::engine::{RATE, Request, run_with};
use std::{cell::RefCell, rc::Rc, sync::mpsc};

type Calls = Rc<RefCell<Vec<(&'static str, usize)>>>;

struct Fake {
    calls: Calls,
    fail_feed: bool,
}

impl Port for Fake {
    fn request(&mut self, operation: Operation<'_>, _: &Arc<AtomicBool>) -> Result<String> {
        use Operation::*;
        let (kind, len, text) = match operation {
            Begin => ("begin", 0, ""),
            Feed(pcm) => ("feed", pcm.len(), "Prévia"),
            Finish(pcm) => ("finish", pcm.len(), "Final"),
            Batch(pcm) => ("batch", pcm.len(), "Final recuperado"),
        };
        self.calls.borrow_mut().push((kind, len));
        ensure!(!(self.fail_feed && kind == "feed"), "Prévia indisponível");
        Ok(text.into())
    }
}

fn start_fake(calls: &Calls, fail_feed: bool) -> Fake {
    calls.borrow_mut().push(("open", 0));
    Fake {
        calls: calls.clone(),
        fail_feed,
    }
}

#[test]
fn feeds_only_the_active_session_and_finalizes_only_the_remaining_audio() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let (result, delivered) = mpsc::channel();
    let (reply, previews) = mpsc::channel();
    let (comparison, compared) = mpsc::channel();
    let calls = Calls::default();
    let flag = Arc::new(AtomicBool::new(false));
    tx.send(Request::BeginNemotron(7, flag.clone()))?;
    tx.send(Request::FeedNemotron(6, vec![0.1; RATE], reply.clone()))?;
    tx.send(Request::FeedNemotron(7, vec![0.1; RATE], reply))?;
    tx.send(Request::CompareNemotron(vec![0.2; RATE], comparison, flag))?;
    tx.send(Request::Finish(vec![0.1; RATE + 1]))?;
    drop(tx);
    run_with(
        rx,
        |id, text| result.send((id, text)).unwrap(),
        |_, _| panic!("O Whisper não deve abrir para o Nemotron."),
        |_, _| Ok(start_fake(&calls, false)),
    );
    assert_eq!(previews.try_recv()?, (6, String::new()));
    assert_eq!(previews.try_recv()?, (7, "Prévia".into()));
    assert!(compared.try_recv()?.is_err());
    let (id, text) = delivered.try_recv()?;
    assert_eq!((id, text?), (7, "Final".into()));
    assert_eq!(
        *calls.borrow(),
        [("open", 0), ("begin", 0), ("feed", RATE), ("finish", 1)]
    );
    Ok(())
}

#[test]
fn preview_error_recovers_full_speech_with_the_same_model() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let (result, delivered) = mpsc::channel();
    let (reply, previews) = mpsc::channel();
    let calls = Calls::default();
    tx.send(Request::BeginNemotron(7, Arc::new(AtomicBool::new(false))))?;
    tx.send(Request::FeedNemotron(7, vec![0.1; RATE], reply))?;
    tx.send(Request::Finish(vec![0.1; RATE * 2]))?;
    drop(tx);
    run_with(
        rx,
        |id, text| result.send((id, text)).unwrap(),
        |_, _| panic!("Não deve tentar o Whisper."),
        |_, _| Ok(start_fake(&calls, true)),
    );
    assert_eq!(previews.try_recv()?, (7, String::new()));
    let (id, text) = delivered.try_recv()?;
    assert_eq!((id, text?), (7, "Final recuperado".into()));
    assert_eq!(
        *calls.borrow(),
        [
            ("open", 0),
            ("begin", 0),
            ("feed", RATE),
            ("open", 0),
            ("batch", RATE * 2)
        ]
    );
    Ok(())
}

#[test]
fn cancel_discards_pending_audio_before_reusing_the_model() -> Result<()> {
    let (tx, rx) = mpsc::channel();
    let (result, delivered) = mpsc::channel();
    let (reply, previews) = mpsc::channel();
    let (comparison, compared) = mpsc::channel();
    let calls = Calls::default();
    tx.send(Request::BeginNemotron(7, Arc::new(AtomicBool::new(true))))?;
    tx.send(Request::FeedNemotron(7, vec![0.1; RATE], reply))?;
    tx.send(Request::Cancel)?;
    tx.send(Request::Finish(vec![0.1; RATE]))?;
    tx.send(Request::CompareNemotron(
        vec![0.1; RATE],
        comparison,
        Arc::new(AtomicBool::new(false)),
    ))?;
    drop(tx);
    run_with(
        rx,
        |id, text| result.send((id, text)).unwrap(),
        |_, _| panic!("Não deve tentar o Whisper."),
        |_, _| Ok(start_fake(&calls, false)),
    );
    assert_eq!(previews.try_recv()?, (7, String::new()));
    assert!(delivered.try_recv().is_err());
    assert_eq!(compared.try_recv()??, "Final recuperado");
    assert_eq!(*calls.borrow(), [("open", 0), ("batch", RATE)]);
    Ok(())
}

#[test]
fn only_empty_ack_or_bounded_valid_utf8_can_be_read() -> Result<()> {
    assert_eq!(read_reply(&[0, 0, 0, 0][..])?, "");
    assert_eq!(read_reply(&[2, 0, 0, 0, b'O', b'i'][..])?, "Oi");
    assert!(read_reply(&[255, 255, 255, 255][..]).is_err());
    assert!(read_reply(&[2, 0, 0, 0, b'O'][..]).is_err());
    assert!(read_reply(&[1, 0, 0, 0, 255][..]).is_err());
    Ok(())
}

#[cfg(windows)]
#[test]
#[ignore = "Requer Nemotron, Whisper Turbo e a voz sintética do ensaio da fase 16"]
fn windows_live_preview_cancel_and_comparison_use_real_engines() -> Result<()> {
    use crate::engine::{data_dir, listen};
    use crate::models::DEFAULT;
    use std::time::Duration;

    let audio = hound::WavReader::open(data_dir()?.join("nemotron-bench/corpus/pt-01.wav"))?
        .samples::<i16>()
        .map(|value| value.map(|n| f32::from(n) / 32768.0))
        .collect::<Result<Vec<_>, _>>()?;
    let (tx, rx) = mpsc::channel();
    let (done, texts) = mpsc::channel();
    let (reply, previews) = mpsc::channel();
    let wait = Duration::from_secs(150);
    let worker = std::thread::spawn(move || {
        listen(rx, |id, text| {
            let _ = done.send((id, text));
        })
    });
    let flag = || Arc::new(AtomicBool::new(false));
    let first = audio[..RATE * 112 / 100].to_vec();

    let canceled = flag();
    tx.send(Request::BeginNemotron(1, canceled.clone()))?;
    tx.send(Request::FeedNemotron(1, first.clone(), reply.clone()))?;
    let (id, preview) = previews.recv_timeout(wait)?;
    assert_eq!(id, 1);
    assert!(!preview.is_empty());
    assert!(texts.try_recv().is_err());
    canceled.store(true, Ordering::Relaxed);
    tx.send(Request::Cancel)?;
    tx.send(Request::Finish(audio.clone()))?;

    tx.send(Request::BeginNemotron(2, flag()))?;
    tx.send(Request::FeedNemotron(2, first, reply))?;
    assert_eq!(previews.recv_timeout(wait)?, (2, preview));
    tx.send(Request::Finish(audio.clone()))?;
    let (id, live) = texts.recv_timeout(wait)?;
    assert_eq!(id, 2);

    let (result, compared) = mpsc::channel();
    tx.send(Request::CompareNemotron(
        audio.clone(),
        result.clone(),
        flag(),
    ))?;
    let nemotron = compared.recv_timeout(wait)??;
    tx.send(Request::Compare(
        (DEFAULT, Language::default()),
        audio,
        String::new(),
        result,
        flag(),
    ))?;
    let whisper = compared.recv_timeout(wait)??;
    for text in [live?, nemotron, whisper] {
        assert!(text.to_lowercase().contains("equipe"));
    }
    assert!(texts.try_recv().is_err());
    drop(tx);
    assert!(worker.join().is_ok());
    Ok(())
}
