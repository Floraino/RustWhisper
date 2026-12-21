pub mod backup;
pub mod sources;
use crate::engine::{MAX_SAMPLES, RATE};
use anyhow::{Result, ensure};
use rusqlite::{Connection, params};
use std::path::Path;

pub mod chats;
pub mod insights;
pub mod meetings;
pub mod notes;
pub mod openwhispr;
mod recordings;
mod stats;
pub mod vocabulary;
pub use stats::{Day, Stats};

pub struct History(Connection);

pub struct Entry {
    pub id: i64,
    pub text: String,
    pub original: Option<String>,
    pub stamp: String,
    pub has_audio: bool,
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
            PRAGMA foreign_keys = ON;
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
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('dictations') WHERE name='original')",
            [],
            |row| row.get::<_, bool>(0),
        )? {
            db.execute_batch("ALTER TABLE dictations ADD COLUMN original TEXT")?;
        }
        let history = Self(db);
        history.init_notes()?;
        history.init_chats()?;
        history.init_meetings()?;
        history.init_insights()?;
        history.init_vocabulary()?;
        history.init_recordings()?;
        Ok(history)
    }

    pub fn local_clock(&self) -> Result<(String, String)> {
        Ok(self.0.query_row(
            "SELECT strftime('%d/%m/%Y','now','localtime'),strftime('%H:%M','now','localtime')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?)
    }

    pub fn save(&mut self, text: &str, duration_ms: u64) -> Result<()> {
        self.save_final(text, text, duration_ms)
    }

    pub fn save_final(&mut self, original: &str, text: &str, duration_ms: u64) -> Result<()> {
        self.save_with_audio(original, text, duration_ms, None)
    }

    fn validate_pair(original: &str, text: &str) -> Result<()> {
        ensure!(
            [original, text]
                .into_iter()
                .all(|s| s.len() <= 256 * 1024 && !s.trim().is_empty() && !s.contains('\0')),
            "Texto inválido para o histórico."
        );
        Ok(())
    }

    pub fn save_with_audio(
        &mut self,
        original: &str,
        text: &str,
        duration_ms: u64,
        audio: Option<(&[u8], u32)>,
    ) -> Result<()> {
        Self::validate_pair(original, text)?;
        if let Some((wav, days)) = audio {
            ensure!((1..=90).contains(&days), "Prazo inválido.");
            crate::recordings::validate(wav)?;
        }
        let max_ms = MAX_SAMPLES as u64 * 1_000 / RATE as u64;
        ensure!(
            (1..=max_ms).contains(&duration_ms),
            "Duração inválida para o histórico."
        );
        let words = original.split_whitespace().count();
        let tx = self.0.transaction()?;
        // Usar o dia do próprio registro evita divergência na virada da meia-noite.
        let day: String = tx.query_row(
            "INSERT INTO dictations (text,original) VALUES (?1,NULLIF(?2,?1)) RETURNING date(created_at)",
            params![text,original],
            |row| row.get(0),
        )?;
        if let Some((wav, days)) = audio {
            tx.execute("INSERT INTO recordings(dictation_id,wav,expires) VALUES (?1,?2,unixepoch()+?3*86400)",params![tx.last_insert_rowid(),wav,days])?;
        }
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
        self.search("", 0)
    }

    pub fn search(&self, q: &str, offset: usize) -> Result<Vec<Entry>> {
        ensure!(
            q.len() <= 256 * 1024 && !q.contains('\0'),
            "Pesquisa inválida."
        );
        let needle = fold(q);
        if !q.is_empty() && needle.is_empty() {
            return Ok(Vec::new());
        }
        // Com filtro, o deslocamento conta só os resultados que passaram pela normalização.
        let (sql_offset, mut skip_matches) = if needle.is_empty() {
            (offset, 0)
        } else {
            (0, offset)
        };
        let mut stmt = self.0.prepare(
            "SELECT id, text, strftime('%d/%m/%Y %H:%M', created_at),original,
              EXISTS(SELECT 1 FROM recordings WHERE dictation_id=dictations.id AND expires>unixepoch())
             FROM dictations ORDER BY created_at DESC, id DESC LIMIT -1 OFFSET ?1",
        )?;
        let mut rows = stmt.query([sql_offset])?;
        let mut entries = Vec::new();
        while let Some(row) = rows.next()? {
            let text = row.get_ref(1)?.as_str()?;
            let original = row.get_ref(3)?.as_str_or_null()?;
            if !needle.is_empty()
                && !fold(text).contains(&needle)
                && !original.is_some_and(|s| fold(s).contains(&needle))
            {
                continue;
            }
            if skip_matches > 0 {
                skip_matches -= 1;
                continue;
            }
            entries.push(Entry {
                id: row.get(0)?,
                text: text.to_owned(),
                stamp: row.get(2)?,
                original: original.map(str::to_owned),
                has_audio: row.get(4)?,
            });
            if entries.len() == 50 {
                break;
            }
        }
        Ok(entries)
    }
}

// O NOCASE do SQLite padrão não cobre as letras acentuadas do português.
pub(crate) fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| {
            Some(match c {
                'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' => 'i',
                'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
                'ú' | 'ù' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                '\u{300}'..='\u{303}' | '\u{308}' | '\u{327}' => return None,
                _ => c,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_text_and_original_share_one_record_and_one_count() -> Result<()> {
        let mut h = History::open(Path::new(":memory:"))?;
        for invalid in ["", " \n", "A\0B", &"z".repeat(262145)] {
            assert!(h.save_final(invalid, "certo", 1500).is_err());
            assert!(h.save_final("certo", invalid, 1500).is_err());
        }
        h.save_final(
            "minha assinatura",
            "Atenciosamente,\nEquipe do Projeto",
            1500,
        )?;
        let found = h.search("ASSINATURA", 0)?;
        assert_eq!(found[0].original.as_deref(), Some("minha assinatura"));
        assert_eq!(h.search("projeto", 0)?[0].id, found[0].id);
        assert_eq!(h.totals()?.words, 2);
        assert_eq!(h.totals()?.dictations, 1);
        h.delete(found[0].id)?;
        assert!(h.search("assinatura", 0)?.is_empty());
        assert!(h.search("projeto", 0)?.is_empty());
        assert_eq!(h.totals()?.words, 2);
        Ok(())
    }

    #[test]
    fn previous_database_and_new_originals_survive_reopening() -> Result<()> {
        let path = std::env::temp_dir().join(format!("rw-old-{}.sqlite", std::process::id()));
        std::fs::File::create_new(&path)?;
        Connection::open(&path)?.execute_batch("CREATE TABLE dictations(id INTEGER PRIMARY KEY AUTOINCREMENT,text TEXT NOT NULL,created_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))); INSERT INTO dictations(text) VALUES ('Um ditado anterior');")?;
        History::open(&path)?.save_final("bom dia", "Bom dia!", 1800)?;
        let rows = History::open(&path)?.recent()?;
        std::fs::remove_file(path)?;
        assert_eq!(rows[0].original.as_deref(), Some("bom dia"));
        assert_eq!(rows[1].text, "Um ditado anterior");
        assert!(rows[1].original.is_none());
        Ok(())
    }

    #[test]
    fn search_matches_literal_portuguese_text_beyond_the_latest_fifty() -> Result<()> {
        let mut history = History::open(Path::new(":memory:"))?;
        history.save("Ação de amanhã 10%_!", 1000)?;
        history.save("Ac\u{327}a\u{303}o e café", 1000)?;
        for i in 1..=52 {
            history.save(&format!("Lembrete {i}"), 1000)?;
        }
        let matches = history.search("ACAO", 0)?;
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[1].text, "Ação de amanhã 10%_!");
        assert_eq!(history.search("ação", 1)?[0].id, matches[1].id);
        assert_eq!(history.search("AMANHÃ", 0)?.len(), 1);
        assert_eq!(history.search("%_", 0)?.len(), 1);
        assert!(history.search("\u{301}", 0)?.is_empty());
        assert!(history.search("\0", 0).is_err());
        assert!(history.search(&"x".repeat(256 * 1024 + 1), 0).is_err());
        assert!(history.search("' OR 1=1 --", 0)?.is_empty());
        assert_eq!(history.search("", 50)?.len(), 4);
        assert!(history.search("", 54)?.is_empty());
        assert_eq!(history.search("", 52)?[0].id, matches[0].id);
        assert_eq!(history.search("LEMBRETE", 0)?.len(), 50);
        assert_eq!(history.search("LEMBRETE", 50)?[0].text, "Lembrete 2");
        assert!(history.search("LEMBRETE", 52)?.is_empty());
        Ok(())
    }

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
