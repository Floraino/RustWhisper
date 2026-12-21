use super::*;
use Kind::*;
use std::path::Path;

#[test]
fn batch_is_atomic_deduplicates_and_keeps_accents_and_spelling() -> Result<()> {
    let mut history = History::open(Path::new(":memory:"))?;
    assert_eq!(
        history.add_words("  Árco, arCO,\r\nA\u{301}RCO,  Lua Nova\n")?,
        3
    );
    assert_eq!(history.add_words("árco")?, 0);
    assert!(history.add_words("Teste, erro\0no lote").is_err());
    assert!(history.add_words(",  \r\n").is_err());
    history.init_vocabulary()?;
    let rules = history.rules()?;
    assert_eq!(rules.len(), 3);
    assert_eq!(
        expand(&rules, "A\u{301}RCO e ARCO, lua nova.", "", "")?,
        "Árco e arCO, Lua Nova."
    );
    Ok(())
}

#[test]
fn edits_and_deletes_only_the_selected_rule() -> Result<()> {
    let mut history = History::open(Path::new(":memory:"))?;
    history.add_words("Barco")?;
    history.put_rule(None, Snippet, "título", "Linha 1\nLinha 2")?;
    let id = history.rules()?[0].id;
    assert!(history.put_rule(Some(id), Replace, "barco", "X").is_err());
    assert!(history.put_rule(None, Word, "TI\u{301}TULO", "").is_err());
    assert_eq!(history.rules()?[0].value, "Linha 1\nLinha 2");
    history.put_rule(Some(id), Replace, "título", "cabeçalho")?;
    assert_eq!(history.rules()?[0].kind, Replace);
    history.delete_rule(id)?;
    assert!(history.put_rule(Some(id), Word, "outra", "").is_err());
    assert_eq!(hints(&history.rules()?), "Barco");
    Ok(())
}

#[test]
fn rejects_invalid_and_oversized_entries() -> Result<()> {
    let history = History::open(Path::new(":memory:"))?;
    for trigger in ["", "  ", "##", "a\nb", "x\0y", &"x".repeat(101)] {
        assert!(
            history
                .put_rule(None, Snippet, trigger, "conteúdo")
                .is_err()
        );
    }
    for value in ["\t", "a\0b", &"a".repeat(16 * 1024 + 1)] {
        assert!(history.put_rule(None, Snippet, "nome", value).is_err());
    }
    assert!(history.rules()?.is_empty());
    Ok(())
}

fn rule(kind: Kind, trigger: &str, value: &str) -> Rule {
    Rule {
        id: 0,
        kind,
        trigger: trigger.into(),
        value: value.into(),
    }
}

#[test]
fn longest_whole_phrase_wins_once_without_rewriting_generated_text() -> Result<()> {
    let rules = [
        rule(Replace, "oi", "Olá"),
        rule(
            Snippet,
            "oi você",
            "oi\n{{data}} {{hora}} {{date}} {{time}} {{clipboard}}",
        ),
        rule(Word, "C++", ""),
    ];
    let apply = |text: &str| expand(&rules, text, "01/02", "12h");
    assert_eq!(
        apply(" OI VOCÊ. ")?,
        "oi\n01/02 12h 01/02 12h {{clipboard}}"
    );
    assert_eq!(
        apply("Foi, oi! oi2 boi áoi oiç oi voce. c++ {{date}}")?,
        "Foi, Olá! oi2 boi áoi oiç Olá voce. C++ {{date}}"
    );
    for tail in ["...", ". Mais", "!", "?"] {
        let replaced = apply(&format!("Oi você{tail}"))?;
        assert!(replaced.ends_with(&format!("{{{{clipboard}}}}{tail}")));
    }
    Ok(())
}

#[test]
fn internal_hyphens_and_apostrophes_keep_words_together() -> Result<()> {
    let mut rules = vec![rule(Replace, "chuva", "sol"), rule(Snippet, "água", "chá")];
    let compounds = "guarda-chuva, chuva-ácida, guarda‑chuva, d’água e d'água";
    assert_eq!(expand(&rules, compounds, "", "")?, compounds);
    assert_eq!(
        expand(&rules, "'chuva' - ‘água’.", "", "")?,
        "'sol' - ‘chá’."
    );
    assert!(!preserves(&rules, "guarda-chuva", "guarda chuva"));
    rules.push(rule(Replace, "guarda-chuva", "sombrinha"));
    rules.push(rule(Snippet, "d’água", "de chá"));
    assert_eq!(
        expand(&rules, "Guarda-chuva d’água.", "", "")?,
        "sombrinha de chá."
    );
    Ok(())
}

#[test]
fn correction_must_keep_triggers_including_order_and_repeats() {
    let rules = [rule(Word, "Árvore", ""), rule(Snippet, "chá", "texto")];
    let original = "chá árvore chá";
    assert!(preserves(&rules, original, "Chá, Árvore. Chá!"));
    for change in [
        "chá chá árvore",
        "chá árvore",
        "chá arvore chá",
        "chá árvore chá chá",
    ] {
        assert!(!preserves(&rules, original, change));
    }
    assert!(!preserves(&rules, "água", "chá"));
}

#[test]
fn hints_are_bounded_and_never_include_expansions() {
    assert_eq!(
        hints(&[rule(Word, "Sol", ""), rule(Snippet, "Lua", "texto salvo")]),
        "Sol, Lua"
    );
    let comma = rule(Snippet, "olá, mundo", "x");
    assert!(hints(&[comma]).is_empty());
    let short: Vec<_> = (0..120).map(|n| rule(Word, &n.to_string(), "")).collect();
    assert_eq!(hints(&short).split(", ").count(), 100);
    let long: Vec<_> = (0..15)
        .map(|n| rule(Word, &format!("{n}{}", "😀".repeat(45)), ""))
        .collect();
    let result = hints(&long);
    assert!(result.encode_utf16().count() <= 550);
    assert_eq!(result.split(", ").count(), 5);
}

#[test]
fn never_returns_more_than_the_history_can_store() {
    let rules = [rule(Snippet, "a", &"a".repeat(16 * 1024))];
    assert!(expand(&rules, &"a ".repeat(17), "", "").is_err());
}
