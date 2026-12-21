use super::*;
use crate::{
    chat::Answer,
    cloud::Provider,
    history::{History, meetings::Channel},
    recordings,
    settings::Settings,
};
use anyhow::Result;
use std::path::Path;

fn password() -> Zeroizing<String> {
    Zeroizing::new("Frase sintética de teste".to_owned())
}

fn create(db: &mut History, file: &Path, audio: bool) -> Result<()> {
    let task = Task::Create {
        path: file.to_owned(),
        password: password(),
        audio,
    };
    assert!(matches!(
        db.backup(task, file.parent().unwrap())?,
        Outcome::Created(_)
    ));
    Ok(())
}

fn preview(db: &mut History, file: &Path) -> Result<Box<Preview>> {
    let task = Task::Preview {
        path: file.to_owned(),
        password: password(),
    };
    let Outcome::Preview(view) = db.backup(task, file.parent().unwrap())? else {
        panic!("Faltou a prévia")
    };
    Ok(view)
}

#[test]
fn portable_profile_roundtrip_with_recovery_after_reopening() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let file = root.join("vínculos.rwb");
    let mut src = History::open(&root.join("a.sqlite"))?;
    let settings = Settings::read(&src.0)?;
    Settings {
        dark: false,
        hold: true,
        retention: 5,
        provider: Some(Provider::Groq),
        ..settings
    }
    .write(&src.0)?;
    let wav = recordings::encode(&[0.5; 16])?;
    src.save_with_audio("um dois", "Um, dois.", 1000, Some((&wav, 5)))?;
    src.save("três", 500)?;
    src.delete(2)?;
    let folder = src.add_folder(None, "Observatório")?;
    let note = src.create_note(Some(folder), "Observar o cometa Boreal")?;
    let sources = src.chat_sources("Boreal", Default::default())?;
    assert_eq!(sources.len(), 1);
    let chat = src.save_turn(
        None,
        "Qual cometa?",
        &Answer {
            text: "Boreal".into(),
            sources,
        },
    )?;
    src.archive_chat(chat, true)?;
    src.add_words("Boreal")?;
    let call = src.begin_meeting("Céu", Some(folder), 5)?;
    src.meeting_chunk(call, 5, 0, Channel::Pc, "Noite de observação", &[0.2; 16])?;
    src.end_meeting(call, 5, false)?;
    src.speakers(call, &["Lua".into()])?;
    src.put_template("Astros", "Resuma o que foi observado.")?;
    src.save_minutes(call, "Astros", "## Tarefas\n- [x] Ver o cometa")?;
    src.answer(call, "Quando?", "À noite", &[0])?;
    create(&mut src, &file, false)?;
    let dest = root.join("b.sqlite");
    let mut db = History::open(&dest)?;
    db.save_with_audio("destino", "destino", 1000, Some((&wav, 3)))?;
    let view = preview(&mut db, &file)?;
    assert_eq!(
        view.incoming,
        Counts {
            words: 3,
            dictations: 1,
            notes: 1,
            chats: 1,
            meetings: 1,
            rules: 1,
            recordings: 0
        }
    );
    assert_eq!((view.current.words, view.current.recordings), (1, 1));
    assert_eq!(db.recent()?[0].text, "destino");
    let Outcome::Restored(safety) = db.backup(Task::Restore(view), root)? else {
        panic!()
    };
    assert!(safety.starts_with(root.join("backups")));
    drop(db);
    let mut db = History::open(&dest)?;
    assert_eq!(db.recent()?[0].original.as_deref(), Some("um dois"));
    assert!(!db.recent()?[0].has_audio);
    assert_eq!(db.totals()?, src.totals()?);
    assert_eq!(db.note(note.id)?.folder, Some(folder));
    assert_eq!(db.chats("", true)?.len(), 1);
    assert!(!db.turns(chat)?[0].missing);
    assert!(db.meeting_clips(call)?.is_empty());
    assert_eq!(db.insight(call)?.labels, ["Lua"]);
    assert_eq!(db.questions(call)?[0].sources, [0]);
    assert!(db.insight(call)?.summary.contains("[x]"));
    assert_eq!(db.templates()?, src.templates()?);
    assert_eq!(
        Settings::read(&db.0)?,
        Settings {
            dark: false,
            hold: true,
            ..Settings::default()
        }
    );
    let undo = preview(&mut db, &safety)?;
    db.backup(Task::Restore(undo), root)?;
    assert_eq!(db.recent()?[0].text, "destino");
    assert_eq!(db.recording(1)?, wav);
    assert!(db.notes("")?.is_empty());
    assert_eq!(Settings::read(&db.0)?, Settings::default());
    Ok(())
}

#[test]
fn changed_archive_destination_or_failed_safety_never_replace_data() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let file = root.join("a.rwb");
    let mut src = History::open(":memory:".as_ref())?;
    src.save("azul", 1000)?;
    create(&mut src, &file, true)?;
    let mut dst = History::open(":memory:".as_ref())?;
    dst.save("branco", 1000)?;
    let view = preview(&mut dst, &file)?;
    dst.save("verde", 1000)?;
    assert!(dst.backup(Task::Restore(view), root).is_err());
    let view = preview(&mut dst, &file)?;
    assert!(dst.backup(Task::Restore(view), &file).is_err());
    let view = preview(&mut dst, &file)?;
    let second = root.join("second.rwb");
    src.delete(1)?;
    src.save("vermelho", 1000)?;
    create(&mut src, &second, true)?;
    std::fs::copy(&second, &file)?;
    assert!(dst.backup(Task::Restore(view), root).is_err());
    assert_eq!(dst.totals()?.dictations, 2);
    assert_eq!(dst.recent()?[1].text, "branco");
    assert_eq!(dst.recent()?[0].text, "verde");
    Ok(())
}

#[test]
fn rollback_preserves_destination_on_late_failure() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let file = root.join("antes.rwb");
    let mut dst = History::open(":memory:".as_ref())?;
    dst.save("antigo", 100)?;
    create(&mut dst, &file, false)?;
    dst.save("novo", 300)?;
    dst.0.execute_batch(
        "CREATE TRIGGER fail BEFORE INSERT ON settings BEGIN SELECT RAISE(ABORT,'falha'); END",
    )?;
    let view = preview(&mut dst, &file)?;
    let Some(error) = dst.backup(Task::Restore(view), root).err() else {
        panic!()
    };
    assert!(error.to_string().contains("Antes-de-restaurar-"));
    assert_eq!(dst.recent()?[0].text, "novo");
    assert_eq!(dst.totals()?.dictations, 2);
    Ok(())
}

#[test]
fn editor_changes_after_preview_require_a_new_confirmation() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("notas.sqlite");
    let file = dir.path().join("notas.rwb");
    let mut db = History::open(&path)?;
    create(&mut db, &file, false)?;
    let view = preview(&mut db, &file)?;
    History::open(&path)?.create_note(None, "Alteração entre janelas")?;
    assert!(db.backup(Task::Restore(view), dir.path()).is_err());
    assert_eq!(db.notes("")?.len(), 1);
    assert!(!dir.path().join("backups").exists());
    Ok(())
}
