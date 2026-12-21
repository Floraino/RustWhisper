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

#[test]
fn media_note_preserves_timestamps_and_is_searchable_without_adding_a_dictation() -> Result<()> {
    use crate::chat::{Filter, Origin, Scope};

    let mut h = History::open(Path::new(":memory:"))?;
    h.save("Ditado sintético", 1500)?;
    let before = h.totals()?;
    let folder = h.add_folder(None, "Importados")?;
    let body = "[00:00:00] Abertura.\n\n[00:00:20] Café e astronomia.";
    let saved = h.create_media_note(Some(folder), "Gravação de teste", body)?;
    let note = h.note(saved.id)?;
    assert_eq!(saved.created, note.created);
    assert_eq!(note.folder, Some(folder));
    assert_eq!(note.title, "Gravação de teste");
    assert_eq!(note.body, body);
    assert!(note.transcript.is_empty());
    assert_eq!(h.notes("CAFE")?[0].id, note.id);
    let sources = h.chat_sources(
        "O que consta sobre astronomia?",
        Filter {
            scope: Scope::Folder(folder),
            ..Filter::default()
        },
    )?;
    assert_eq!(sources.len(), 1);
    assert_eq!(sources[0].origin, Origin::Note(note.id));
    assert!(sources[0].excerpt.contains("[00:00:20] Café"));
    assert_eq!(h.totals()?, before);
    assert_eq!(h.recent()?.len(), 1);
    Ok(())
}

#[test]
fn invalid_media_never_leaves_a_new_or_partial_note() -> Result<()> {
    let h = History::open(Path::new(":memory:"))?;
    let original = h.create_note(None, "Rascunho de teste")?;
    let removed = h.add_folder(None, "Pasta removida")?;
    h.delete_folder(removed)?;

    for (title, body) in [
        ("  ", "Teste"),
        ("Gravação\ninválida", "Teste"),
        (&"é".repeat(1025), "Teste"),
        ("Gravação", " \n "),
        ("Gravação", "Texto\0inválido"),
        ("Gravação", &"x".repeat(2 * 1024 * 1024 + 1)),
    ] {
        assert!(h.create_media_note(None, title, body).is_err());
    }
    let missing_folder = h
        .create_media_note(Some(removed), "Gravação", "Teste")
        .err()
        .expect("A pasta já foi excluída");
    assert_eq!(
        missing_folder.to_string(),
        "A pasta escolhida não existe mais."
    );
    assert_eq!(h.notes("")?.len(), 1);
    assert_eq!(h.note(original.id)?.body, original.body);
    Ok(())
}
