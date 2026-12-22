use super::*;

#[test]
fn only_the_open_meetings_question_has_focus() -> Result<()> {
    let mut db = History::open(":memory:".as_ref())?;
    let id = db.begin_meeting("Bosque", None, 0)?;
    db.end_meeting(id, 3, false)?;
    let mut review = Review::default();
    review.open(&db, id)?;
    let ctx = egui::Context::default();
    let focus =
        |id: i64| ctx.memory_mut(|m| m.request_focus(egui::Id::new(("meeting-question", id))));
    focus(id + 1);
    assert!(!review.question_focused(&ctx));
    focus(id);
    assert!(review.question_focused(&ctx));
    review.leave();
    assert!(!review.question_focused(&ctx));
    Ok(())
}

#[test]
fn leaving_or_switching_meetings_cancels_cloud_before_the_next_part() -> Result<()> {
    let mut db = History::open(":memory:".as_ref())?;
    let id = db.begin_meeting("Bosque", None, 0)?;
    db.end_meeting(id, 3, false)?;
    let other = db.begin_meeting("Rio", None, 0)?;
    db.end_meeting(other, 3, false)?;
    let mut review = Review::default();
    for switch in [false, true] {
        review.open(&db, id)?;
        let cancel = Cancel::default();
        let stopped = cancel.0.clone();
        let (_tx, result) = mpsc::channel();
        review.job = Some(Job {
            id,
            state: "",
            _cancel: cancel,
            result,
        });
        if switch {
            review.open(&db, other)?;
        } else {
            review.leave();
        }
        assert!(stopped.load(std::sync::atomic::Ordering::Relaxed));
        assert!(!review.busy());
    }
    assert!(db.insight(id)?.summary.is_empty());
    Ok(())
}

#[test]
fn meeting_preview_is_single_use_and_bound_to_question_speaker_and_instructions() -> Result<()> {
    let mut db = History::open(std::path::Path::new(":memory:"))?;
    let id = db.begin_meeting("Bosque", None, 0)?;
    db.meeting_chunk(id, 2, 0, Channel::Pc, "Iniciar caminhada", &[])?;
    db.end_meeting(id, 3, false)?;
    db.put_template("Trilha", "Quem participou?")?;
    let mut review = Review::default();
    review.open(&db, id)?;
    let route = Route::RouterFree;
    review.question = "Quando começa a caminhada?".into();
    assert!(review.confirm(&db, Some(route)).is_err());
    review.preview(true, route)?;
    assert!(!review.busy());
    review.question = "Onde começa a caminhada?".into();
    assert!(review.confirm(&db, Some(route)).is_err());
    review.preview(true, route)?;
    assert!(review.confirm(&db, Some(Route::GroqFree)).is_err());
    review.preview(true, route)?;
    review.confirm(&db, Some(route))?;
    assert!(review.confirm(&db, Some(route)).is_err());
    review.template = "Trilha".into();
    review.preview(false, route)?;
    db.put_template("Trilha", "Quais eram as tarefas?")?;
    assert!(review.confirm(&db, Some(route)).is_err());
    review.preview(true, route)?;
    db.speakers(id, &["Lia".into()])?;
    assert!(review.confirm(&db, Some(route)).is_err());
    assert!(db.questions(id)?.is_empty() && db.insight(id)?.summary.is_empty());
    Ok(())
}

#[test]
fn late_summary_cannot_overwrite_changed_names() -> Result<()> {
    let mut db = History::open(std::path::Path::new(":memory:"))?;
    let id = db.begin_meeting("Bosque", None, 0)?;
    db.meeting_chunk(id, 2, 0, Channel::Pc, "Iniciar caminhada", &[])?;
    db.end_meeting(id, 3, false)?;
    let mut review = Review::default();
    review.open(&db, id)?;
    let (tx, result) = mpsc::channel();
    review.job = Some(Job {
        id,
        state: "",
        _cancel: Cancel::default(),
        result,
    });
    db.speakers(id, &["Lia".into()])?;
    tx.send((
        String::new(),
        "[00:00:00] PC · Iniciar caminhada".into(),
        Ok(Output::Summary("Geral".into(), "Antigo".into())),
    ))
    .ok()
    .unwrap();
    assert!(review.poll(&db).is_err());
    assert!(db.insight(id)?.summary.is_empty());
    assert!(!review.busy());
    Ok(())
}
