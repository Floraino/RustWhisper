use super::*;
use crate::history::meetings::Channel;

fn sample(db: &mut History) -> Result<i64> {
    let id = db.begin_meeting("Observatório", None, 0)?;
    for (at, phrase) in [(0, "Como está o céu?"), (4, "Sem nuvens."), (9, "Ótimo.")] {
        db.meeting_chunk(id, at + 3, at, Channel::Pc, phrase, &[])?;
    }
    db.end_meeting(id, 12, false)?;
    Ok(id)
}

#[test]
fn labels_are_per_meeting_and_leave_original_speech_untouched() -> Result<()> {
    let mut db = History::open(Path::new(":memory:"))?;
    let a = sample(&mut db)?;
    let b = sample(&mut db)?;
    let raw = db.note(a)?.transcript;
    assert!(db.speakers(a, &["A".into()]).is_err());
    db.speakers(a, &["A".into(), "B".into(), "A".into()])?;
    let rec = db.insight(a)?;
    assert!(rec.relabel(0, "A\nD", false).is_err());
    db.speakers(a, &rec.relabel(0, "Lua", true)?)?;
    assert_eq!(db.insight(a)?.labels, ["Lua", "B", "Lua"]);
    db.speakers(a, &db.insight(a)?.relabel(2, "B", false)?)?;
    let rec = db.insight(a)?;
    assert!(rec.transcript().ends_with("[00:00:09] B · Ótimo."));
    db.speakers(a, &rec.relabel(1, "Lua", true)?)?;
    assert_eq!(db.insight(a)?.labels, ["Lua", "Lua", "Lua"]);
    assert_eq!(db.note(a)?.transcript, raw);
    assert_eq!(db.insight(b)?.transcript(), raw);
    db.delete_note(a)?;
    assert!(db.insight(a).is_err());
    Ok(())
}

#[test]
fn summary_tasks_and_chat_belong_to_one_meeting() -> Result<()> {
    let mut db = History::open(Path::new(":memory:"))?;
    let id = sample(&mut db)?;
    let b = sample(&mut db)?;
    let original = db.note(id)?;
    assert!(db.save_minutes(id, "Geral", "\0").is_err());
    db.save_minutes(id, "Geral", "## Tarefas\n- [ ] Ver Marte")?;
    assert!(db.toggle_task(id, 0).is_err());
    db.toggle_task(id, 1)?;
    assert_eq!(db.insight(id)?.summary, "## Tarefas\n- [x] Ver Marte");
    assert_eq!(db.note(id)?.body, original.body);
    db.toggle_task(id, 1)?;
    assert!(!db.insight(id)?.stale);
    db.speakers(id, &db.insight(id)?.relabel(0, "Lua", false)?)?;
    assert!(db.insight(id)?.stale);
    assert!(db.insight(b)?.summary.is_empty());
    assert!(db.answer(id, "Céu?", "Limpo", &[9]).is_err());
    assert!(db.answer(id, "Céu?", "Limpo", &[1, 1]).is_err());
    assert!(db.answer(id, "Céu?", "Limpo", &[]).is_err());
    db.answer(id, "Céu?", "Limpo", &[1])?;
    assert_eq!(db.questions(id)?[0].sources, [1]);
    assert!(db.questions(b)?.is_empty());
    db.delete_note(id)?;
    assert!(db.questions(id)?.is_empty());
    Ok(())
}

#[test]
fn custom_templates_are_local_and_cannot_replace_a_builtin() -> Result<()> {
    let db = History::open(Path::new(":memory:"))?;
    for bad in ["Geral", "geral", "Diaria", "\n", ""] {
        assert!(db.put_template(bad, "Prazos").is_err());
    }
    assert!(db.put_template("Roteiro", "").is_err());
    assert!(db.put_template("Roteiro", &"a".repeat(2049)).is_err());
    db.put_template("Roteiro", "Cenas")?;
    db.put_template("Roteiro", "Cenas e prazos")?;
    assert_eq!(
        db.templates()?,
        vec![("Roteiro".to_owned(), "Cenas e prazos".to_owned())]
    );
    db.delete_template("Roteiro")?;
    assert!(db.templates()?.is_empty());
    Ok(())
}
