use super::{History, fold};
use crate::chat::{Filter, Origin, Period, Scope, Source};
use anyhow::{Result, ensure};
use std::collections::HashSet;
use unicode_normalization::char::is_combining_mark;

#[cfg(test)]
mod tests;

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || is_combining_mark(c)
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c| !word_char(c))
        .filter(|word| !word.is_empty())
}

fn take(terms: &mut HashSet<&str>, group: &str) -> bool {
    let mut found = false;
    for word in group.split_ascii_whitespace() {
        found |= terms.remove(word);
    }
    found
}

fn specific(word: &str) -> bool {
    !matches!(
        word,
        "projeto" | "projetos" | "prazo" | "data" | "hora" | "horario" | "valor" | "entrega"
    )
}

#[derive(Clone, Copy)]
enum Tasks {
    Any,
    Pending,
}

impl Tasks {
    fn matches(self, text: &str) -> bool {
        text.contains("[ ]")
            || text.contains("a fazer")
            || words(text).any(|word| {
                matches!(
                    word,
                    "pendente" | "pendentes" | "pendencia" | "pendencias" | "preciso"
                )
            })
            || matches!(self, Self::Any)
                && (text.contains("[x]") || words(text).any(|w| matches!(w, "tarefa" | "tarefas")))
    }
}

// O texto enviado deve respeitar a mesma fronteira usada para pontuar.
// Nunca corte um valor numérico no meio, inclusive se tiver vírgula decimal.
fn window(text: &str, at: usize, limit: usize) -> &str {
    let start = text.floor_char_boundary(at);
    let end = text.floor_char_boundary(start + limit);
    let mut part = &text[start..end];
    if start > 0 && !text[..start].ends_with(char::is_whitespace) {
        part = part.trim_start_matches(|c: char| !c.is_whitespace());
    }
    if end < text.len() && !text[end..].starts_with(char::is_whitespace) {
        part = part.trim_end_matches(|c: char| !c.is_whitespace());
    }
    part.trim()
}

fn passage<'a>(
    title: &'a str,
    fields: [&'a str; 3],
    terms: &HashSet<&str>,
    tasks: Option<Tasks>,
) -> Option<(usize, &'a str)> {
    let fields = if fields.iter().all(|t| t.trim().is_empty()) {
        [title, "", ""]
    } else {
        fields
    };
    let title = fold(title);
    let title_hits: HashSet<_> = words(&title).filter(|w| terms.contains(w)).collect();
    let needs_topic = terms.iter().any(|w| specific(w)) && !title_hits.iter().any(|w| specific(w));
    let mut best = None;
    for field in fields {
        let text = field.trim();
        if terms.is_empty() && tasks.is_none() && !text.is_empty() {
            let summary = window(text, 0, 1000);
            if !summary.is_empty() {
                return Some((1, summary));
            }
        }
        // Sobrepor trechos preserva frases na divisa sem contar palavras cortadas.
        for at in (0..text.len()).step_by(700) {
            let excerpt = window(text, at, 1000);
            if excerpt.is_empty() {
                continue;
            }
            let normalized = fold(excerpt);
            if tasks.is_some_and(|t| !t.matches(&normalized) && !t.matches(&title)) {
                continue;
            }
            let hits: HashSet<_> = words(&normalized).filter(|w| terms.contains(w)).collect();
            if needs_topic && !hits.iter().any(|w| specific(w)) {
                continue;
            }
            let score = if terms.is_empty() {
                1 + usize::from(
                    normalized.contains("[ ]")
                        || (matches!(tasks, Some(Tasks::Any)) && normalized.contains("[x]")),
                )
            } else {
                2 * title_hits.union(&hits).count() + usize::from(!hits.is_empty())
            };
            let final_part = at + 1000 >= text.len();
            if score > 0
                && (score > best.map_or(0, |(s, _)| s)
                    || (final_part && at > 0 && best.is_some_and(|(s, _)| s == score)))
            {
                best = Some((score, excerpt));
            }
            if final_part {
                break;
            }
        }
    }
    best
}

impl History {
    pub fn chat_sources(&self, question: &str, filter: Filter) -> Result<Vec<Source>> {
        ensure!(
            question.len() <= 2048 && !question.trim().is_empty() && !question.contains('\0'),
            "Informe uma pergunta válida de até 2 KiB."
        );
        let question = fold(question);
        let mut terms: HashSet<_> = words(&question).collect();
        let today = terms.remove("hoje");
        let yesterday = terms.remove("ontem");
        let notes = take(&mut terms, "nota notas anotei anotacoes anotacao");
        let dictations = take(&mut terms, "ditei ditado ditados");
        let overview = take(
            &mut terms,
            "resumo resumir resuma resume sumarize disse falei escrevi",
        );
        let tasks = take(&mut terms, "tarefa tarefas");
        let pending = take(&mut terms, "pendente pendentes pendencia pendencias");
        let tasks = if pending {
            Some(Tasks::Pending)
        } else {
            tasks.then_some(Tasks::Any)
        };
        take(
            &mut terms,
            "a as ao aos o os da das de do dos e em com na nas no nos por para um uma
            eu me minha minhas meu meus esta essa este esse dessa desta isso sobre que qual quais
            quando onde quem quanto como sao foi tem fazer faca liste mostre diga recente recentes
            ultima ultimas ultimo ultimos selecionada selecionadas favor",
        );
        if terms.is_empty() && tasks.is_none() && !overview && !notes && !dictations {
            return Ok(Vec::new());
        }
        let only_notes = (filter.scope == Scope::All && notes != dictations).then_some(notes);
        let (min_days, max_days) = match filter.period {
            Period::All if today && yesterday => (Some(0), 1),
            Period::All if today => (Some(0), 0),
            Period::All if yesterday => (Some(1), 1),
            Period::All => (None, 0),
            Period::Today => (Some(0), 0),
            Period::Yesterday => (Some(1), 1),
            Period::Week => (Some(0), 6),
            Period::Month => (Some(0), 29),
        };
        let (folder, note) = match filter.scope {
            Scope::All => (None, None),
            Scope::Folder(id) => (Some(id), None),
            Scope::Note(id) => (None, Some(id)),
        };
        let mut stmt = self.0.prepare(
            "WITH RECURSIVE folders(id) AS (
                SELECT id FROM note_folders WHERE id=?1
                UNION SELECT f.id FROM note_folders f JOIN folders ON f.parent=folders.id
             ), records AS (
                SELECT 1 AS is_note,id,title,body,transcript,enhanced,created_at FROM notes
                WHERE (?1 IS NULL OR folder IN folders) AND (?2 IS NULL OR id=?2)
                UNION ALL
                SELECT 0,id,'',text,'','',created_at FROM dictations
                WHERE ?1 IS NULL AND ?2 IS NULL
             )
             SELECT is_note,id,title,body,transcript,enhanced,strftime('%d/%m/%Y %H:%M',created_at),unixepoch(created_at),
                 CASE WHEN is_note THEN coalesce((SELECT version FROM source_edits WHERE note=records.id),0)
                 ELSE coalesce((SELECT version FROM source_edits WHERE dictation=records.id),0) END
             FROM records
             WHERE (?5 IS NULL OR is_note=?5)
               AND (?3 IS NULL OR julianday(date('now','localtime')) - julianday(date(created_at))
                BETWEEN ?3 AND ?4)"
        )?;
        let mut rows = stmt.query(rusqlite::params![
            folder, note, min_days, max_days, only_notes
        ])?;
        let mut sources = Vec::new();
        while let Some(row) = rows.next()? {
            let title = row.get_ref(2)?.as_str()?;
            let title = &title[..title.floor_char_boundary(320)];
            let fields = [
                row.get_ref(3)?.as_str()?,
                row.get_ref(4)?.as_str()?,
                row.get_ref(5)?.as_str()?,
            ];
            let Some((score, excerpt)) = passage(title, fields, &terms, tasks) else {
                continue;
            };
            let id = row.get(1)?;
            let rank = (score, row.get::<_, i64>(7)?, id);
            let at = sources.partition_point(|(other, _)| *other >= rank);
            if at >= 5 {
                continue;
            }
            let (origin, title) = if row.get(0)? {
                let title = if title.trim().is_empty() {
                    "Sem título"
                } else {
                    title
                };
                (Origin::Note(id), title)
            } else {
                (Origin::Dictation(id), "Ditado")
            };
            let source = Source {
                origin,
                revision: row.get(8)?,
                title: title.into(),
                stamp: row.get(6)?,
                excerpt: excerpt.to_owned(),
            };
            sources.insert(at, (rank, source));
            sources.truncate(5);
        }
        Ok(sources.into_iter().map(|(_, source)| source).collect())
    }
}
