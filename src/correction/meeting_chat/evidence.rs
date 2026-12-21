use super::valid_text;
use crate::history::fold;
use std::collections::HashSet;

fn terms(text: &str) -> HashSet<&str> {
    const SKIP: &str = " a as ao aos o os da das de do dos e em com na nas no nos por para um uma
 eu me minha minhas meu meus esta essa este esse dessa desta isso sobre que qual quais
 onde quem quanto como sao foi foram tem fazer faca liste mostre diga favor houve ficou ficaram
 teria sera vai vamos oque que disse diz disseram falou falei falaram falado citou mencionou
 reuniao pessoa pessoas alguem voces nos aqui pelo pelos pela pelas tomada tomadas tomado tomados final feira ";
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !SKIP.split_ascii_whitespace().any(|s| s == *w))
        .map(|word| {
            if [
                "decis", "decid", "combin", "aprov", "defin", "acord", "fechad", "acertad",
            ]
            .iter()
            .any(|prefix| word.starts_with(prefix))
            {
                "decisao"
            } else if matches!(
                word,
                "prazo"
                    | "prazos"
                    | "data"
                    | "datas"
                    | "quando"
                    | "ate"
                    | "dia"
                    | "amanha"
                    | "hoje"
                    | "semana"
                    | "segunda"
                    | "terca"
                    | "quarta"
                    | "quinta"
                    | "sexta"
                    | "sabado"
                    | "domingo"
            ) {
                "prazo"
            } else if ["tarefa", "responsave", "penden", "encarreg", "assum"]
                .iter()
                .any(|prefix| word.starts_with(prefix))
            {
                "tarefa"
            } else {
                word
            }
        })
        .collect()
}

fn topic(word: &&str) -> bool {
    !matches!(
        *word,
        "decisao" | "prazo" | "tarefa" | "entrega" | "projeto"
    )
}

fn speech(line: &str) -> Option<(&str, &str)> {
    let (label, text) = line.split_once(" · ")?;
    let (stamp, speaker) = label.split_once("] ")?;
    (stamp.replace(|c: char| c.is_ascii_digit(), "0") == "[00:00:00"
        && stamp.as_bytes()[4] <= b'5'
        && stamp.as_bytes()[7] <= b'5'
        && valid_text(speaker, 320)
        && valid_text(text, 16384))
    .then_some((label, text))
}

pub(super) fn select(
    question: &str,
    transcript: &str,
    notes: &str,
    summary: &str,
) -> Vec<(usize, String)> {
    let query = fold(question);
    let query = terms(&query);
    let needs_topic = query.iter().any(topic);
    // As notas só desempatarão falas relevantes. O modelo não recebe seu texto.
    let context = fold(&format!(
        "{} {}",
        &notes[..notes.floor_char_boundary(4096)],
        &summary[..summary.floor_char_boundary(4096)]
    ));
    let context = terms(&context);
    let mut choices = Vec::new();
    let mut previous = 0;
    for (i, line) in transcript.lines().enumerate() {
        let Some((label, text)) = speech(line) else {
            previous = 0;
            continue;
        };
        let mut best = None;
        // A sobreposição preserva frases na divisa de dois trechos longos.
        for at in (0..text.len()).step_by(384) {
            let end = text.floor_char_boundary(at + 512);
            let excerpt = &text[text.ceil_char_boundary(at)..end];
            let speaker = &label[11..];
            let normalized = fold(&format!("{speaker} {excerpt}"));
            let words = terms(&normalized);
            let matched = query.intersection(&words).filter(|w| topic(w)).count();
            let hits = query.intersection(&words).count();
            let weight = if needs_topic {
                matched
            } else {
                hits + usize::from(query.is_empty())
            };
            // A resposta curta pode vir na fala seguinte, sem repetir o assunto.
            let score = weight + 3 * weight.max(previous) + 2 * (hits - matched);
            let rank = (score, !words.is_disjoint(&context));
            if (weight > 0 || previous > 0) && best.is_none_or(|(old, _, _)| rank > old) {
                best = Some((rank, weight, excerpt));
            }
            if end == text.len() {
                break;
            }
        }
        previous = 0;
        if let Some((rank, weight, excerpt)) = best {
            choices.push((rank, i, label, excerpt));
            previous = weight;
        }
    }
    choices.sort_by_key(|c| std::cmp::Reverse(c.0));
    let mut kept = vec![];
    // Mesmo escapando cada caractere no JSON, reservar espaço para instrução e resposta.
    let mut budget = 13_000 - 32 - 2 * question.len();
    for group in choices.chunk_by(|a, b| a.0 == b.0) {
        let n = group.len().min(20 - kept.len());
        if n == 0 {
            break;
        }
        // Em empates, amostrar do começo ao fim da reunião.
        for slot in 0..n {
            let (_, i, label, excerpt) = group[(group.len() - 1) * slot / (n - 1).max(1)];
            let cost = 2 * (label.len() + excerpt.len()) + 40;
            if cost <= budget {
                kept.push((i, format!("{label} · {excerpt}")));
                budget -= cost;
            }
        }
    }
    kept.sort_by_key(|(i, _)| *i);
    kept
}
