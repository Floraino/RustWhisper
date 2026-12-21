use super::*;

impl History {
    pub(super) fn init_recordings(&self) -> Result<()> {
        self.0.execute_batch(
            "CREATE TABLE IF NOT EXISTS recordings (
            dictation_id INTEGER PRIMARY KEY REFERENCES dictations(id) ON DELETE CASCADE,
            wav BLOB NOT NULL, expires INTEGER NOT NULL
        ); CREATE INDEX IF NOT EXISTS expiration ON recordings(expires);",
        )?;
        self.expire_recordings()?;
        Ok(())
    }

    pub fn recording(&self, id: i64) -> Result<Vec<u8>> {
        Ok(self.0.query_row("SELECT wav FROM recordings WHERE dictation_id=?1 AND expires>unixepoch() AND length(wav)<=?2",params![id,MAX_SAMPLES*2+44],|r|r.get(0))?)
    }

    pub fn replace(&self, id: i64, raw: &str, text: &str) -> Result<()> {
        Self::validate_pair(raw, text)?;
        let changed=self.0.execute(
            "UPDATE dictations SET text=?1, original=NULLIF(?2,?1)
             WHERE id=?3 AND EXISTS(SELECT 1 FROM recordings WHERE dictation_id=?3 AND expires>unixepoch())",
            params![text,raw,id])?;
        ensure!(changed == 1, "Esta gravação não está mais disponível.");
        Ok(())
    }

    pub fn expire_recordings(&self) -> Result<usize> {
        Ok(self
            .0
            .execute("DELETE FROM recordings WHERE expires<=unixepoch()", [])?)
    }

    pub fn clear_recordings(&self) -> Result<()> {
        self.0.execute("DELETE FROM recordings", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn only_accepted_audio_can_be_replayed_or_replaced() -> Result<()> {
        let mut h = History::open(Path::new(":memory:"))?;
        h.save("somente texto", 1000)?;
        let a = h.recent()?[0].id;
        assert!(!h.recent()?[0].has_audio);
        assert!(h.recording(a).is_err());
        assert!(h.replace(a, "outro", "Outro").is_err());
        let wav = crate::recordings::encode(&[0.1; 16000])?;
        for days in [0, 91] {
            assert!(
                h.save_with_audio("oi", "oi", 1000, Some((&wav, days)))
                    .is_err()
            );
        }
        assert!(
            h.save_with_audio("oi", "oi", 1000, Some((&[0; 8], 7)))
                .is_err()
        );
        h.save_with_audio("primeira versão", "Primeira versão", 1000, Some((&wav, 7)))?;
        let before = h.totals()?;
        assert_eq!(before.dictations, 2);
        let b = h.recent()?[0].id;
        assert!(h.recent()?[0].has_audio);
        assert_eq!(h.recording(b)?, wav);
        assert!(h.replace(b, "ok", "\0").is_err());
        h.replace(b, "outra", "Outra!")?;
        let rows = h.recent()?;
        assert_eq!(rows[0].text, "Outra!");
        assert_eq!(rows[0].original.as_deref(), Some("outra"));
        assert_eq!(rows[0].id, b);
        assert_eq!(h.recording(b)?, wav);
        h.delete(b)?;
        assert!(h.recording(b).is_err());
        assert_eq!(h.totals()?, before);
        Ok(())
    }

    #[test]
    fn expired_or_erased_audio_does_not_take_text_or_statistics_with_it() -> Result<()> {
        let mut h = History::open(Path::new(":memory:"))?;
        let wav = crate::recordings::encode(&[0.1; 16000])?;
        for days in [7, 90] {
            h.save_with_audio("um", "Um", 1000, Some((&wav, days)))?;
        }
        let a = h.recent()?[1].id;
        let b = h.recent()?[0].id;
        let lifetime: i64 = h.0.query_row(
            "SELECT expires-unixepoch() FROM recordings WHERE dictation_id=?1",
            [a],
            |r| r.get(0),
        )?;
        assert!((604795..=604800).contains(&lifetime));
        h.0.execute(
            "UPDATE recordings SET expires=unixepoch() WHERE dictation_id=?1",
            [a],
        )?;
        assert!(!h.recent()?[1].has_audio);
        assert!(h.recording(a).is_err());
        assert!(h.replace(a, "alterado", "alterado").is_err());
        assert_eq!(h.expire_recordings()?, 1);
        assert_eq!(h.recording(b)?, wav);
        h.clear_recordings()?;
        assert!(h.recording(b).is_err());
        assert!(h.recent()?.iter().all(|e| !e.has_audio && e.text == "Um"));
        assert_eq!(h.totals()?.words, 2);
        Ok(())
    }
}
