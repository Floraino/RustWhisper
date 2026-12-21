use super::*;

#[test]
fn folder_integrity_and_invalid_edits_protect_the_original() -> Result<()> {
    let h = History::open(Path::new(":memory:"))?;
    let parent = h.add_folder(None, "Projeto")?;
    let sub = h.add_folder(Some(parent), "Ideias")?;
    assert!(h.add_folder(Some(sub), "Não cabe").is_err());
    assert!(h.add_folder(None, " Projeto ").is_err());
    assert!(h.add_folder(None, " ").is_err());
    h.rename_folder(sub, "Rascunhos")?;
    assert_eq!(h.folders()?[1].name, "Rascunhos");
    let mut n = h.create_note(Some(sub), "Anotação de teste")?;
    n.title = "Revisão".into();
    h.save_note(&n)?;
    n.body.push('\0');
    assert!(h.save_note(&n).is_err());
    assert_eq!(h.note(n.id)?.body, "Anotação de teste");
    assert!(h.delete_folder(sub).is_err());
    assert!(h.delete_folder(parent).is_err());
    n.body.pop();
    n.folder = None;
    h.save_note(&n)?;
    h.delete_folder(sub)?;
    h.delete_folder(parent)?;
    assert!(h.folders()?.is_empty());
    h.delete_note(n.id)?;
    assert!(h.save_note(&n).is_err());
    assert!(h.notes("")?.is_empty());
    Ok(())
}

#[test]
fn notes_preserve_history_and_suggestions_are_separate_on_reopen() -> Result<()> {
    let path = std::env::temp_dir().join(format!("rw-note-{}.sqlite", std::process::id()));
    std::fs::File::create_new(&path)?;
    let mut h = History::open(&path)?;
    h.save("Café e ações", 2500)?;
    let before = h.totals()?;
    let mut n = h.create_note(None, &h.recent()?[0].text)?;
    n.title = "Reunião".into();
    n.suggestion = "Decisões".into();
    h.save_note(&n)?;
    drop(h);
    let h = History::open(&path)?;
    for term in ["REUNIAO", "cafe", "decisoes"] {
        assert_eq!(h.notes(term)?[0].id, n.id);
    }
    assert_eq!(h.note(n.id)?.body, "Café e ações");
    assert_eq!(h.totals()?, before);
    h.delete_note(n.id)?;
    assert_eq!(h.recent()?[0].text, "Café e ações");
    drop(h);
    std::fs::remove_file(path)?;
    Ok(())
}
