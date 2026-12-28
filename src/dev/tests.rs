use super::*;

type Ai = fn(Value) -> Result<String>;

fn config() -> Config {
    Config {
        enabled: true,
        programs: [true; PROGRAMS.len()],
        others: vec!["Meu Editor".into(), "Lovable".into()],
        words: "telinha azul = painel de vendas\n\ncoisinha = widget".into(),
        ai: "OpenAI · pago".into(),
    }
}

#[test]
fn the_file_round_trips_and_a_broken_one_is_refused() -> Result<()> {
    let mut saved = config();
    saved.programs[2] = false;
    let read = Config::parse(&format!("\u{feff}{}", saved.encode()))?;
    assert_eq!(read, saved);
    for bad in [
        "",
        "{}",
        r#"{"ligado":1,"programas":[],"palavras":[]}"#,
        r#"{"ligado":true,"programas":[],"palavras":["sem sinal"]}"#,
    ] {
        assert!(Config::parse(bad).is_err(), "{bad}");
    }
    Ok(())
}

#[test]
fn without_a_file_it_starts_off_and_sends_nothing() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let path = folder.path().join("modo-dev.json");
    let first = Config::read(&path)?;
    assert_eq!(first.is_some(), cfg!(windows));
    let mut first = first.unwrap_or_default();
    assert!(!first.enabled && first.ai.is_empty() && !first.nowhere());
    assert!(!first.covers("claude", ""));
    first.enabled = true;
    assert!(first.nowhere() && !first.covers("claude", ""));
    first.add("Lovable")?;
    assert!(!first.nowhere());
    std::fs::write(&path, "{}")?;
    assert!(Config::read(&path).is_err());
    Ok(())
}

#[test]
fn only_chosen_programs_and_sites_are_covered() {
    let mut cfg = config();
    assert!(cfg.covers("Claude", ""));
    assert!(cfg.covers("Code", ""));
    assert!(cfg.covers("brave", "Ajuste de tela - Claude - Brave"));
    assert!(cfg.covers("chrome", "ChatGPT - Google Chrome"));
    assert!(!cfg.covers("brave", "Quem foi Claude Monet - Brave"));
    assert!(cfg.covers("msedge", "Tela - Claude - Pessoal - Microsoft Edge"));
    assert!(!cfg.covers("chrome", "ChatGPT - Pesquisa Google - Google Chrome"));
    assert!(!cfg.covers("brave", "Claude"));
    assert!(!cfg.covers("whatsapp", ""));
    assert!(!cfg.covers("", ""));
    assert!(cfg.covers("T3 Code (Beta)", "") && cfg.covers("T3 Code (Alpha)", ""));
    assert!(cfg.covers("meu editor", "") && cfg.covers("chrome", "Tela - Lovable - Google Chrome"));
    assert!(!cfg.covers("chrome", "Lovable é bom? - Pesquisa Google - Google Chrome"));
    cfg.programs[0] = false;
    assert!(!cfg.covers("claude", ""));
    cfg.enabled = false;
    assert!(!cfg.covers("code", ""));
}

#[test]
fn informal_descriptions_become_exact_terms() {
    let (terms, ideas) = recognize(
        &config().words,
        "Na telinha azul, quero aquela janelinha que abre por cima e um aviso que some sozinho.",
    );
    let names: Vec<_> = terms.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(names, ["painel de vendas", "modal", "toast"]);
    assert!(ideas.iter().any(|i| i.contains("Esc")));
    // "cor" não pode casar com "corrige", nem uma conversa comum gerar melhorias.
    assert_eq!(
        recognize("", "Corrige o cálculo do frete"),
        (vec![], vec![])
    );
    let (terms, ideas) = recognize("", "Quero uma melhoria no UI/UX");
    assert!(terms.is_empty());
    assert_eq!(ideas, base::GENERAL_IDEAS);
}

#[test]
fn the_base_is_written_the_way_it_is_compared() {
    for item in base::ITEMS {
        assert!(!item.ideas.is_empty(), "{}", item.term);
        for spoken in item.spoken {
            assert_eq!(plain(spoken).trim(), *spoken);
        }
    }
    for spoken in base::GENERAL {
        assert_eq!(plain(spoken).trim(), *spoken);
    }
}

#[test]
fn the_speech_survives_every_failure() {
    let speech = "Põe um aviso que some sozinho";
    let long = "tela ".repeat(1000);
    let replies: [Ai; 5] = [
        |_| anyhow::bail!("sem rede"),
        |_| Ok("texto solto".into()),
        |_| Ok(r#"{"pedido":" ","sugestoes":[]}"#.into()),
        |_| Ok(r#"{"pedido":"ok","sugestoes":"x"}"#.into()),
        |_| Ok(json!({"pedido":"x".repeat(2000),"sugestoes":[]}).to_string()),
    ];
    for ai in replies {
        let p = prepare("", speech, Some(ai));
        assert_eq!(p.speech, speech);
        assert!(p.request.starts_with(speech) && p.request.contains("= toast"));
        assert!(!p.suggestions.is_empty() && !p.notice.is_empty());
    }
    let p = prepare("", speech, None::<Ai>);
    assert!(p.request.starts_with(speech) && !p.notice.is_empty());
    let sent: Ai = |_| panic!("enviou uma fala acima do limite");
    assert!(!prepare("", &long, Some(sent)).notice.is_empty());
}

#[test]
fn a_good_reply_is_used_and_changed_facts_are_flagged() {
    let ai: Ai = |messages| {
        let sent: Value = serde_json::from_str(messages[1]["content"].as_str().unwrap())?;
        assert_eq!(sent["termos"][0]["termo"], "modal");
        assert!(messages[0]["content"].as_str().unwrap().contains("JSON"));
        Ok(r#"{"pedido":"Não feche o modal\nantes de 3 segundos.","sugestoes":["Fechar com Esc.",""]}"#.into())
    };
    let p = prepare(
        "",
        "não fecha a janelinha por cima antes de 3 segundos",
        Some(ai),
    );
    assert_eq!(p.request, "Não feche o modal antes de 3 segundos.");
    assert_eq!(p.suggestions, ["Fechar com Esc."]);
    assert_eq!(p.notice, "");
    let p = prepare(
        "",
        "fecha a janelinha por cima depois de 5 segundos",
        Some(ai),
    );
    assert!(p.notice.contains("Confira"));
}

#[test]
fn the_prompt_is_one_line_and_only_has_checked_suggestions() {
    let text = compose(
        "Crie um modal\n",
        ["Fechar com Esc.", "Manter\to foco"].into_iter(),
    );
    assert_eq!(
        text,
        "Crie um modal. Sugestões, só se combinarem com o pedido: 1) Fechar com Esc; 2) Manter o foco."
    );
    assert_eq!(
        compose("Mostre \"A  B\"", std::iter::empty()),
        "Mostre \"A  B\""
    );
    assert_eq!(
        compose(" Crie um modal ", std::iter::empty()),
        "Crie um modal"
    );
}

#[test]
fn the_thousand_words_are_unique_and_every_example_uses_its_word() {
    let base = &words::BASE;
    assert_eq!(base.words.len(), 1000);
    assert_eq!(base.categories.len(), 10);
    let names: std::collections::HashSet<_> = base.words.iter().map(|w| w.name).collect();
    assert_eq!(names.len(), 1000);
    assert!(base.categories.iter().all(|(_, tip)| !tip.is_empty()));
    for word in &base.words {
        assert!(
            words::said(word.example)
                .iter()
                .any(|w| w.name == word.name),
            "{}: {}",
            word.name,
            word.example
        );
    }
}

#[test]
fn the_list_can_be_searched_and_filtered() {
    assert_eq!(words::find("", None).len(), 1000);
    assert_eq!(words::find("BOTAO", None)[0].name, "botão");
    assert_eq!(words::find("crie", None)[0].name, "criar");
    let interface = words::find("", Some(1));
    assert!(!interface.is_empty() && interface.iter().all(|w| w.category == 1));
    assert!(interface.is_sorted_by(|a, b| a.people >= b.people));
    assert!(words::find("xyzxyz", None).is_empty());
}

#[test]
fn vague_words_ask_for_criteria_and_changes_ask_for_a_check() {
    let ideas = recognize("", "Deixa a tela de clientes mais bonita e moderna").1;
    assert!(ideas.len() <= MAX_IDEAS);
    assert!(
        ideas
            .iter()
            .any(|i| i.contains("\"bonito\"") && i.contains("\"moderno\""))
    );
    assert!(ideas.iter().any(|i| i == DONE));
    let ideas = recognize("", "Muda a cor do botão e testa no celular").1;
    assert!(!ideas.iter().any(|i| i == DONE));
    assert!(recognize("", "Escreve um poema sobre o mar").1.is_empty());
}

#[test]
fn the_ai_gets_few_examples_and_is_told_not_to_copy_them() {
    let sent = messages(
        &"quero criar tela botão menu site bonito ".repeat(9),
        &[],
        &[],
    );
    let content: Value = serde_json::from_str(sent[1]["content"].as_str().unwrap()).unwrap();
    let uses = content["usos"].as_array().unwrap();
    assert!(!uses.is_empty() && uses.len() <= MAX_USES);
    assert_eq!(uses[0]["palavra"], "bonito");
    assert!(INSTRUCTION.contains("nunca copie"));
}

#[test]
fn everyday_speech_does_not_get_senseless_suggestions() {
    for speech in [
        "me explica de forma simples o que é uma API",
        "escreve um e-mail pro cliente dizendo que o site atrasa dois dias",
        "a fonte dos dados é o banco",
        "testei e funcionou, pode apagar os arquivos",
        "não muda nada ainda, só me diz o que você faria",
        "quais os próximos passos?",
    ] {
        assert!(recognize("", speech).1.is_empty(), "{speech}");
    }
    let ideas = recognize("", "adiciona uma busca no aplicativo").1;
    assert_eq!(ideas, [DONE]);
}

#[test]
fn apps_and_pages_can_be_added_by_name() -> Result<()> {
    let mut cfg = Config {
        enabled: true,
        ..Default::default()
    };
    let window = |program: &str, title: &str| (program.to_owned(), title.to_owned());
    let open = [
        window("Zed", "projeto"),
        window("zed", "outro"),
        window("chrome", "Início - v0 - Google Chrome"),
        window("Claude", "Claude"),
        window("brave", "Brave"),
    ];
    // O Claude já tem a própria caixa, e um navegador sem página não tem nome.
    assert_eq!(cfg.suggestions(&open), ["v0", "Zed"]);
    assert!(!cfg.covers("Zed", ""));
    cfg.add("  Zed  ")?;
    cfg.add("v0")?;
    assert!(
        cfg.covers("zed", "") && cfg.covers("msedge", "Início - v0 - Pessoal - Microsoft Edge")
    );
    assert!(cfg.suggestions(&open).is_empty());
    for bad in ["", "   ", "ZED", &"a".repeat(81)] {
        assert!(cfg.add(bad).is_err(), "{bad}");
    }
    assert_eq!(Config::parse(&cfg.encode())?, cfg);
    let old = r#"{"ligado":true,"programas":["Claude"],"palavras":[],"ia":""}"#;
    assert!(Config::parse(old)?.others.is_empty());
    Ok(())
}
