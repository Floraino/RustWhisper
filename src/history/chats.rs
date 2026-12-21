use super::*;
use crate::chat::{Answer, Origin, Source};

fn current(db: &Connection, source: &Source) -> Result<bool> {
    ensure!(
        !source.excerpt.trim().is_empty()
            && source.excerpt.len() <= 1000
            && source.title.len() <= 320,
        "Fonte inválida."
    );
    let (sql,id)=match source.origin {
        Origin::Note(n)=>("SELECT EXISTS(SELECT 1 FROM notes WHERE id=?1 AND coalesce((SELECT version FROM source_edits WHERE note=?1),0)=?5 AND (instr(body,?2)>0 OR (trim(body||enhanced||transcript)='' AND instr(title,?2)>0) OR instr(enhanced,?2)>0 OR instr(transcript,?2)>0)
            AND strftime('%d/%m/%Y %H:%M',created_at)=?3 AND (instr(title,?4)=1 OR (?4='Sem título' AND trim(title)='')))",n),
        Origin::Dictation(d)=>("SELECT EXISTS(SELECT 1 FROM dictations WHERE id=?1 AND coalesce((SELECT version FROM source_edits WHERE dictation=?1),0)=?5 AND instr(text,?2)>0 AND strftime('%d/%m/%Y %H:%M',created_at)=?3 AND ?4='Ditado')",d)
    };
    Ok(db.query_row(
        sql,
        params![
            id,
            source.excerpt,
            source.stamp,
            source.title,
            source.revision
        ],
        |r| r.get(0),
    )?)
}

pub struct Conversation {
    pub id: i64,
    pub title: String,
    pub stamp: String,
}

pub struct Turn {
    pub question: String,
    pub answer: Answer,
    pub missing: bool,
}

impl History {
    pub(super) fn init_chats(&self) -> Result<()> {
        self.0.execute_batch(
            "CREATE TABLE IF NOT EXISTS chats (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                archived INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS turns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                chat INTEGER NOT NULL REFERENCES chats(id) ON DELETE CASCADE,
                question TEXT NOT NULL,
                answer TEXT NOT NULL,
                refs INTEGER NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
            );
            CREATE INDEX IF NOT EXISTS by_chat ON turns(chat);
            CREATE TABLE IF NOT EXISTS source_edits(
                note INTEGER UNIQUE REFERENCES notes(id) ON DELETE CASCADE,
                dictation INTEGER UNIQUE REFERENCES dictations(id) ON DELETE CASCADE,
                version INTEGER NOT NULL DEFAULT 1
            );
            CREATE TRIGGER IF NOT EXISTS note_edited AFTER UPDATE OF title,body,enhanced,transcript,folder ON notes
            WHEN NEW.title!=OLD.title OR NEW.body!=OLD.body OR NEW.enhanced!=OLD.enhanced OR
                 NEW.transcript!=OLD.transcript OR NEW.folder IS NOT OLD.folder
            BEGIN
                INSERT INTO source_edits(note) VALUES(NEW.id)
                ON CONFLICT(note) DO UPDATE SET version=version+1;
            END;
            CREATE TRIGGER IF NOT EXISTS dictation_edited AFTER UPDATE OF text ON dictations
            WHEN NEW.text!=OLD.text
            BEGIN
                INSERT INTO source_edits(dictation) VALUES(NEW.id)
                ON CONFLICT(dictation) DO UPDATE SET version=version+1;
            END;
            CREATE TABLE IF NOT EXISTS citations (
                revision INTEGER NOT NULL,
                turn INTEGER NOT NULL REFERENCES turns(id) ON DELETE CASCADE,
                note INTEGER REFERENCES notes(id) ON DELETE CASCADE,
                dictation INTEGER REFERENCES dictations(id) ON DELETE CASCADE,
                title TEXT NOT NULL, stamp TEXT NOT NULL, excerpt TEXT NOT NULL,
                CHECK((note IS NULL) != (dictation IS NULL))
            );
            CREATE INDEX IF NOT EXISTS by_turn ON citations(turn);
            CREATE INDEX IF NOT EXISTS by_note ON citations(note);
            CREATE INDEX IF NOT EXISTS by_dictation ON citations(dictation);",
        )?;
        Ok(())
    }

    pub fn dictation_text(&self, id: i64) -> Result<String> {
        Ok(self
            .0
            .query_row("SELECT text FROM dictations WHERE id=?1", [id], |r| {
                r.get(0)
            })?)
    }

    pub fn source_current(&self, source: &Source) -> Result<bool> {
        current(&self.0, source)
    }

    pub fn save_turn(&mut self, chat: Option<i64>, question: &str, answer: &Answer) -> Result<i64> {
        ensure!(
            question.len() <= 2048
                && answer.text.len() <= 8192
                && answer.sources.len() <= 5
                && (!answer.sources.is_empty() || answer.text == crate::chat::NO_EVIDENCE)
                && [question, &answer.text].iter().all(|s| !s.trim().is_empty()
                    && !s.contains(|c: char| c.is_control() && !matches!(c, '\t' | '\n' | '\r'))),
            "Pergunta ou resposta inválida."
        );
        let tx = self.0.transaction()?;
        let id = if let Some(id) = chat {
            id
        } else {
            tx.execute("INSERT INTO chats DEFAULT VALUES", [])?;
            tx.last_insert_rowid()
        };
        tx.execute(
            "INSERT INTO turns(chat,question,answer,refs) VALUES(?1,?2,?3,?4)",
            params![id, question, answer.text, answer.sources.len()],
        )?;
        let turn = tx.last_insert_rowid();
        for source in &answer.sources {
            ensure!(
                current(&tx, source)?,
                "Uma fonte mudou. Faça a pergunta novamente."
            );
            let (note, dictation) = match source.origin {
                Origin::Note(n) => (Some(n), None),
                Origin::Dictation(d) => (None, Some(d)),
            };
            tx.execute("INSERT INTO citations(turn,note,dictation,title,stamp,excerpt,revision) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![turn,note,dictation,source.title,source.stamp,source.excerpt,source.revision])?;
        }
        tx.commit()?;
        Ok(id)
    }

    pub fn chats(&self, query: &str, archived: bool) -> Result<Vec<Conversation>> {
        let needle = fold(query.trim());
        let mut stmt = self.0.prepare(
            "SELECT cid,substr(first.question,1,80),strftime('%d/%m/%Y %H:%M',last.created_at)
             FROM (SELECT chat AS cid,min(id) AS start,max(id) AS last_id FROM turns GROUP BY chat)
             JOIN chats c ON c.id=cid
             JOIN turns first ON first.id=start JOIN turns last ON last.id=last_id
             WHERE c.archived=?1 ORDER BY last.id DESC",
        )?;
        let mut search = self
            .0
            .prepare("SELECT question,answer FROM turns WHERE chat=?1")?;
        let mut chats = Vec::new();
        let mut rows = stmt.query([archived])?;
        while let Some(row) = rows.next()? {
            let id = row.get(0)?;
            if !needle.is_empty() {
                let mut items = search.query([id])?;
                let mut found = false;
                while let Some(turn) = items.next()? {
                    if fold(turn.get_ref(0)?.as_str()?).contains(&needle)
                        || fold(turn.get_ref(1)?.as_str()?).contains(&needle)
                    {
                        found = true;
                        break;
                    }
                }
                if !found {
                    continue;
                }
            }
            chats.push(Conversation {
                id,
                title: row.get(1)?,
                stamp: row.get(2)?,
            });
        }
        Ok(chats)
    }

    pub fn archive_chat(&self, id: i64, archived: bool) -> Result<()> {
        ensure!(
            self.0.execute(
                "UPDATE chats SET archived=?2 WHERE id=?1",
                params![id, archived]
            )? == 1,
            "Conversa indisponível."
        );
        Ok(())
    }

    pub fn delete_chat(&self, id: i64) -> Result<()> {
        ensure!(
            self.0.execute("DELETE FROM chats WHERE id=?1", [id])? == 1,
            "Conversa indisponível."
        );
        Ok(())
    }

    pub fn delete_note_and_chats(&mut self, id: i64) -> Result<()> {
        let tx = self.0.transaction()?;
        tx.execute(
            "DELETE FROM chats WHERE id IN (
            SELECT t.chat FROM citations c JOIN turns t ON t.id=c.turn WHERE c.note=?1)",
            [id],
        )?;
        ensure!(
            tx.execute("DELETE FROM notes WHERE id=?1", [id])? == 1,
            "Nota indisponível."
        );
        tx.commit()?;
        Ok(())
    }

    pub fn turns(&self, id: i64) -> Result<Vec<Turn>> {
        let mut stmt = self
            .0
            .prepare("SELECT id,question,answer,refs FROM turns WHERE chat=?1 ORDER BY id")?;
        let mut refs = self.0.prepare(
            "SELECT note,dictation,title,stamp,excerpt,revision FROM citations WHERE turn=?1 ORDER BY rowid",
        )?;
        let mut rows = stmt.query([id])?;
        let mut turns = Vec::new();
        while let Some(row) = rows.next()? {
            let sources = refs
                .query_map([row.get::<_, i64>(0)?], |r| {
                    Ok(Source {
                        revision: r.get(5)?,
                        origin: match r.get::<_, Option<i64>>(0)? {
                            Some(n) => Origin::Note(n),
                            None => Origin::Dictation(r.get(1)?),
                        },
                        title: r.get(2)?,
                        stamp: r.get(3)?,
                        excerpt: r.get(4)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            turns.push(Turn {
                question: row.get(1)?,
                missing: row.get::<_, usize>(3)? != sources.len(),
                answer: Answer {
                    text: row.get(2)?,
                    sources,
                },
            });
        }
        Ok(turns)
    }
}

#[cfg(test)]
mod tests;
