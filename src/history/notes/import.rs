use super::*;
use crate::history::openwhispr::Batch;
use rusqlite::OptionalExtension;
use std::collections::{HashMap, HashSet};

impl History {
    // Manter apenas as chaves de origem impede que uma nova importação restaure textos apagados.
    pub fn filter_import(&self, batch: &mut Batch) -> Result<usize> {
        let mut stmt=self.0.prepare("SELECT source FROM imports UNION ALL SELECT origin FROM note_folders WHERE origin IS NOT NULL")?;
        let mut known = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<HashSet<_>>>()?;
        let before = batch.notes.len() + batch.dictations.len();
        batch.notes.retain(|n| known.insert(n.key.clone()));
        batch.dictations.retain(|d| known.insert(d.key.clone()));
        batch.skipped += before - batch.notes.len() - batch.dictations.len();
        Ok(batch
            .folders
            .iter()
            .filter(|f| known.insert(f.key.clone()))
            .count())
    }

    pub fn import(&mut self, batch: &Batch) -> Result<()> {
        let tx = self.0.transaction()?;
        let mut ids = HashMap::new();
        for child in [false, true] {
            for folder in batch.folders.iter().filter(|f| f.parent.is_some() == child) {
                let parent = folder
                    .parent
                    .as_ref()
                    .map(|k| {
                        ids.get(k)
                            .copied()
                            .ok_or_else(|| anyhow::anyhow!("Subpasta sem pasta."))
                    })
                    .transpose()?;
                let name = folder_name(&folder.name)?;
                let existing = tx
                    .query_row(
                        "SELECT id FROM note_folders WHERE origin=?1",
                        [&folder.key],
                        |r| r.get::<_, i64>(0),
                    )
                    .optional()?;
                let id = match existing {
                    Some(id) => id,
                    None => {
                        let mut unique = name.to_owned();
                        let mut suffix = 1;
                        while tx.query_row("SELECT EXISTS(SELECT 1 FROM note_folders WHERE ifnull(parent,0)=ifnull(?1,0) AND name=?2 COLLATE NOCASE)",params![parent,unique],|r|r.get::<_,bool>(0))?{
                            suffix+=1;
                            ensure!(suffix<=1000,"Há muitas pastas com o mesmo nome.");
                            unique=format!("{} ({suffix})",name.chars().take(120).collect::<String>());
                        }
                        tx.execute(
                            "INSERT INTO note_folders(parent,name,origin) VALUES(?1,?2,?3)",
                            params![parent, unique, folder.key],
                        )?;
                        tx.last_insert_rowid()
                    }
                };
                ids.insert(&folder.key, id);
            }
        }
        {
            let mut mark = tx.prepare("INSERT INTO imports VALUES(?1) ON CONFLICT DO NOTHING")?;
            let mut insert=tx.prepare("INSERT INTO notes(folder,title,body,enhanced,transcript,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,datetime(?6),datetime(?7))")?;
            for n in &batch.notes {
                validate_line(&n.title, 1024)?;
                for value in [&n.body, &n.enhanced, &n.transcript] {
                    validate_text(value)?;
                }
                let folder = n
                    .folder
                    .as_ref()
                    .map(|k| {
                        ids.get(k)
                            .copied()
                            .ok_or_else(|| anyhow::anyhow!("Pasta de nota ausente."))
                    })
                    .transpose()?;
                if mark.execute([&n.key])? == 1 {
                    insert.execute(params![
                        folder,
                        n.title,
                        n.body,
                        n.enhanced,
                        n.transcript,
                        n.created,
                        n.updated
                    ])?;
                }
            }
            let mut insert = tx.prepare(
                "INSERT INTO dictations(text,original,created_at) VALUES(?1,?2,datetime(?3))",
            )?;
            for d in &batch.dictations {
                Self::validate_pair(d.original.as_deref().unwrap_or(&d.text), &d.text)?;
                if mark.execute([&d.key])? == 1 {
                    insert.execute(params![d.text, d.original, d.created])?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
}
