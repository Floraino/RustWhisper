use super::*;
use crate::recordings;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status {
    Active,
    Completed,
    Interrupted,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Channel {
    Mic,
    Pc,
}

impl Channel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mic => "Microfone",
            Self::Pc => "PC",
        }
    }
}

pub struct Meeting {
    pub note: i64,
    pub title: String,
    pub stamp: String,
    pub status: Status,
    pub seconds: u64,
}

pub struct Clip {
    pub id: i64,
    pub at: u64,
    pub channel: Channel,
}

pub fn elapsed(seconds: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

impl History {
    pub(super) fn init_meetings(&self) -> Result<()> {
        self.0.execute_batch(
            "CREATE TABLE IF NOT EXISTS meetings(
             note INTEGER PRIMARY KEY REFERENCES notes(id) ON DELETE CASCADE,
             status INTEGER NOT NULL DEFAULT 0,
             seconds INTEGER NOT NULL DEFAULT 0,
             days INTEGER NOT NULL CHECK(days BETWEEN 0 AND 90)
           );
           CREATE TABLE IF NOT EXISTS meeting_clips(
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             note INTEGER NOT NULL REFERENCES meetings(note) ON DELETE CASCADE,
             offset_s INTEGER NOT NULL,
             pc INTEGER NOT NULL,
             wav BLOB NOT NULL,
             expires INTEGER NOT NULL
           );
           CREATE TRIGGER IF NOT EXISTS protect_live_meeting BEFORE DELETE ON notes
           WHEN EXISTS(SELECT 1 FROM meetings WHERE note=OLD.id AND status=0)
           BEGIN SELECT RAISE(ABORT,'Reunião ativa'); END;
           CREATE INDEX IF NOT EXISTS clips_by_meeting ON meeting_clips(note);
           CREATE INDEX IF NOT EXISTS clips_expire ON meeting_clips(expires);",
        )?;
        Ok(())
    }

    // Só o controlador principal faz recuperação. Outras conexões leem a nota ao vivo.
    pub fn recover_meetings(&self) -> Result<()> {
        self.0
            .execute("UPDATE meetings SET status=2 WHERE status=0", [])?;
        Ok(())
    }

    pub fn begin_meeting(&mut self, title: &str, folder: Option<i64>, days: u32) -> Result<i64> {
        let title = title.trim();
        ensure!(
            !title.is_empty()
                && title.len() <= 320
                && !title.contains(char::is_control)
                && days <= 90,
            "Título ou prazo inválido."
        );
        let tx = self.0.transaction()?;
        tx.execute(
            "INSERT INTO notes(title,folder,body) VALUES (?1,?2,'')",
            params![title, folder],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO meetings(note,days) VALUES(?1,?2)",
            params![id, days],
        )?;
        tx.commit()?;
        Ok(id)
    }

    pub fn meetings(&self) -> Result<Vec<Meeting>> {
        let mut q = self.0.prepare(
            "SELECT n.id,n.title,strftime('%d/%m/%Y %H:%M',n.created_at),m.seconds,m.status
        FROM meetings m JOIN notes n ON n.id=m.note ORDER BY n.id DESC",
        )?;
        Ok(q.query_map([], |r| {
            Ok(Meeting {
                note: r.get(0)?,
                title: r.get(1)?,
                stamp: r.get(2)?,
                seconds: r.get(3)?,
                status: match r.get::<_, i64>(4)? {
                    0 => Status::Active,
                    1 => Status::Completed,
                    _ => Status::Interrupted,
                },
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
    }

    pub fn meeting_chunk(
        &mut self,
        id: i64,
        seconds: u64,
        at: u64,
        channel: Channel,
        text: &str,
        samples: &[f32],
    ) -> Result<()> {
        let text = text.trim();
        ensure!(
            at <= seconds
                && text.len() <= 16384
                && !text.contains(|c: char| c.is_control() && !c.is_whitespace()),
            "Trecho inválido."
        );
        let tx = self.0.transaction()?;
        let days: u32 = tx.query_row(
            "UPDATE meetings SET seconds=max(seconds,?1) WHERE note=?2 AND status=0 RETURNING days",
            params![seconds, id],
            |r| r.get(0),
        )?;
        if !text.is_empty() {
            let line = format!(
                "[{}] {} · {}",
                elapsed(at),
                channel.label(),
                text.split_whitespace().collect::<Vec<_>>().join(" ")
            );
            tx.execute("UPDATE notes SET transcript=transcript || CASE WHEN transcript='' THEN '' ELSE char(10) END || ?1,
              updated_at=datetime('now','localtime') WHERE id=?2",params![line,id])?;
        }
        if days > 0 && !samples.is_empty() {
            let wav = recordings::encode(samples)?;
            tx.execute("INSERT INTO meeting_clips(note,offset_s,pc,wav,expires) VALUES(?1,?2,?3,?4,unixepoch()+?5*86400)",
                params![id,at,channel==Channel::Pc,wav,days])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn meeting_clips(&self, note: i64) -> Result<Vec<Clip>> {
        let mut q=self.0.prepare("SELECT id,offset_s,pc FROM meeting_clips WHERE note=?1 AND expires>unixepoch() ORDER BY offset_s,id")?;
        Ok(q.query_map([note], |r| {
            Ok(Clip {
                id: r.get(0)?,
                at: r.get(1)?,
                channel: if r.get(2)? { Channel::Pc } else { Channel::Mic },
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
    }

    pub fn end_meeting(&self, note: i64, seconds: u64, interrupted: bool) -> Result<()> {
        ensure!(
            self.0.execute(
                "UPDATE meetings SET seconds=max(seconds,?1),status=?2 WHERE note=?3 AND status=0",
                params![seconds, if interrupted { 2 } else { 1 }, note]
            )? == 1,
            "Reunião indisponível."
        );
        Ok(())
    }
    pub fn meeting_audio(&self, id: i64) -> Result<Vec<u8>> {
        Ok(self.0.query_row(
            "SELECT wav FROM meeting_clips WHERE id=?1 AND expires>unixepoch() AND length(wav)<=?2",
            params![id, MAX_SAMPLES * 2 + 44],
            |r| r.get(0),
        )?)
    }
    pub fn expire_meeting_audio(&self) -> Result<usize> {
        Ok(self
            .0
            .execute("DELETE FROM meeting_clips WHERE expires<=unixepoch()", [])?)
    }
    pub fn clear_meeting_audio(&self, id: i64) -> Result<()> {
        self.0.execute("DELETE FROM meeting_clips WHERE note=?1 AND EXISTS(SELECT 1 FROM meetings WHERE note=?1 AND status!=0)",[id])?;
        Ok(())
    }
}
