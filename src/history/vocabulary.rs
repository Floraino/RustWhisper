use super::History;
use anyhow::{Context, Result, ensure};
use rusqlite::params;
use std::collections::BTreeMap;
use std::ops::Bound::{Included, Unbounded};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

#[cfg(test)]
mod tests;

const MAX_TEXT: usize = 256 * 1024;
const DB_ERROR: &str = "Não foi possível acessar o dicionário.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Word,
    Replace,
    Snippet,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub id: i64,
    pub kind: Kind,
    pub trigger: String,
    pub value: String,
}

fn key(text: &str) -> String {
    text.nfc().flat_map(char::to_lowercase).collect()
}

fn checked_trigger(input: &str) -> Result<String> {
    let trigger: String = input.trim().nfc().collect();
    ensure!(
        trigger.chars().any(char::is_alphanumeric)
            && !trigger.contains(char::is_control)
            && trigger.encode_utf16().count() <= 100,
        "Use uma palavra ou frase de até 100 caracteres em uma linha."
    );
    Ok(trigger)
}

impl History {
    pub(super) fn init_vocabulary(&self) -> Result<()> {
        self.0
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS vocabulary (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                kind INTEGER NOT NULL CHECK(kind IN (0,1,2)),
                trigger TEXT NOT NULL,
                folded TEXT NOT NULL UNIQUE,
                value TEXT NOT NULL
            );",
            )
            .context(DB_ERROR)
    }

    pub fn rules(&self) -> Result<Vec<Rule>> {
        let mut stmt = self
            .0
            .prepare("SELECT id,kind,trigger,value FROM vocabulary ORDER BY id DESC")
            .context(DB_ERROR)?;
        stmt.query_map([], |row| {
            Ok(Rule {
                id: row.get(0)?,
                kind: match row.get::<_, i64>(1)? {
                    0 => Kind::Word,
                    1 => Kind::Replace,
                    2 => Kind::Snippet,
                    _ => return Err(rusqlite::Error::InvalidQuery),
                },
                trigger: row.get(2)?,
                value: row.get(3)?,
            })
        })
        .context(DB_ERROR)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .context(DB_ERROR)
    }

    pub fn add_words(&mut self, input: &str) -> Result<usize> {
        ensure!(input.len() <= MAX_TEXT, "Use uma lista menor.");
        let mut words = input
            .split([',', '\r', '\n'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .peekable();
        ensure!(words.peek().is_some(), "Informe pelo menos uma palavra.");
        let tx = self.0.transaction().context(DB_ERROR)?;
        let mut insert = tx
            .prepare(
                "INSERT INTO vocabulary(kind,trigger,folded,value) VALUES(0,?1,?2,'')
             ON CONFLICT(folded) DO NOTHING",
            )
            .context(DB_ERROR)?;
        let mut added = 0;
        for word in words {
            let trigger = checked_trigger(word)?;
            added += insert
                .execute(params![trigger, key(&trigger)])
                .context(DB_ERROR)?;
        }
        drop(insert);
        tx.commit().context(DB_ERROR)?;
        Ok(added)
    }

    pub fn put_rule(&self, id: Option<i64>, kind: Kind, trigger: &str, value: &str) -> Result<()> {
        let trigger = checked_trigger(trigger)?;
        let value = match kind {
            Kind::Word => "",
            Kind::Replace => value.trim(),
            Kind::Snippet => value,
        };
        if kind != Kind::Word {
            ensure!(
                !value.trim().is_empty()
                    && value.len() <= 16 * 1024
                    && !value.chars().any(|c| c.is_control()
                        && !(kind == Kind::Snippet && matches!(c, '\t' | '\n' | '\r'))),
                "Informe um texto válido de até 16 KB."
            );
        }
        let sql = if id.is_some() {
            "UPDATE vocabulary SET kind=?1,trigger=?2,folded=?3,value=?4 WHERE id=?5"
        } else {
            "INSERT INTO vocabulary(kind,trigger,folded,value,id) VALUES(?1,?2,?3,?4,?5)"
        };
        let changed = self
            .0
            .execute(sql, params![kind as i64, trigger, key(&trigger), value, id])
            .map_err(|err| {
                if err.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) {
                    anyhow::anyhow!("Esta palavra ou frase já está cadastrada.")
                } else {
                    anyhow::anyhow!(DB_ERROR)
                }
            })?;
        ensure!(changed == 1, "Esta regra já foi excluída.");
        Ok(())
    }

    pub fn delete_rule(&self, id: i64) -> Result<()> {
        self.0
            .execute("DELETE FROM vocabulary WHERE id=?1", [id])
            .context(DB_ERROR)?;
        Ok(())
    }
}

pub fn hints(rules: &[Rule]) -> String {
    let mut words = Vec::new();
    let mut units = 0;
    // O motor interpreta vírgulas como separadores de termos.
    for rule in rules.iter().filter(|r| !r.trigger.contains(',')).take(100) {
        units += rule.trigger.encode_utf16().count() + if words.is_empty() { 0 } else { 2 };
        if units > 550 {
            break;
        }
        words.push(rule.trigger.as_str());
    }
    words.join(", ")
}

fn boundary(inside: char, mut outside: impl Iterator<Item = char>) -> bool {
    let word = |c: char| c.is_alphanumeric() || is_combining_mark(c);
    match outside.next() {
        Some('-' | '‐' | '‑' | '\'' | '’') if word(inside) => {
            !outside.next().is_some_and(word)
        }
        Some(c) => !word(c),
        None => true,
    }
}

fn index(rules: &[Rule]) -> BTreeMap<String, &Rule> {
    rules.iter().map(|r| (key(&r.trigger), r)).collect()
}

fn matches<'a>(index: &BTreeMap<String, &'a Rule>, text: &str) -> Vec<(usize, usize, &'a Rule)> {
    let mut found = Vec::new();
    let mut cursor = 0;
    let mut prefix = String::new();
    for (start, first) in text.char_indices() {
        if start < cursor || !boundary(first, text[..start].chars().rev()) {
            continue;
        }
        let mut best = None;
        prefix.clear();
        for (offset, c) in text[start..].char_indices() {
            prefix.extend(c.to_lowercase());
            // Na ordem alfabética, o primeiro termo >= prefixo revela se ainda existe uma frase maior.
            let Some((name, rule)) = index
                .range::<str, _>((Included(prefix.as_str()), Unbounded))
                .next()
            else {
                break;
            };
            if !name.starts_with(&prefix) {
                break;
            }
            let end = start + offset + c.len_utf8();
            if name == &prefix && boundary(c, text[end..].chars()) {
                best = Some((start, end, *rule));
            }
        }
        if let Some(hit) = best {
            cursor = hit.1;
            found.push(hit);
        }
    }
    found
}

pub fn preserves(rules: &[Rule], original: &str, candidate: &str) -> bool {
    if rules.is_empty() {
        return true;
    }
    let index = index(rules);
    let sequence = |text: &str| {
        matches(&index, &text.nfc().collect::<String>())
            .into_iter()
            .map(|(_, _, r)| &r.trigger)
    };
    sequence(original).eq(sequence(candidate))
}

pub fn expand(rules: &[Rule], text: &str, date: &str, time: &str) -> Result<String> {
    ensure!(
        text.len() <= MAX_TEXT && !text.contains('\0'),
        "Ditado inválido."
    );
    if rules.is_empty() {
        return Ok(text.to_owned());
    }
    let text: String = text.nfc().collect();
    let index = index(rules);
    let mut expanded = String::new();
    let mut cursor = 0;
    for (start, end, rule) in matches(&index, &text) {
        let before = &text[cursor..start];
        let standalone = rule.kind == Kind::Snippet
            && cursor == 0
            && before.trim().is_empty()
            && matches!(
                text[end..].trim(),
                "" | "." | "。" | "．" | "｡" | "︒" | "।" | "۔"
            );
        if !standalone {
            expanded.push_str(before);
        }
        match rule.kind {
            Kind::Word => expanded.push_str(&rule.trigger),
            Kind::Replace => expanded.push_str(&rule.value),
            Kind::Snippet => expanded.push_str(
                &rule
                    .value
                    .replace("{{data}}", date)
                    .replace("{{date}}", date)
                    .replace("{{hora}}", time)
                    .replace("{{time}}", time),
            ),
        }
        ensure!(
            expanded.len() <= MAX_TEXT,
            "O texto expandido é longo demais."
        );
        if standalone {
            return Ok(expanded);
        }
        cursor = end;
    }
    expanded.push_str(&text[cursor..]);
    ensure!(
        expanded.len() <= MAX_TEXT,
        "O texto expandido é longo demais."
    );
    Ok(expanded)
}
