use super::*;
#[cfg(test)]
mod tests;
use crate::correction::chat::valid_text;

pub struct Record {
    pub note: notes::Note,
    pub labels: Vec<String>,
    pub summary: String,
    pub template: String,
    pub stale: bool,
}

fn name_ok(name: &str) -> bool {
    valid_text(name, 80)
        && name.trim() == name
        && !name.contains(['·', '[', ']'])
        && !name.contains(char::is_control)
}

impl Record {
    pub fn transcript(&self) -> String {
        self.note
            .transcript
            .lines()
            .zip(&self.labels)
            .map(|(line, name)| {
                if !name.is_empty()
                    && let Some((stamp, tail)) = line.split_once("] ")
                    && let Some((_, speech)) = tail.split_once(" · ")
                {
                    return format!("{stamp}] {name} · {speech}");
                }
                line.to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn relabel(&self, index: usize, name: &str, group: bool) -> Result<Vec<String>> {
        let name = name.trim();
        ensure!(
            index < self.labels.len() && name_ok(name),
            "Informe um nome válido."
        );
        let old = &self.labels[index];
        let mut next = self.labels.clone();
        for (i, label) in next.iter_mut().enumerate() {
            if i == index || (group && !old.is_empty() && label == old) {
                *label = name.into();
            }
        }
        Ok(next)
    }
}

impl History {
    pub(super) fn init_insights(&self) -> Result<()> {
        self.0.execute_batch(
            "CREATE TABLE IF NOT EXISTS meeting_details(
            note INTEGER PRIMARY KEY REFERENCES meetings(note) ON DELETE CASCADE,
            labels TEXT NOT NULL DEFAULT '[]',
            summary TEXT NOT NULL DEFAULT '',
            template TEXT NOT NULL DEFAULT '',
            stale INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS meeting_templates(name TEXT PRIMARY KEY,instructions TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS meeting_questions(
            note INTEGER NOT NULL REFERENCES meetings(note) ON DELETE CASCADE,
            question TEXT NOT NULL, answer TEXT NOT NULL, sources TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS questions_by_note ON meeting_questions(note);
        CREATE TRIGGER IF NOT EXISTS outdated_summary AFTER UPDATE OF body ON notes
        WHEN new.body<>old.body BEGIN UPDATE meeting_details SET stale=1 WHERE note=new.id; END;",
        )?;
        Ok(())
    }

    pub fn insight(&self, id: i64) -> Result<Record> {
        let note = self.note(id)?;
        let (json,summary,template,stale):(String,_,_,_)=self.0.query_row(
            "SELECT coalesce(labels,'[]'),coalesce(summary,''),coalesce(template,''),coalesce(stale,0)
             FROM meetings LEFT JOIN meeting_details USING(note) WHERE note=?1 AND status<>0",[id],
             |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
        let mut labels: Vec<String> = serde_json::from_str(&json)?;
        let n = note.transcript.lines().count();
        if labels.is_empty() {
            labels.resize(n, String::new());
        }
        ensure!(labels.len() == n, "Quantidade de falas inválida.");
        Ok(Record {
            note,
            labels,
            summary,
            template,
            stale,
        })
    }

    pub fn speakers(&self, id: i64, labels: &[String]) -> Result<()> {
        let rec = self.insight(id)?;
        let mut people = std::collections::HashSet::new();
        for name in labels.iter().filter(|s| !s.is_empty()) {
            ensure!(name_ok(name), "Nome inválido.");
            people.insert(name);
        }
        ensure!(
            people.len() <= 8,
            "São permitidos até oito participantes. Junte dois nomes para liberar espaço."
        );
        ensure!(
            labels.len() == rec.labels.len(),
            "Quantidade de falas inválida."
        );
        if labels != rec.labels {
            self.0.execute(
                "INSERT INTO meeting_details(note,labels) VALUES(?1,?2)
                ON CONFLICT(note) DO UPDATE SET labels=excluded.labels,stale=1",
                params![id, serde_json::to_string(labels)?],
            )?;
        }
        Ok(())
    }
}

pub struct Reply {
    pub question: String,
    pub answer: String,
    pub sources: Vec<usize>,
}

impl History {
    pub fn save_minutes(&self, id: i64, template: &str, summary: &str) -> Result<()> {
        ensure!(
            valid_text(summary, 128 * 1024)
                && valid_text(template, 320)
                && !template.contains(char::is_control),
            "Resumo ou modelo inválido."
        );
        self.insight(id)?;
        self.0.execute("INSERT INTO meeting_details(note,template,summary) VALUES(?1,?2,?3)
            ON CONFLICT(note) DO UPDATE SET template=excluded.template,summary=excluded.summary,stale=0",
            params![id,template,summary])?;
        Ok(())
    }

    pub fn toggle_task(&self, id: i64, index: usize) -> Result<()> {
        let rec = self.insight(id)?;
        let mut lines: Vec<_> = rec.summary.split('\n').collect();
        let Some(line) = lines.get_mut(index) else {
            anyhow::bail!("Tarefa ausente.")
        };
        let mark = if line.starts_with("- [ ] ") {
            "x"
        } else if line.starts_with("- [x] ") {
            " "
        } else {
            anyhow::bail!("Tarefa inválida.")
        };
        let mut changed = line.to_string();
        changed.replace_range(3..4, mark);
        *line = &changed;
        self.0.execute(
            "UPDATE meeting_details SET summary=?1 WHERE note=?2",
            params![lines.join("\n"), id],
        )?;
        Ok(())
    }

    pub fn answer(&self, id: i64, question: &str, answer: &str, sources: &[usize]) -> Result<()> {
        crate::correction::chat::validate_question(question)?;
        let size = self.insight(id)?.labels.len();
        ensure!(
            valid_text(answer, 8192)
                && (sources.is_empty() == (answer == crate::chat::NO_EVIDENCE))
                && sources.len() <= 8
                && sources
                    .iter()
                    .enumerate()
                    .all(|(i, n)| *n < size && !sources[..i].contains(n)),
            "Resposta ou referências inválidas."
        );
        self.0.execute(
            "INSERT INTO meeting_questions(note,question,answer,sources) VALUES(?1,?2,?3,?4)",
            params![id, question, answer, serde_json::to_string(sources)?],
        )?;
        Ok(())
    }

    pub fn questions(&self, id: i64) -> Result<Vec<Reply>> {
        let mut q=self.0.prepare("SELECT question,answer,sources FROM meeting_questions WHERE note=?1 ORDER BY rowid DESC LIMIT 50")?;
        let mut rows = q.query([id])?;
        let mut result = Vec::new();
        while let Some(row) = rows.next()? {
            result.push(Reply {
                question: row.get(0)?,
                answer: row.get(1)?,
                sources: serde_json::from_str(&row.get::<_, String>(2)?)?,
            });
        }
        Ok(result)
    }

    pub fn clear_questions(&self, id: i64) -> Result<()> {
        self.0
            .execute("DELETE FROM meeting_questions WHERE note=?1", [id])?;
        Ok(())
    }
}

impl History {
    pub fn templates(&self) -> Result<Vec<(String, String)>> {
        let mut q = self.0.prepare(
            "SELECT name,instructions FROM meeting_templates ORDER BY name COLLATE NOCASE",
        )?;
        Ok(q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn put_template(&self, name: &str, instructions: &str) -> Result<()> {
        use crate::correction::minutes;
        minutes::validate_template(name, instructions)?;
        ensure!(
            !minutes::TEMPLATES.iter().any(|t| fold(t) == fold(name)),
            "Esse nome já é de um modelo padrão."
        );
        self.0.execute(
            "INSERT INTO meeting_templates(name,instructions) VALUES(?1,?2)
            ON CONFLICT(name) DO UPDATE SET instructions=excluded.instructions",
            params![name, instructions],
        )?;
        Ok(())
    }

    pub fn delete_template(&self, name: &str) -> Result<()> {
        self.0
            .execute("DELETE FROM meeting_templates WHERE name=?1", [name])?;
        Ok(())
    }

    pub fn is_meeting(&self, id: i64) -> Result<bool> {
        Ok(self.0.query_row(
            "SELECT EXISTS(SELECT 1 FROM meetings WHERE note=?1)",
            [id],
            |r| r.get(0),
        )?)
    }
}
