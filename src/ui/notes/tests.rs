use super::*;

#[test]
fn deleting_a_note_waits_for_its_own_upload_to_stop() -> Result<()> {
    for chats in [false, true] {
        let mut b = book();
        b.create("Primeiro");
        let id = b.id().unwrap();
        b.remove_chats = chats;
        let (_tx, output) = mpsc::channel();
        b.job = Some(Job {
            id,
            _cancel: Cancel::default(),
            output,
        });
        assert!(b.delete_confirmed(id).is_err());
        assert_eq!(b.db.as_ref().unwrap().note(id)?.body, "Primeiro");
        b.job = None;
        assert!(b.delete_confirmed(id).is_ok());
        assert!(b.db.as_ref().unwrap().note(id).is_err());
    }
    Ok(())
}

#[test]
fn note_preview_is_single_use_and_bound_to_the_saved_text_and_route() -> anyhow::Result<()> {
    let mut b = book();
    b.create("Texto de teste");
    let route = Route::RouterFree;
    let action = ai::Action::Improve;
    assert!(b.confirm(Some(route)).is_err());
    b.preview(action, route)?;
    assert!(b.job.is_none());
    assert!(b.confirm(Some(Route::GroqFree)).is_err());
    assert!(b.confirm(Some(route)).is_err());
    b.preview(action, route)?;
    b.current.as_mut().unwrap().body = "Texto diferente".into();
    assert!(b.confirm(Some(route)).is_err());
    b.changed();
    b.preview(action, route)?;
    let mut saved = b.db.as_ref().unwrap().note(b.id().unwrap())?;
    saved.body = "Outra versão".into();
    b.db.as_ref().unwrap().save_note(&saved)?;
    assert!(b.confirm(Some(route)).is_err());
    b.select(saved.id);
    b.preview(action, route)?;
    let grant = b.confirm(Some(route))?;
    assert_eq!(grant.messages[0][1]["content"], "Outra versão");
    assert!(b.confirm(Some(route)).is_err());
    Ok(())
}

fn book() -> Notebook {
    Notebook {
        db: Some(History::open(std::path::Path::new(":memory:")).unwrap()),
        ..Default::default()
    }
}

#[test]
fn saving_failure_keeps_draft_and_blocks_switch() {
    let mut b = book();
    b.create("Um");
    let first = b.id().unwrap();
    b.create("Dois");
    b.current.as_mut().unwrap().body.push('\0');
    b.changed();
    b.select(first);
    assert_ne!(b.id(), Some(first));
    assert!(b.dirty.is_some());
    assert!(b.error.is_some());
    assert!(b.current.as_ref().unwrap().body.ends_with('\0'));
    b.current.as_mut().unwrap().body.pop();
    b.select(first);
    assert_eq!(b.id(), Some(first));
    assert!(b.dirty.is_none());
}

#[test]
fn late_ai_or_dictation_cannot_edit_another_note() {
    let mut b = book();
    let ctx = egui::Context::default();
    b.create("Primeiro texto");
    let first = b.id().unwrap();
    b.create("Segundo");
    assert!(!b.insert(&ctx, first, "Voz"));
    assert!(!b.suggested(first, "Primeiro texto", "Resumo".into()));
    let id = b.id().unwrap();
    assert!(!b.suggested(id, "Versão anterior", "Resumo".into()));
    assert!(b.suggested(id, "Segundo", "Sugestão".into()));
    assert_eq!(b.current.as_ref().unwrap().body, "Segundo");
    assert_eq!(
        b.db.as_ref().unwrap().note(id).unwrap().suggestion,
        "Sugestão"
    );
    assert!(b.insert(&ctx, id, "Teste de voz"));
    assert!(
        b.db.as_ref()
            .unwrap()
            .note(id)
            .unwrap()
            .body
            .contains("Teste de voz")
    );
}

#[test]
fn a_late_suggestion_never_replaces_a_newer_saved_body() -> anyhow::Result<()> {
    let mut b = book();
    b.create("Primeiro");
    let id = b.id().unwrap();
    let mut saved = b.db.as_ref().unwrap().note(id)?;
    saved.body = "Segundo".into();
    b.db.as_ref().unwrap().save_note(&saved)?;
    assert!(!b.suggested(id, "Primeiro", "Sugestão atrasada".into()));
    assert_eq!(b.db.as_ref().unwrap().note(id)?.body, "Segundo");
    Ok(())
}

#[test]
fn failed_ai_does_not_disable_autosave() {
    let mut b = book();
    b.create("Antes");
    let id = b.id().unwrap();
    b.current.as_mut().unwrap().body = "Depois".into();
    b.changed();
    let (tx, output) = mpsc::channel();
    b.job = Some(Job {
        id,
        _cancel: Cancel::default(),
        output,
    });
    tx.send(("Antes".into(), Err(anyhow::anyhow!("Erro de teste"))))
        .unwrap();
    let ctx = egui::Context::default();
    b.poll(&ctx);
    b.dirty = Some(Instant::now() - Duration::from_secs(1));
    b.poll(&ctx);
    assert_eq!(b.db.as_ref().unwrap().note(id).unwrap().body, "Depois");
}

#[test]
fn pending_move_protects_the_destination_folder() {
    let mut b = book();
    b.create("Teste");
    let folder = b.db.as_ref().unwrap().add_folder(None, "Arquivo").unwrap();
    b.current.as_mut().unwrap().folder = Some(folder);
    b.changed();
    assert!(b.save());
    assert!(b.db.as_ref().unwrap().delete_folder(folder).is_err());
    assert_eq!(
        b.db.as_ref().unwrap().note(b.id().unwrap()).unwrap().folder,
        Some(folder)
    );
}

#[test]
fn flush_saves_a_pending_edit() {
    let mut b = book();
    b.create("Antes");
    let id = b.id().unwrap();
    b.current.as_mut().unwrap().body = "Depois".into();
    b.changed();
    assert!(b.save());
    assert_eq!(b.db.as_ref().unwrap().note(id).unwrap().body, "Depois");
}
