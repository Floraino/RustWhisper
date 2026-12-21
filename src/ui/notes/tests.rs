use super::*;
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
fn failed_ai_does_not_disable_autosave() {
    let mut b = book();
    b.create("Antes");
    let id = b.id().unwrap();
    b.current.as_mut().unwrap().body = "Depois".into();
    b.changed();
    let (tx, output) = mpsc::channel();
    b.job = Some(Job { id, output });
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
