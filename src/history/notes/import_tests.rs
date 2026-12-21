use super::*;
use crate::history::openwhispr::{self as source, Batch};
fn fixture() -> Batch {
    let date = "2024-02-29 08:30:01".to_string();
    Batch {
        folders: vec![
            source::Folder {
                key: "sub".into(),
                parent: Some("p".into()),
                name: "Pautas".into(),
            },
            source::Folder {
                key: "p".into(),
                parent: None,
                name: "Pessoal".into(),
            },
        ],
        notes: vec![source::Note {
            key: "n1".into(),
            folder: Some("sub".into()),
            title: "Revisão".into(),
            body: "Rascunho".into(),
            enhanced: "Planejamento".into(),
            transcript: "Calendário".into(),
            created: date.clone(),
            updated: date.clone(),
        }],
        dictations: vec![source::Dictation {
            key: "d1".into(),
            text: "Ditado de teste.".into(),
            original: Some("ditado inicial".into()),
            created: date,
        }],
        skipped: 0,
    }
}

#[test]
fn preview_does_not_write_and_repeating_keeps_edits_dates_and_counts() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    h.save("Texto local", 1000)?;
    let before = h.totals()?;
    let local = h.add_folder(None, "Pessoal")?;
    let mut batch = fixture();
    h.filter_import(&mut batch)?;
    assert!(h.notes("")?.is_empty());
    assert_eq!(h.folders()?.len(), 1);
    h.import(&batch)?;
    let mut n = h.note(h.notes("calendario")?[0].id)?;
    assert_eq!(n.created, "29/02/2024 08:30");
    assert_eq!(n.enhanced, "Planejamento");
    assert_eq!(h.notes("planejamento")?[0].id, n.id);
    assert_eq!(h.folders()?.len(), 3);
    let sub = h
        .folders()?
        .into_iter()
        .find(|f| Some(f.id) == n.folder)
        .unwrap();
    assert!(sub.parent.is_some() && sub.parent != Some(local));
    n.body = "Editada".into();
    h.save_note(&n)?;
    h.import(&batch)?;
    let rows = h.recent()?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].text, "Texto local");
    assert_eq!(rows[1].stamp, "29/02/2024 08:30");
    assert!(!rows[1].has_audio);
    assert_eq!(h.search("inicial", 0)?.len(), 1);
    assert_eq!(h.folders()?.len(), 3);
    assert_eq!(h.notes("")?.len(), 1);
    assert_eq!(h.note(n.id)?.body, "Editada");
    assert_eq!(h.totals()?, before);
    h.delete_note(n.id)?;
    h.delete(rows[1].id)?;
    h.filter_import(&mut batch)?;
    assert!(batch.notes.is_empty() && batch.dictations.is_empty());
    assert_eq!(batch.skipped, 2);
    Ok(())
}

#[test]
fn failure_rolls_back_data_and_all_import_markers() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    let mut batch = fixture();
    batch.dictations[0].text = "\0".into();
    assert!(h.import(&batch).is_err());
    assert!(h.folders()?.is_empty());
    assert!(h.notes("")?.is_empty());
    let mut retry = fixture();
    h.filter_import(&mut retry)?;
    assert_eq!(retry.skipped, 0);
    h.import(&retry)?;
    assert_eq!(h.notes("")?.len(), 1);
    assert_eq!(h.totals()?, Totals::default());
    Ok(())
}
