use crate::engine::{MAX_SAMPLES, RATE};
use anyhow::{Result, ensure};
use rusqlite::{Connection, params};
use std::path::Path;

pub struct History(Connection);

pub struct Entry {
    pub id: i64,
    pub text: String,
    pub stamp: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub words: u64,
    pub dictations: u64,
    pub duration_ms: u64,
}

impl History {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch(
            "PRAGMA secure_delete = ON;
            CREATE TABLE IF NOT EXISTS dictations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                text TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
            );
            CREATE TABLE IF NOT EXISTS daily_totals (
                day TEXT PRIMARY KEY,
                words INTEGER NOT NULL,
                dictations INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL
            );",
        )?;
        Ok(Self(db))
    }

    pub fn save(&mut self, text: &str, duration_ms: u64) -> Result<()> {
        ensure!(
            text.len() <= 256 * 1024 && !text.trim().is_empty() && !text.contains('\0'),
            "Texto inválido para o histórico."
        );
        let max_ms = MAX_SAMPLES as u64 * 1_000 / RATE as u64;
        ensure!(
            (1..=max_ms).contains(&duration_ms),
            "Duração inválida para o histórico."
        );
        let words = text.split_whitespace().count();
        let tx = self.0.transaction()?;
        // Usar o dia do próprio registro evita divergência na virada da meia-noite.
        let day: String = tx.query_row(
            "INSERT INTO dictations (text) VALUES (?1) RETURNING date(created_at)",
            [text],
            |row| row.get(0),
        )?;
        tx.execute(
            "INSERT INTO daily_totals (day, words, dictations, duration_ms)
             VALUES (?1, ?2, 1, ?3)
             ON CONFLICT(day) DO UPDATE SET
                words = words + excluded.words,
                dictations = dictations + 1,
                duration_ms = duration_ms + excluded.duration_ms",
            params![day, words, duration_ms],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn delete(&mut self, id: i64) -> Result<()> {
        self.0
            .execute("DELETE FROM dictations WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn totals(&self) -> Result<Totals> {
        Ok(self.0.query_row(
            "SELECT coalesce(sum(words), 0), coalesce(sum(dictations), 0),
                    coalesce(sum(duration_ms), 0)
             FROM daily_totals",
            [],
            |row| {
                Ok(Totals {
                    words: row.get(0)?,
                    dictations: row.get(1)?,
                    duration_ms: row.get(2)?,
                })
            },
        )?)
    }

    pub fn recent(&self) -> Result<Vec<Entry>> {
        let mut stmt = self.0.prepare(
            "SELECT id, text, strftime('%d/%m/%Y %H:%M', created_at)
             FROM dictations ORDER BY id DESC LIMIT 50",
        )?;
        let entries = stmt.query_map([], |row| {
            Ok(Entry {
                id: row.get(0)?,
                text: row.get(1)?,
                stamp: row.get(2)?,
            })
        })?;
        Ok(entries.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_dictation_survives_reopening() -> Result<()> {
        let path = std::env::temp_dir().join(format!("rustwhisper-{}.sqlite", std::process::id()));
        std::fs::File::create_new(&path)?;
        let text = "O balão d'água subiu.";
        History::open(&path)?.save(text, 1_200)?;
        let entries = History::open(&path)?.recent()?;
        std::fs::remove_file(path)?;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].text, text);
        let stamp = entries[0].stamp.replace(|c: char| c.is_ascii_digit(), "0");
        assert_eq!(stamp, "00/00/0000 00:00");
        Ok(())
    }

    #[test]
    fn counts_each_dictation_once_and_words_by_whitespace() -> Result<()> {
        let mut history = History::open(Path::new(":memory:"))?;
        assert_eq!(history.totals()?, Totals::default());
        history.save("um   dois\ttrês\nquatro.", 1_000)?;
        history.save("d'água azul-claro", 2_250)?;
        assert_eq!(
            history.totals()?,
            Totals {
                words: 6,
                dictations: 2,
                duration_ms: 3_250
            }
        );
        Ok(())
    }

    #[test]
    fn deleting_a_text_preserves_totals_and_other_entries() -> Result<()> {
        let mut history = History::open(Path::new(":memory:"))?;
        history.save("Excluir este", 1_000)?;
        let id = history.recent()?[0].id;
        let before = history.totals()?;
        history.delete(id)?;
        assert!(history.recent()?.is_empty());
        assert_eq!(history.totals()?, before);
        history.save("Manter", 500)?;
        history.delete(id)?;
        let remaining = history.recent()?;
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].text, "Manter");
        assert_eq!(history.totals()?.dictations, 2);
        Ok(())
    }

    #[test]
    fn rejects_bad_text_and_durations_without_changing_history() -> Result<()> {
        let mut history = History::open(Path::new(":memory:"))?;
        for text in ["", " \n\t ", "um\0dois", &"a".repeat(256 * 1024 + 1)] {
            assert!(history.save(text, 1_000).is_err());
        }
        for duration in [0, 600_001, u64::MAX] {
            assert!(history.save("Teste", duration).is_err());
        }
        assert!(history.recent()?.is_empty());
        assert_eq!(history.totals()?, Totals::default());
        history.save("Teste", 600_000)?;
        Ok(())
    }

    #[test]
    fn recent_lists_the_latest_fifty_without_erasing_older_text() -> Result<()> {
        let mut history = History::open(Path::new(":memory:"))?;
        for i in 1..=51 {
            history.save(&format!("Teste {i}"), 500)?;
        }
        let entries = history.recent()?;
        assert_eq!(entries.len(), 50);
        assert_eq!(entries[0].text, "Teste 51");
        assert_eq!(entries[49].text, "Teste 2");
        history.delete(entries[0].id)?;
        assert_eq!(history.recent()?[49].text, "Teste 1");
        assert_eq!(history.totals()?.dictations, 51);
        Ok(())
    }
}
