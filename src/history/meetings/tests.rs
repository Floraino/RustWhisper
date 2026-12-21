use super::*;

#[test]
fn a_meeting_survives_interruption_separately_from_dictations() -> Result<()> {
    let mut db = History::open(Path::new(":memory:"))?;
    let id = db.begin_meeting("Estudo da lagoa", None, 0)?;
    db.meeting_chunk(
        id,
        652,
        646,
        Channel::Pc,
        "Observar as garças.",
        &[0.3; 1600],
    )?;
    let mut note = db.note(id)?;
    assert_eq!(note.transcript, "[00:10:46] PC · Observar as garças.");
    note.body = "Notas manuais".into();
    db.save_note(&note)?;
    db.recover_meetings()?;
    let row = db.meetings()?.remove(0);
    assert_eq!(row.status, Status::Interrupted);
    assert_eq!(row.seconds, 652);
    assert_eq!(row.title, "Estudo da lagoa");
    assert!(db.meeting_clips(id)?.is_empty());
    assert!(
        db.meeting_chunk(id, 654, 652, Channel::Mic, "Falha", &[])
            .is_err()
    );
    assert_eq!(db.note(id)?.body, "Notas manuais");
    assert_eq!(db.notes("garcas")?.len(), 1);
    assert!(db.recent()?.is_empty());
    assert_eq!(db.totals()?.words, 0);
    Ok(())
}

#[test]
fn audio_requires_opt_in_and_expires_without_losing_text() -> Result<()> {
    let mut db = History::open(Path::new(":memory:"))?;
    assert!(db.begin_meeting(" ", None, 30).is_err());
    assert!(db.begin_meeting("teste", None, 91).is_err());
    let id = db.begin_meeting("Projeto", None, 30)?;
    assert!(
        db.meeting_chunk(id, 2, 0, Channel::Mic, "Falha", &[f32::NAN])
            .is_err()
    );
    assert!(db.note(id)?.transcript.is_empty());
    db.meeting_chunk(id, 3, 0, Channel::Mic, "Teste", &[0.4; 16000])?;
    let clip = db.meeting_clips(id)?.remove(0);
    recordings::validate(&db.meeting_audio(clip.id)?)?;
    db.end_meeting(id, 4, false)?;
    assert_eq!(db.meetings()?[0].status, Status::Completed);
    assert!(db.end_meeting(id, 5, false).is_err());
    db.0.execute("UPDATE meeting_clips SET expires=0", [])?;
    assert!(db.meeting_audio(clip.id).is_err());
    assert_eq!(db.expire_meeting_audio()?, 1);
    assert!(db.note(id)?.transcript.contains("Teste"));
    Ok(())
}

#[test]
fn deleting_audio_is_distinct_from_deleting_the_note() -> Result<()> {
    let mut db = History::open(Path::new(":memory:"))?;
    for audio_only in [true, false] {
        let id = db.begin_meeting("Aula", None, 30)?;
        db.meeting_chunk(id, 2, 0, Channel::Pc, "Tópico", &[0.1; 16000])?;
        assert!(db.delete_note(id).is_err());
        db.end_meeting(id, 2, false)?;
        if audio_only {
            db.clear_meeting_audio(id)?;
            assert!(db.note(id)?.transcript.contains("Tópico"));
        } else {
            db.delete_note(id)?;
        }
        assert!(db.meeting_clips(id)?.is_empty());
    }
    Ok(())
}
