use super::*;
use anyhow::Context;
use rusqlite::{OptionalExtension, Row};
mod import;

pub struct Folder {
    pub id: i64,
    pub parent: Option<i64>,
    pub name: String,
}

pub struct Summary {
    pub id: i64,
    pub folder: Option<i64>,
    pub title: String,
    pub stamp: String,
}

pub struct Note {
    pub id: i64,
    pub folder: Option<i64>,
    pub title: String,
    pub body: String,
    pub enhanced: String,
    pub transcript: String,
    pub suggestion: String,
    pub created: String,
}

fn note_from_row(row: &Row<'_>) -> rusqlite::Result<Note> {
    Ok(Note {
        folder: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        enhanced: row.get(3)?,
        transcript: row.get(4)?,
        suggestion: row.get(5)?,
        created: row.get(6)?,
        id: row.get(7)?,
    })
}

fn validate_text(text: &str) -> Result<()> {
    ensure!(
        text.len() <= 2 * 1024 * 1024 && !text.contains('\0'),
        "A nota excede 2 MB ou contém texto inválido."
    );
    Ok(())
}

fn validate_line(text: &str, limit: usize) -> Result<()> {
    ensure!(
        text.chars().count() <= limit && !text.contains(char::is_control),
        "Nome ou título inválido."
    );
    Ok(())
}

fn folder_name(name: &str) -> Result<&str> {
    let name = name.trim();
    ensure!(!name.is_empty(), "Informe o nome da pasta.");
    validate_line(name, 128)?;
    Ok(name)
}

impl History {
    pub(super) fn init_notes(&self) -> Result<()> {
        self.0.execute_batch(
            "CREATE TABLE IF NOT EXISTS note_folders (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                parent INTEGER REFERENCES note_folders(id),
                name TEXT NOT NULL,
                origin TEXT UNIQUE
             );
             CREATE UNIQUE INDEX IF NOT EXISTS sibling_names ON note_folders(ifnull(parent,0), name COLLATE NOCASE);
             CREATE TABLE IF NOT EXISTS notes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                folder INTEGER REFERENCES note_folders(id),
                title TEXT NOT NULL DEFAULT '',
                body TEXT NOT NULL,
                enhanced TEXT NOT NULL DEFAULT '',
                transcript TEXT NOT NULL DEFAULT '',
                suggestion TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
             );
             CREATE INDEX IF NOT EXISTS notes_updated ON notes(updated_at DESC, id DESC);
             CREATE INDEX IF NOT EXISTS dictations_created ON dictations(created_at DESC, id DESC);
             CREATE TABLE IF NOT EXISTS imports (source TEXT PRIMARY KEY) WITHOUT ROWID;"
        )?;
        Ok(())
    }

    pub fn folders(&self) -> Result<Vec<Folder>> {
        let mut stmt=self.0.prepare("SELECT f.id,f.parent,f.name FROM note_folders f
            LEFT JOIN note_folders p ON f.parent=p.id
            ORDER BY coalesce(p.name,f.name) COLLATE NOCASE,f.parent IS NOT NULL,f.name COLLATE NOCASE")?;
        Ok(stmt
            .query_map([], |r| {
                Ok(Folder {
                    id: r.get(0)?,
                    parent: r.get(1)?,
                    name: r.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_folder(&self, parent: Option<i64>, name: &str) -> Result<i64> {
        let name = folder_name(name)?;
        Ok(self.0.query_row("INSERT INTO note_folders(parent,name)
            SELECT ?1,?2 WHERE ?1 IS NULL OR EXISTS(SELECT 1 FROM note_folders WHERE id=?1 AND parent IS NULL)
            RETURNING id",params![parent,name], |r|r.get(0))?)
    }

    pub fn rename_folder(&self, id: i64, name: &str) -> Result<()> {
        ensure!(
            self.0.execute(
                "UPDATE note_folders SET name=?1 WHERE id=?2",
                params![folder_name(name)?, id]
            )? == 1,
            "Pasta indisponível."
        );
        Ok(())
    }

    pub fn delete_folder(&self, id: i64) -> Result<()> {
        ensure!(
            self.0
                .execute("DELETE FROM note_folders WHERE id=?1", [id])?
                == 1,
            "Pasta indisponível."
        );
        Ok(())
    }

    pub fn notes(&self, query: &str) -> Result<Vec<Summary>> {
        ensure!(
            query.len() <= 4096 && !query.contains('\0'),
            "Busca inválida."
        );
        let needle = fold(query);
        let fields = if needle.is_empty() {
            ""
        } else {
            ",body,enhanced,transcript,suggestion"
        };
        let mut stmt=self.0.prepare(&format!("SELECT id,folder,title,strftime('%d/%m/%Y %H:%M',updated_at){fields} FROM notes ORDER BY updated_at DESC,id DESC"))?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(r) = rows.next()? {
            let title: String = r.get(2)?;
            if !needle.is_empty() && !fold(&title).contains(&needle) {
                let mut found = false;
                for i in 4..8 {
                    if fold(r.get_ref(i)?.as_str()?).contains(&needle) {
                        found = true;
                        break;
                    }
                }
                if !found {
                    continue;
                }
            }
            out.push(Summary {
                id: r.get(0)?,
                folder: r.get(1)?,
                title,
                stamp: r.get(3)?,
            });
        }
        Ok(out)
    }

    pub fn create_note(&self, folder: Option<i64>, body: &str) -> Result<Note> {
        let title: String = body
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .filter(|c| !c.is_control())
            .take(64)
            .collect();
        self.insert_note(folder, &title, body)
    }

    pub fn create_media_note(&self, folder: Option<i64>, title: &str, body: &str) -> Result<Note> {
        ensure!(!title.trim().is_empty(), "Informe o título da nota.");
        ensure!(!body.trim().is_empty(), "A transcrição está vazia.");
        validate_line(title, 1024)?;
        self.insert_note(folder, title, body)
    }

    fn insert_note(&self, folder: Option<i64>, title: &str, body: &str) -> Result<Note> {
        validate_text(body)?;
        self.0
            .query_row(
                "INSERT INTO notes(folder,title,body)
                 SELECT ?1,?2,?3 WHERE ?1 IS NULL OR EXISTS(SELECT 1 FROM note_folders WHERE id=?1)
                 RETURNING folder,title,body,enhanced,transcript,suggestion,
                           strftime('%d/%m/%Y %H:%M',created_at),id",
                params![folder, title, body],
                note_from_row,
            )
            .optional()?
            .context("A pasta escolhida não existe mais.")
    }

    pub fn note(&self, id: i64) -> Result<Note> {
        Ok(self.0.query_row(
            "SELECT folder,title,body,enhanced,transcript,suggestion,
                    strftime('%d/%m/%Y %H:%M',created_at),id FROM notes WHERE id=?1",
            [id],
            note_from_row,
        )?)
    }

    pub fn save_note(&self, n: &Note) -> Result<()> {
        validate_line(&n.title, 1024)?;
        validate_text(&n.body)?;
        validate_text(&n.suggestion)?;
        ensure!(self.0.execute("UPDATE notes SET folder=?1,title=?2,body=?3,suggestion=?4,updated_at=datetime('now','localtime') WHERE id=?5",
            params![n.folder,n.title,n.body,n.suggestion,n.id])?==1,"A nota não existe mais.");
        Ok(())
    }

    pub fn delete_note(&self, id: i64) -> Result<()> {
        ensure!(
            self.0.execute("DELETE FROM notes WHERE id=?1", [id])? == 1,
            "A nota não existe mais."
        );
        Ok(())
    }
}

#[cfg(test)]
mod import_tests;
#[cfg(test)]
mod tests;
