use super::*;

fn example(h: &History) -> Result<Answer> {
    let n = h.create_note(None, "Reunião às oito.")?;
    Ok(Answer {
        text: "Às oito.".into(),
        sources: vec![Source {
            revision: 0,
            origin: Origin::Note(n.id),
            stamp: n.created,
            title: n.title,
            excerpt: n.body,
        }],
    })
}

#[test]
fn save_continue_and_find_by_answer() -> Result<()> {
    let mut h = History::open(":memory:".as_ref())?;
    let answer = example(&h)?;
    let id = h.save_turn(None, "Quando?", &answer)?;
    h.save_turn(Some(id), "Qual horário?", &answer)?;
    let chats = h.chats("as oito", false)?;
    assert_eq!(chats.len(), 1);
    assert_eq!(chats[0].title, "Quando?");
    let turns = h.turns(id)?;
    assert_eq!(turns.len(), 2);
    assert_eq!(turns[1].answer.sources, answer.sources);
    assert_eq!(h.totals()?.words, 0);
    Ok(())
}
#[test]
fn fabricated_excerpt_or_unsubstantiated_answer_never_saved() -> Result<()> {
    let mut h = History::open(":memory:".as_ref())?;
    let mut answer = example(&h)?;
    answer.sources[0].excerpt = "Às dez.".into();
    assert!(h.save_turn(None, "Quando?", &answer).is_err());
    answer.sources.clear();
    assert!(h.save_turn(None, "Quando?", &answer).is_err());
    answer.text = crate::chat::NO_EVIDENCE.into();
    assert!(h.save_turn(None, "\0", &answer).is_err());
    assert!(h.chats("", false)?.is_empty());
    h.save_turn(None, "Quando?", &answer)?;
    Ok(())
}
#[test]
fn deleting_note_can_preserve_or_remove_related_chats_even_archived() -> Result<()> {
    let mut h = History::open(":memory:".as_ref())?;
    let answer = example(&h)?;
    let id = h.save_turn(None, "Quando?", &answer)?;
    h.archive_chat(id, true)?;
    let other = example(&h)?;
    let second = h.save_turn(None, "Que horas?", &other)?;
    assert_eq!(h.chats("", true)?[0].id, id);
    assert_eq!(h.chats("", false)?[0].id, second);
    h.delete_note_and_chats(1)?;
    assert!(h.chats("", true)?.is_empty());
    assert!(h.turns(id)?.is_empty());
    assert!(h.save_turn(Some(id), "Qual?", &other).is_err());
    h.delete_note(2)?;
    let old = h.turns(second)?;
    assert!(old[0].missing && old[0].answer.sources.is_empty());
    h.archive_chat(second, true)?;
    h.archive_chat(second, false)?;
    h.delete_chat(second)?;
    assert!(h.turns(second)?.is_empty());
    Ok(())
}
#[test]
fn source_cannot_be_extended_or_moved_between_review_and_acceptance() -> Result<()> {
    use crate::chat::Filter;
    let h = History::open(":memory:".as_ref())?;
    let mut n = h.create_note(None, "Limite 10")?;
    n.title = "Rota".into();
    h.save_note(&n)?;
    let s = h.chat_sources("rota", Filter::default())?.remove(0);
    assert!(h.source_current(&s)?);
    n.body.push('0');
    h.save_note(&n)?;
    assert!(!h.source_current(&s)?);
    let s = h.chat_sources("rota", Filter::default())?.remove(0);
    n.folder = Some(h.add_folder(None, "Nova")?);
    h.save_note(&n)?;
    assert!(!h.source_current(&s)?);
    Ok(())
}

#[test]
fn title_only_is_a_valid_source() -> Result<()> {
    let h = History::open(":memory:".as_ref())?;
    let mut n = h.create_note(None, "")?;
    n.title = "Regar a horta".into();
    h.save_note(&n)?;
    let sources = h.chat_sources("horta", Default::default())?;
    assert_eq!(sources.len(), 1);
    assert!(h.source_current(&sources[0])?);
    Ok(())
}
