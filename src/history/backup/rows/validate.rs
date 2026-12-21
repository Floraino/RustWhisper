use super::{Connection, INVALID, Result, Value, ensure};
use crate::correction::{chat, minutes};
use crate::history::{History, fold};
use rusqlite::types::Value::{Blob, Integer, Null, Text};
use std::collections::{HashMap, HashSet};
use unicode_normalization::UnicodeNormalization;

fn id(n: &i64) -> bool {
    // Reservar espaço para novos registros nas tabelas AUTOINCREMENT.
    (1..(1_i64 << 53)).contains(n)
}
fn optional_id(v: &Value) -> bool {
    matches!(v, Null) || matches!(v,Integer(i) if id(i))
}

fn stamp(s: &str) -> bool {
    // O SQLite não lê segundos intercalares que o Jiff normaliza para 59.
    s.len() == 19
        && s.parse::<jiff::civil::DateTime>()
            .is_ok_and(|time| time.strftime("%F %T").to_string() == s)
}

fn labels(s: &str, lines: usize) -> bool {
    // Até 80 bytes por nome, escapes JSON, aspas, vírgula e colchetes.
    if s.len() > lines.saturating_mul(2 * 80 + 3).saturating_add(2) {
        return false;
    }
    let Ok(labels) = serde_json::from_str::<Vec<String>>(s) else {
        return false;
    };
    let mut names = HashSet::new();
    if labels.is_empty() {
        return true;
    }
    labels.len() == lines
        && labels.iter().filter(|l| !l.is_empty()).all(|l| {
            names.insert(l);
            names.len() <= 8
                && chat::valid_text(l, 80)
                && l.trim() == l
                && !l.contains(['·', '[', ']'])
                && !l.contains(char::is_control)
        })
}

fn question(q: &str, answer: &str, refs: &str, lines: usize) -> bool {
    let Ok(sources) = serde_json::from_str::<Vec<usize>>(refs) else {
        return false;
    };
    chat::validate_question(q).is_ok()
        && chat::valid_text(answer, 8192)
        && (sources.is_empty() == (answer == crate::chat::NO_EVIDENCE))
        && sources.len() <= 8
        && sources
            .iter()
            .enumerate()
            .all(|(i, n)| *n < lines && !sources[..i].contains(n))
}

fn vocabulary(kind: i64, trigger: &str, folded: &str, value: &str) -> bool {
    trigger.trim() == trigger
        && trigger.encode_utf16().count() <= 100
        && trigger.chars().any(char::is_alphanumeric)
        && !trigger.contains(char::is_control)
        && trigger
            .nfc()
            .flat_map(char::to_lowercase)
            .eq(folded.chars())
        && if kind == 0 {
            value.is_empty()
        } else {
            value.len() <= 16 * 1024
                && !value.trim().is_empty()
                && !value
                    .chars()
                    .any(|c| c.is_control() && !(kind == 2 && matches!(c, '\t' | '\r' | '\n')))
        }
}

// Impedir a conversão implícita de tipos do SQLite, inclusive NULL em chaves autoincrementais.
pub(super) fn row(
    lines: &mut HashMap<i64, usize>,
    name: &str,
    fields: &[Value],
    now: i64,
) -> Result<()> {
    let ok = match (name, fields) {
        ("dictations", [Integer(n), Text(t), original, Text(created)]) => {
            id(n)
                && stamp(created)
                && History::validate_pair(
                    match original {
                        Null => t,
                        Text(s) => s,
                        _ => "",
                    },
                    t,
                )
                .is_ok()
        }
        ("daily_totals", [Text(day), Integer(words), Integer(count), Integer(ms)]) => {
            day.len() == 10
                && day.parse::<jiff::civil::Date>().is_ok()
                && *count > 0
                && *words >= *count
                && *ms >= *count
                && count.checked_mul(600_000).is_some_and(|limit| *ms <= limit)
                && *words <= count.saturating_mul(256 * 1024)
        }
        ("note_folders", [Integer(n), parent, Text(folder), origin]) => {
            id(n)
                && optional_id(parent)
                && !folder.trim().is_empty()
                && folder.chars().count() <= 128
                && !folder.contains(char::is_control)
                && (matches!(origin, Null)
                    || matches!(origin,Text(s) if (1..=256).contains(&s.len())))
        }
        (
            "notes",
            [
                Integer(n),
                folder,
                Text(title),
                Text(body),
                Text(enhanced),
                Text(transcript),
                Text(suggestion),
                Text(created),
                Text(updated),
            ],
        ) => {
            // Evitar reler toda a transcrição a cada pergunta da reunião.
            if !transcript.is_empty() {
                lines.insert(*n, transcript.lines().count());
            }
            id(n)
                && optional_id(folder)
                && title.chars().count() <= 1024
                && !title.contains(char::is_control)
                && [body, enhanced, suggestion]
                    .iter()
                    .all(|s| s.len() <= 2 * 1024 * 1024)
                && stamp(created)
                && stamp(updated)
        }
        ("imports", [Text(s)]) => (1..=256).contains(&s.len()),
        ("chats", [Integer(n), Integer(0..=1)]) => id(n),
        (
            "turns",
            [
                Integer(n),
                Integer(chat),
                Text(q),
                Text(answer),
                Integer(refs),
                Text(created),
            ],
        ) => {
            id(n)
                && id(chat)
                && stamp(created)
                && (0..=5).contains(refs)
                && (*refs > 0 || answer == crate::chat::NO_EVIDENCE)
                && q.len() <= 2048
                && answer.len() <= 8192
                && [q, answer].iter().all(|s| {
                    !s.trim().is_empty()
                        && !s.contains(|c: char| c.is_control() && !matches!(c, '\r' | '\n' | '\t'))
                })
        }
        ("source_edits", [note, dictation, Integer(rev)]) => {
            id(rev)
                && optional_id(note)
                && optional_id(dictation)
                && (matches!(note, Null) != matches!(dictation, Null))
        }
        (
            "citations",
            [
                Integer(rev),
                Integer(turn),
                note,
                dictation,
                Text(title),
                Text(when),
                Text(excerpt),
            ],
        ) => {
            *rev >= 0
                && id(turn)
                && optional_id(note)
                && optional_id(dictation)
                && title.len() <= 320
                && when.len() == 16
                && excerpt.len() <= 1000
                && !excerpt.trim().is_empty()
        }
        ("meetings", [Integer(n), Integer(1..=2), Integer(0..), Integer(0..=90)]) => {
            // O editor aloca um rótulo por fala ao abrir a reunião.
            id(n) && lines.get(n).copied().unwrap_or_default() <= 250_000
        }
        (
            "meeting_details",
            [
                Integer(n),
                Text(names),
                Text(summary),
                Text(template),
                Integer(0..=1),
            ],
        ) => {
            id(n)
                && labels(names, lines.get(n).copied().unwrap_or_default())
                && ((summary.is_empty() && template.is_empty())
                    || (chat::valid_text(summary, 128 * 1024)
                        && chat::valid_text(template, 320)
                        && !template.contains(char::is_control)))
        }
        ("meeting_templates", [Text(name), Text(text)]) => {
            minutes::validate_template(name, text).is_ok()
                && !minutes::TEMPLATES.iter().any(|t| fold(t) == fold(name))
        }
        ("meeting_questions", [Integer(n), Text(q), Text(answer), Text(refs)]) => {
            id(n)
                && refs.len() <= 256
                && question(q, answer, refs, lines.get(n).copied().unwrap_or_default())
        }
        (
            "vocabulary",
            [
                Integer(n),
                Integer(kind),
                Text(trigger),
                Text(folded),
                Text(value),
            ],
        ) => id(n) && (0..=2).contains(kind) && vocabulary(*kind, trigger, folded, value),
        ("recordings", [Integer(n), Blob(_), Integer(expiry)]) => {
            id(n) && (1..=now + 90 * 86400).contains(expiry)
        }
        (
            "meeting_clips",
            [
                Integer(n),
                Integer(note),
                Integer(0..),
                Integer(0..=1),
                Blob(_),
                Integer(expiry),
            ],
        ) => id(n) && id(note) && (1..=now + 90 * 86400).contains(expiry),
        _ => false,
    };
    ensure!(ok, INVALID);
    Ok(())
}

pub(super) fn links(db: &Connection) -> Result<()> {
    // Uma fonte excluída pode reduzir o número de citações sem apagar a conversa.
    let invalid:bool=db.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)
         OR EXISTS(SELECT 1 FROM note_folders f JOIN note_folders p ON p.id=f.parent WHERE p.parent IS NOT NULL)
         OR EXISTS(SELECT 1 FROM meeting_clips c JOIN meetings m USING(note) WHERE c.offset_s>m.seconds OR m.days=0)
         OR EXISTS(SELECT 1 FROM turns t WHERE t.refs<(SELECT count(*) FROM citations c WHERE c.turn=t.id))
         OR EXISTS(SELECT 1 FROM citations c WHERE c.revision>coalesce(
           (SELECT version FROM source_edits e WHERE e.note=c.note OR e.dictation=c.dictation),0))",
        [], |r|r.get(0))?;
    ensure!(!invalid, INVALID);
    // O SQLite acusa estouro aqui antes que o painel some os totais.
    db.query_row(
        "SELECT sum(dictations), sum(duration_ms) FROM daily_totals",
        [],
        |_| Ok(()),
    )?;
    Ok(())
}
