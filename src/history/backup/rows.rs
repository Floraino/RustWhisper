use super::Counts;
use anyhow::{Result, bail, ensure};
use rusqlite::{
    Connection, params_from_iter,
    types::{Value, ValueRef},
};
use std::io::{Read, Write};

#[cfg(test)]
mod tests;
mod validate;

// Esta ordem faz parte do formato. Somente identificadores locais entram no SQL.
const TABLES: &[(&str, &str)] = &[
    ("dictations", "id,text,original,created_at"),
    ("daily_totals", "day,words,dictations,duration_ms"),
    ("note_folders", "id,parent,name,origin"),
    (
        "notes",
        "id,folder,title,body,enhanced,transcript,suggestion,created_at,updated_at",
    ),
    ("imports", "source"),
    ("chats", "id,archived"),
    ("turns", "id,chat,question,answer,refs,created_at"),
    ("source_edits", "note,dictation,version"),
    (
        "citations",
        "revision,turn,note,dictation,title,stamp,excerpt",
    ),
    ("meetings", "note,status,seconds,days"),
    ("meeting_details", "note,labels,summary,template,stale"),
    ("meeting_templates", "name,instructions"),
    ("meeting_questions", "note,question,answer,sources"),
    ("vocabulary", "id,kind,trigger,folded,value"),
    ("recordings", "dictation_id,wav,expires"),
    ("meeting_clips", "id,note,offset_s,pc,wav,expires"),
];

const INVALID: &str = "Dados inválidos no backup.";
// A prévia valida os textos em uma base em memória. Reservar margem para as linhas
// pequenas e aplicar o mesmo orçamento ao gravar evita criar uma cópia ilegível.
const BUDGET: usize = 512 * 1024 * 1024;
const ROW_COST: usize = 256;
const NEW_ROW: u8 = 1;
const END_TABLE: u8 = 0;
const NULL: u8 = 2;
const INT: u8 = 3;
const TEXT: u8 = 4;
const WAV: u8 = 5;

fn spend(remaining: &mut usize, bytes: usize) -> Result<()> {
    ensure!(
        *remaining >= bytes,
        "A prévia ultrapassa o limite de 512 MiB."
    );
    *remaining -= bytes;
    Ok(())
}

fn size(remaining: &mut usize, kind: u8, n: usize) -> Result<()> {
    if kind == WAV {
        ensure!(n <= crate::engine::MAX_SAMPLES * 2 + 44, INVALID);
    } else {
        ensure!(n <= 64 * 1024 * 1024, INVALID);
        spend(remaining, n)?;
    }
    Ok(())
}

pub(super) fn export(db: &Connection, out: &mut dyn Write, audio: bool) -> Result<()> {
    let mut remaining = BUDGET;
    for &(name, columns) in TABLES {
        let suffix = match name {
            "imports" => "ORDER BY source",
            "recordings" | "meeting_clips" if !audio => {
                out.write_all(&[END_TABLE])?;
                continue;
            }
            "recordings" | "meeting_clips" => "WHERE expires>unixepoch() ORDER BY rowid",
            _ => "ORDER BY rowid",
        };
        // A ordem de inserção é a ordem de exibição das fontes e perguntas.
        let mut query = db.prepare(&format!("SELECT {columns} FROM {name} {suffix}"))?;
        let width = query.column_count();
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            spend(&mut remaining, ROW_COST)?;
            out.write_all(&[NEW_ROW])?;
            for i in 0..width {
                let value = row.get_ref(i)?;
                match value {
                    ValueRef::Null => out.write_all(&[NULL])?,
                    ValueRef::Integer(x) => {
                        out.write_all(&[INT])?;
                        out.write_all(&x.to_le_bytes())?;
                    }
                    ValueRef::Text(bytes) | ValueRef::Blob(bytes) => {
                        let kind = if matches!(value, ValueRef::Text(_)) {
                            TEXT
                        } else {
                            WAV
                        };
                        size(&mut remaining, kind, bytes.len())?;
                        out.write_all(&[kind])?;
                        out.write_all(&(bytes.len() as u32).to_le_bytes())?;
                        out.write_all(bytes)?;
                    }
                    ValueRef::Real(_) => bail!(INVALID),
                }
            }
        }
        out.write_all(&[END_TABLE])?;
    }
    Ok(())
}

fn read<const N: usize>(input: &mut dyn Read) -> Result<[u8; N]> {
    let mut buf = [0; N];
    input.read_exact(&mut buf)?;
    Ok(buf)
}

fn field(input: &mut dyn Read, remaining: &mut usize, column: &str) -> Result<Value> {
    Ok(match read::<1>(input)?[0] {
        NULL => Value::Null,
        INT => Value::Integer(i64::from_le_bytes(read(input)?)),
        kind @ (TEXT | WAV) => {
            ensure!((column == "wav") == (kind == WAV), INVALID);
            let n = u32::from_le_bytes(read(input)?) as usize;
            size(remaining, kind, n)?;
            let mut buf = vec![0; n];
            input.read_exact(&mut buf)?;
            if kind == WAV {
                crate::recordings::validate(&buf)?;
                Value::Blob(buf)
            } else {
                ensure!(!buf.contains(&0), INVALID);
                Value::Text(String::from_utf8(buf).map_err(|_| anyhow::anyhow!(INVALID))?)
            }
        }
        _ => bail!(INVALID),
    })
}

pub(super) fn import(db: &Connection, input: &mut dyn Read, preview: bool) -> Result<Counts> {
    ensure!(!db.is_autocommit(), "A restauração exige uma transação.");
    for &(name, _) in TABLES.iter().rev() {
        db.execute(&format!("DELETE FROM {name}"), [])?;
    }
    let mut remaining = BUDGET;
    let now: i64 = db.query_row("SELECT unixepoch()", [], |r| r.get(0))?;
    let mut lines = std::collections::HashMap::new();
    for &(name, columns) in TABLES {
        let fields: Vec<_> = columns.split(',').collect();
        let params = vec!["?"; fields.len()].join(",");
        let mut insert = db.prepare(&format!("INSERT INTO {name}({columns}) VALUES({params})"))?;
        loop {
            match read::<1>(input)?[0] {
                END_TABLE => break,
                NEW_ROW => spend(&mut remaining, ROW_COST)?,
                _ => bail!(INVALID),
            }
            let mut values = fields
                .iter()
                .map(|column| field(input, &mut remaining, column))
                .collect::<Result<Vec<_>>>()?;
            validate::row(&mut lines, name, &values, now)?;
            // A linha sem o áudio ainda participa das verificações de vínculo e duplicatas.
            if let [.., Value::Blob(wav), Value::Integer(deadline)] = values.as_mut_slice()
                && (preview || *deadline <= now)
            {
                *wav = Vec::new();
            }
            insert.execute(params_from_iter(&values))?;
        }
    }
    validate::links(db)?;
    db.execute_batch(
        "DELETE FROM recordings WHERE expires<=unixepoch();
                      DELETE FROM meeting_clips WHERE expires<=unixepoch();",
    )?;
    counts(db)
}

pub(super) fn counts(db: &Connection) -> Result<Counts> {
    Ok(db.query_row(
        "SELECT (SELECT count(*) FROM dictations),
            (SELECT count(*) FROM notes)-(SELECT count(*) FROM meetings),
            (SELECT count(*) FROM meetings), (SELECT count(*) FROM chats),
            (SELECT count(*) FROM vocabulary),
            (SELECT count(*) FROM recordings WHERE expires>unixepoch())+
            (SELECT count(*) FROM meeting_clips WHERE expires>unixepoch()),
            (SELECT coalesce(sum(words),0) FROM daily_totals)",
        [],
        |r| {
            Ok(Counts {
                dictations: r.get(0)?,
                notes: r.get(1)?,
                meetings: r.get(2)?,
                chats: r.get(3)?,
                rules: r.get(4)?,
                recordings: r.get(5)?,
                words: r.get(6)?,
            })
        },
    )?)
}
