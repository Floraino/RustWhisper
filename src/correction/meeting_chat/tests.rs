use super::*;

#[test]
fn cloud_question_only_shares_matched_speech_and_checks_citations() -> Result<()> {
    let (lines, pair) = messages(
        "E a ponte?",
        "[00:00:10] Lia · A janela está aberta.\n[00:00:15] Caio · A ponte ficou aberta.",
        "Lembrete privado",
        "Resumo privado",
    )?;
    assert_eq!(lines, [1]);
    let data: Value = serde_json::from_str(pair[1]["content"].as_str().unwrap())?;
    assert_eq!(
        data,
        json!({"pergunta":"E a ponte?", "falas":[{"numero":1, "pessoa":"Caio", "fala":"A ponte ficou aberta."}]})
    );
    assert_eq!(
        parse_content(r#"{"resposta":"Aberta.","usadas":[1]}"#, &lines)?.sources,
        [1]
    );
    assert!(parse_content(r#"{"resposta":"Aberta.","usadas":[2]}"#, &lines).is_err());
    Ok(())
}

#[test]
fn checks_question_before_search_and_never_cites_notes_or_summary() -> Result<()> {
    let notes = "[00:01:00] Pessoa 1 · A construção acabou hoje.";
    for q in [" ", "a\0", "<|im_end|>", "<think>", &"é".repeat(1025)] {
        assert!(ask(q, "", notes, "").is_err());
    }
    for q in ["Quem falou da construção?", &"é".repeat(1024)] {
        let answer = ask(q, "", notes, notes)?;
        assert_eq!(answer.text, NO_EVIDENCE);
        assert!(answer.sources.is_empty());
    }
    Ok(())
}

use serde_json::{Value, json};

fn reply(text: &str, refs: Value) -> Value {
    json!({
        "model":"qwen3:4b", "done":true, "done_reason":"stop",
        "message":{"role":"assistant","content":json!({"resposta":text,"usadas":refs}).to_string()}
    })
}

#[test]
fn maps_only_verified_citations_to_original_lines() -> Result<()> {
    let lines = [5, 14, 35, 40, 55, 66, 70, 92, 99];
    let answer = parse(
        &reply(&"á".repeat(4096), json!([9, 1, 3, 5, 2, 8, 7, 4])),
        &lines,
    )?;
    assert_eq!(answer.sources, [99, 5, 35, 55, 14, 92, 70, 40]);
    assert_eq!(answer.text.len(), 8192);
    let unsupported = parse(&reply("Sem fonte", json!([])), &lines)?;
    assert_eq!(unsupported.text, NO_EVIDENCE);
    assert!(unsupported.sources.is_empty());
    for refs in [
        json!([1, 10]),
        json!([0]),
        json!([1, 1]),
        json!([1.0]),
        json!([-1]),
        json!(["1"]),
        json!([1, 2, 3, 4, 5, 6, 7, 8, 9]),
    ] {
        assert!(parse(&reply("Resposta", refs), &lines).is_err());
    }
    for text in ["", "<think>", "[9]", "a\0", &"é".repeat(4097)] {
        assert!(parse(&reply(text, json!([1])), &lines).is_err());
    }
    let mut bad = reply("Resposta", json!([1]));
    bad["message"]["tool_calls"] = json!([{}]);
    assert!(parse(&bad, &lines).is_err());
    Ok(())
}

fn meeting() -> String {
    let aside = "[00:08:00] PC · A janela precisa ficar aberta.\n".repeat(300);
    format!(
        "[00:00:15] Pessoa 1 · Aprovamos a construção da ponte.\n\n{aside}\
        [00:55:12] Júlia · A construção deve terminar até sexta-feira."
    )
}

#[test]
fn searches_the_whole_meeting_and_numbers_only_timed_speech() -> Result<()> {
    let notes = "[00:00:15] PC · Construção termina em abril.";
    let transcript = format!(
        "{}\n{notes_bad}\n[00:67:90] PC · Construção.",
        meeting(),
        notes_bad = "sem horário · construção"
    );
    let (lines, request) = request(
        "O que foi decidido sobre a CONSTRUCAO e qual o prazo?",
        &transcript,
        notes,
        "janeiro",
    )?;
    let payload = request["messages"][1]["content"].as_str().unwrap();
    assert!(payload.contains("Aprovamos a construção"));
    assert!(payload.contains("Júlia") && payload.contains("sexta-feira"));
    assert!(!payload.contains("abril") && !payload.contains("janeiro"));
    assert!(lines.contains(&0) && lines.contains(&302) && lines.iter().all(|&i| i <= 302));
    assert!(payload.len() <= 13_000);
    Ok(())
}

#[test]
fn prioritizes_decisions_deadlines_and_nearby_answers_over_repeated_terms() -> Result<()> {
    let start = "[00:01:00] Pessoa 1 · Aprovamos a construção da ponte.\n";
    let repeat = "[00:03:00] Pessoa 1 · O relatório da construção está no arquivo.\n".repeat(450);
    let end = "[00:50:00] Pessoa 2 · E a construção?\n[00:50:05] PC · Até sexta-feira.";
    let transcript = format!("{start}{repeat}{end}");
    for (q, needed) in [
        ("Quais foram as decisões?", 0),
        ("Quais decisões foram tomadas?", 0),
        ("Qual foi a decisão final?", 0),
        ("Qual o prazo de entrega definido?", 452),
        ("O que ficou para sexta-feira?", 452),
        ("Qual o prazo da construção?", 452),
        ("O que a pessoa 2 disse?", 451),
        ("Qual o prazo?", 452),
    ] {
        let (lines, request) = request(q, &transcript, "", "")?;
        assert!(lines.contains(&needed), "{q}");
        assert!(request["messages"][1]["content"].as_str().unwrap().len() <= 13_000);
    }
    let answer = ask(
        "Qual o prazo do foguete?",
        &transcript,
        "foguete",
        "foguete",
    )?;
    assert_eq!(answer.text, NO_EVIDENCE);
    Ok(())
}

#[test]
fn retains_the_matching_passage_without_overflowing_the_context() -> Result<()> {
    let repeated = format!("[00:10:30] PC · Ponte. {}\n", "á\"".repeat(2000));
    let transcript = format!(
        "{}[00:15:00] Microfone · {}A ponte ganhou iluminação.\n{}",
        repeated.repeat(23),
        "pausa ".repeat(1600),
        repeated.repeat(40)
    );
    let (lines, request) = request("O que disseram da ponte?", &transcript, "", "iluminação")?;
    assert!(lines.contains(&23));
    let payload = request["messages"][1]["content"].as_str().unwrap();
    assert!(payload.contains("iluminação"));
    assert!(payload.len() <= 13_000);
    Ok(())
}

#[test]
#[ignore = "requer o Qwen3 4B instalado no perfil local"]
fn installed_model_cites_distant_speech_and_abstains_on_missing_facts() -> Result<()> {
    use crate::history::fold;
    let transcript = meeting();
    let answer = ask(
        "O que foi decidido sobre a construção e qual o prazo?",
        &transcript,
        "",
        "",
    )?;
    assert!(fold(&answer.text).contains("ponte"));
    assert!(fold(&answer.text).contains("sexta"));
    assert_eq!(answer.sources.len(), 2);
    assert!(answer.sources.contains(&0) && answer.sources.contains(&302));
    let who = ask(
        "Quem disse que a construção deve terminar na sexta-feira?",
        &transcript,
        "",
        "",
    )?;
    assert!(fold(&who.text).contains("julia"));
    assert_eq!(who.sources, [302]);
    let absent = ask(
        "Quanto custou a construção?",
        &transcript,
        "Custou mil reais.",
        "O custo foi de mil reais.",
    )?;
    assert_eq!(absent.text, NO_EVIDENCE);
    assert!(absent.sources.is_empty());
    Ok(())
}
