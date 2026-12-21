use crate::chat::{Filter, Origin, Period, Scope, Source};
use crate::history::{History, openwhispr};
use anyhow::Result;
use std::path::Path;

#[test]
fn finds_final_dictations_by_full_portuguese_words_only() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    h.save_final("Rascunho", "Ac\u{327}a\u{303}o no café.", 1000)?;
    let entry = h.recent()?.remove(0);
    h.save("A embarcação chegou.", 1000)?;
    let all = Filter::default();
    assert_eq!(
        h.chat_sources("O que falei sobre ACAO?", all)?,
        [Source {
            revision: 0,
            origin: Origin::Dictation(entry.id),
            title: "Ditado".into(),
            stamp: entry.stamp,
            excerpt: entry.text,
        }]
    );
    assert!(h.chat_sources("rascunho", all)?.is_empty());
    assert!(
        h.chat_sources("O que falei sobre astronomia?", all)?
            .is_empty()
    );
    h.delete(entry.id)?;
    assert!(h.chat_sources("ação", all)?.is_empty());
    Ok(())
}

#[test]
fn searches_imported_columns_without_mixing_drafts_or_records() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    let date = "2024-02-29 08:00:30";
    h.import(&openwhispr::Batch {
        notes: vec![openwhispr::Note {
            key: "n".into(),
            folder: None,
            title: "Pautas".into(),
            body: "Rota pelo parque".into(),
            transcript: "Visita ao jardim".into(),
            enhanced: "Visita ao jardim botânico".into(),
            created: date.into(),
            updated: "2025-06-01 13:00:00".into(),
        }],
        dictations: vec![openwhispr::Dictation {
            key: "d".into(),
            text: "Parque fechado".into(),
            original: Some("Rascunho".into()),
            created: date.into(),
        }],
        ..Default::default()
    })?;
    let mut note = h.note(h.notes("")?[0].id)?;
    note.suggestion = "Rascunho".into();
    h.save_note(&note)?;
    let all = Filter::default();
    assert!(h.chat_sources("rascunho", all)?.is_empty());
    assert_eq!(h.chat_sources("parque", all)?.len(), 2);
    for (query, text) in [
        ("pautas", &note.body),
        ("jardim", &note.transcript),
        ("botanico", &note.enhanced),
    ] {
        assert_eq!(
            h.chat_sources(query, all)?,
            [Source {
                revision: 0,
                origin: Origin::Note(note.id),
                title: note.title.clone(),
                stamp: "29/02/2024 08:00".into(),
                excerpt: text.clone(),
            }]
        );
    }
    Ok(())
}

#[test]
fn removed_or_empty_scope_never_broadens_the_search() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    h.save("Jardim", 1000)?;
    let root = h.add_folder(None, "Lazer")?;
    let child = h.add_folder(Some(root), "Externo")?;
    let parent_note = h.create_note(Some(root), "Jardim de inverno")?;
    let sub_note = h.create_note(Some(child), "Jardim de verão")?;
    h.create_note(None, "Outro jardim")?;
    let find = |scope| {
        h.chat_sources(
            "jardim",
            Filter {
                scope,
                ..Filter::default()
            },
        )
    };
    assert_eq!(find(Scope::Folder(root))?.len(), 2);
    assert_eq!(
        find(Scope::Folder(child))?[0].origin,
        Origin::Note(sub_note.id)
    );
    assert_eq!(find(Scope::Note(parent_note.id))?.len(), 1);
    h.delete_note(sub_note.id)?;
    assert!(find(Scope::Note(sub_note.id))?.is_empty());
    assert!(find(Scope::Folder(child))?.is_empty());
    h.delete_folder(child)?;
    assert!(find(Scope::Folder(child))?.is_empty());
    Ok(())
}

#[test]
fn filters_by_local_creation_date_and_honors_explicit_period() -> Result<()> {
    let h = History::open(Path::new(":memory:"))?;
    for ago in [0, 1, 6, 7, 29, 30, -1] {
        h.0.execute(
            "INSERT INTO notes(body,created_at)
            VALUES (?1,date('now','localtime',?2 || ' days') || ' 00:00:01')",
            rusqlite::params![format!("Tema {ago}"), -ago],
        )?;
    }
    let find = |query: &str, period| -> Result<Vec<String>> {
        Ok(h.chat_sources(
            query,
            Filter {
                period,
                ..Filter::default()
            },
        )?
        .into_iter()
        .map(|s| s.excerpt)
        .collect())
    };
    assert_eq!(find("tema ontem", Period::All)?, ["Tema 1"]);
    assert_eq!(find("tema hoje", Period::All)?, ["Tema 0"]);
    assert_eq!(find("tema ontem", Period::Today)?, ["Tema 0"]);
    assert_eq!(find("tema", Period::Yesterday)?, ["Tema 1"]);
    assert_eq!(find("tema", Period::Week)?, ["Tema 0", "Tema 1", "Tema 6"]);
    assert_eq!(
        find("tema", Period::Month)?,
        ["Tema 0", "Tema 1", "Tema 6", "Tema 7", "Tema 29"]
    );
    Ok(())
}

#[test]
fn ranks_five_distinct_records_by_relevant_literal_excerpt_then_recency() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    let filler = "Pão🚀 ".repeat(530);
    let fact = "O café da estação reabre no sábado.";
    let mut note = h.create_note(None, &format!("Café. {filler} {fact} {filler}"))?;
    note.title = format!("A{}", "🚂".repeat(130));
    h.save_note(&note)?;
    for i in 1..=55 {
        h.save(&format!("Café {i}"), 1000)?;
    }
    let sources = h.chat_sources("Café da estacao", Filter::default())?;
    assert_eq!(sources.len(), 5);
    let first = &sources[0];
    assert_eq!(first.origin, Origin::Note(note.id));
    assert_eq!(first.title, format!("A{}", "🚂".repeat(79)));
    assert!(first.excerpt.len() <= 1000 && note.body.contains(&first.excerpt));
    assert!(first.excerpt.contains(fact));
    assert_eq!(sources[1].excerpt, "Café 55");
    assert_eq!(sources[4].excerpt, "Café 52");
    Ok(())
}

#[test]
fn summarizes_selected_note_and_declines_unrelated_questions() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    let mut note = h.create_note(None, "A entrega do material será sexta.")?;
    note.title.clear();
    h.save_note(&note)?;
    h.save("A partida do foguete será terça.", 1000)?;
    let selected = Filter {
        scope: Scope::Note(note.id),
        ..Filter::default()
    };
    let result = h.chat_sources("Faça um resumo desta nota.", selected)?;
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].origin, Origin::Note(note.id));
    assert_eq!(result[0].title, "Sem título");
    assert_eq!(result[0].excerpt, note.body);
    assert_eq!(
        h.chat_sources("Resuma a nota selecionada, por favor.", selected)?,
        result
    );
    assert!(
        h.chat_sources("Qual é a data da partida do foguete?", selected)?
            .is_empty()
    );
    assert!(
        h.chat_sources("Resuma o que anotei sobre satélites hoje.", selected)?
            .is_empty()
    );
    assert_eq!(
        h.chat_sources("O que eu disse hoje?", Filter::default())?
            .len(),
        2
    );
    assert!(
        h.chat_sources("O que é isso?", Filter::default())?
            .is_empty()
    );
    Ok(())
}

#[test]
fn targets_open_tasks_even_without_the_word_task() -> Result<()> {
    let h = History::open(Path::new(":memory:"))?;
    let open = h.create_note(
        None,
        &format!("Tarefas\n{}\n- [ ] Regar a horta", "Folhas ".repeat(230)),
    )?;
    h.create_note(None, "- [x] Lavar o piso")?;
    h.create_note(None, "Preciso confirmar o evento.")?;
    h.create_note(None, "Todas as tarefas foram concluídas.")?;
    let all = Filter::default();
    let tasks = h.chat_sources("Quais são as minhas tarefas pendentes?", all)?;
    let matches_open =
        |s: &Source| s.origin == Origin::Note(open.id) && s.excerpt.contains("- [ ] Regar a horta");
    assert!(tasks.iter().any(matches_open));
    assert!(
        h.chat_sources("Quais são as minhas tarefas recentes?", all)?
            .iter()
            .any(matches_open)
    );
    assert!(
        tasks
            .iter()
            .all(|s| !s.excerpt.contains("[x]") && !s.excerpt.contains("concluídas"))
    );
    assert!(
        h.chat_sources("Quais são as tarefas do laboratório?", all)?
            .is_empty()
    );
    Ok(())
}

#[test]
fn suggested_questions_target_the_right_kind_without_leaving_the_selection() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    let task = h.create_note(None, "- [ ] Regar a horta")?;
    let other = h.create_note(None, "Flores amarelas.")?;
    h.save("Tulipas roxas.", 1000)?;
    let all = Filter::default();
    let tasks = h.chat_sources("Quais são as minhas tarefas recentes?", all)?;
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].origin, Origin::Note(task.id));
    let dictations = h.chat_sources("O que eu ditei hoje?", all)?;
    assert_eq!(dictations.len(), 1);
    assert_eq!(dictations[0].excerpt, "Tulipas roxas.");
    let notes = h.chat_sources("Resuma minhas notas recentes.", all)?;
    assert_eq!(notes.len(), 2);
    assert!(notes.iter().all(|s| matches!(s.origin, Origin::Note(_))));
    let selected = Filter {
        scope: Scope::Note(other.id),
        ..all
    };
    assert_eq!(
        h.chat_sources("O que eu ditei hoje?", selected)?[0].origin,
        Origin::Note(other.id)
    );
    Ok(())
}

#[test]
fn enforces_question_size_in_bytes_and_rejects_invalid_text() -> Result<()> {
    let h = History::open(Path::new(":memory:"))?;
    let all = Filter::default();
    for bad in ["", " \t\n", "horta\0", &"á".repeat(1025)] {
        assert!(h.chat_sources(bad, all).is_err());
    }
    assert!(h.chat_sources(&"á".repeat(1024), all)?.is_empty());
    Ok(())
}

#[test]
fn a_generic_word_in_common_does_not_confirm_an_unrelated_topic() -> Result<()> {
    let mut h = History::open(Path::new(":memory:"))?;
    h.save("O prazo do projeto Íris é sexta.", 1000)?;
    h.save("O projeto Girassol está em andamento.", 1000)?;
    let all = Filter::default();
    assert!(
        h.chat_sources("Qual é o prazo do projeto Violeta?", all)?
            .is_empty()
    );
    assert_eq!(
        h.chat_sources("Qual é o prazo do projeto Iris?", all)?
            .len(),
        1
    );
    assert_eq!(h.chat_sources("Qual é o prazo?", all)?.len(), 1);
    Ok(())
}
#[test]
fn keeps_whole_numbers_and_prioritizes_open_tasks() -> Result<()> {
    let h = History::open(":memory:".as_ref())?;
    h.create_note(None, &format!("{} Limite 100.", "a".repeat(990)))?;
    let result = h.chat_sources("Qual o limite?", Filter::default())?;
    assert!(result[0].excerpt.contains("Limite 100"));
    let text = format!(
        "Tarefas pendentes\n- [x] Concluída\n{}\n- [ ] Regar a horta",
        "Folhas ".repeat(230)
    );
    h.create_note(None, &text)?;
    let result = h.chat_sources("Quais são as tarefas pendentes?", Filter::default())?;
    assert!(result[0].excerpt.contains("Regar a horta"));
    Ok(())
}
