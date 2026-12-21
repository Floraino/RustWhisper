use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, OpenFlags, Row, params};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::Path;

#[path = "openwhispr/transcript.rs"]
mod transcript;

#[derive(Default)]
pub struct Batch {
    pub folders: Vec<Folder>,
    pub notes: Vec<Note>,
    pub dictations: Vec<Dictation>,
    pub skipped: usize,
}

pub struct Folder {
    pub key: String,
    pub parent: Option<String>,
    pub name: String,
}

pub struct Note {
    pub key: String,
    pub folder: Option<String>,
    pub title: String,
    pub body: String,
    pub enhanced: String,
    pub transcript: String,
    pub created: String,
    pub updated: String,
}

pub struct Dictation {
    pub key: String,
    pub text: String,
    pub original: Option<String>,
    pub created: String,
}

pub fn read(path: &Path) -> Result<Batch> {
    ensure!(path.is_absolute(), "Selecione uma cópia local.");
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        ensure!(
            matches!(
                path.components().next(),
                Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
            ),
            "Selecione uma cópia local."
        );
    }
    let path = path
        .canonicalize()
        .context("Não consegui localizar a cópia.")?;
    let full = path.to_str().context("Caminho inválido.")?;
    let local = full.strip_prefix(r"\\?\").unwrap_or(full);
    #[cfg(windows)]
    ensure!(
        local.as_bytes().get(1) == Some(&b':') && !local[2..].contains(':'),
        "Selecione uma cópia local."
    );
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
        let root: Vec<u16> = format!("{}:\\\0", local.as_bytes()[0] as char)
            .encode_utf16()
            .collect();
        // Aceitar só volumes fixos ou removíveis. Uma letra também pode apontar para a rede.
        ensure!(
            matches!(unsafe { GetDriveTypeW(root.as_ptr()) }, 2 | 3),
            "Selecione um arquivo local."
        );
    }
    let mut options = std::fs::OpenOptions::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ impede escrita e substituição enquanto SQLite usa immutable.
        options.share_mode(1);
    }
    let file = options
        .read(true)
        .open(&path)
        .context("Feche o OpenWhispr e selecione uma cópia local.")?;
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file() && metadata.len() <= 512 * 1024 * 1024,
        "Selecione um arquivo de até 512 MiB."
    );
    for suffix in ["-wal", "-journal", "-shm"] {
        ensure!(
            !Path::new(&format!("{full}{suffix}")).try_exists()?,
            "Feche o OpenWhispr e faça outra cópia. Esta pode ter alterações pendentes."
        );
    }
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        let mut fs = std::mem::MaybeUninit::<libc::statfs>::uninit();
        ensure!(
            unsafe { libc::fstatfs(file.as_raw_fd(), fs.as_mut_ptr()) } == 0
                && unsafe { fs.assume_init() }.f_flags & libc::MNT_LOCAL as u32 != 0,
            "Selecione um arquivo local."
        );
        ensure!(!local.contains('\\'), "Escolha uma cópia com outro nome.");
    }
    let encoded = local
        .replace('\\', "/")
        .replace('%', "%25")
        .replace('?', "%3F")
        .replace('#', "%23");
    let db = Connection::open_with_flags(
        format!("file:{encoded}?immutable=1&mode=ro"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )
    .context("Não consegui abrir a cópia.")?;
    // Uma cópia em memória evita deixar outro arquivo com dados pessoais no disco.
    let mut copy = Connection::open_in_memory()?;
    {
        use rusqlite::backup::{Backup, StepResult};
        let backup = Backup::new(&db, &mut copy).context("Não consegui copiar o banco.")?;
        ensure!(
            matches!(backup.step(-1), Ok(StepResult::Done)),
            "Não consegui copiar o banco. Confira se o OpenWhispr está fechado."
        );
    }
    drop(db);
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::MetadataExt;
        let after = path.metadata()?;
        ensure!(
            after.dev() == metadata.dev()
                && after.ino() == metadata.ino()
                && after.len() == metadata.len()
                && after.modified()? == metadata.modified()?,
            "O arquivo mudou durante a importação. Escolha uma cópia fechada."
        );
    }
    drop(file);
    import_rows(&copy).map_err(|e| {
        if e.is::<rusqlite::Error>() || e.is::<rusqlite::types::FromSqlError>() {
            anyhow::anyhow!("Confira se esta é uma cópia completa do OpenWhispr 1.12.7.")
        } else {
            e
        }
    })
}

fn import_rows(db: &Connection) -> Result<Batch> {
    db.execute_batch("PRAGMA query_only=ON; PRAGMA trusted_schema=OFF; PRAGMA temp_store=MEMORY;")?;
    let tables: usize = db.query_row(
        "SELECT count(*) FROM sqlite_schema s WHERE type='table' AND rootpage>0
         AND name IN ('spaces','device_accounts','folders','notes','transcriptions')
         AND NOT EXISTS(SELECT 1 FROM pragma_table_xinfo(s.name) WHERE hidden!=0)",
        [],
        |r| r.get(0),
    )?;
    ensure!(tables == 5, "Estrutura incompatível.");
    let count: usize = db.query_row(
        "SELECT (SELECT count(*) FROM folders)+(SELECT count(*) FROM notes)
              + (SELECT count(*) FROM transcriptions)",
        [],
        |r| r.get(0),
    )?;
    ensure!(count <= 100_000, "Muitos itens na cópia.");
    let (space, owner) = personal_space(db)?;
    let scope = params![owner, space];
    let mut batch = Batch::default();
    let mut budget = 64 * 1024 * 1024;
    let mut ids: HashMap<i64, usize> = HashMap::new();
    let mut folders = db.prepare(
        "SELECT id,client_folder_id,created_at,parent_folder_id,name FROM folders
         WHERE space_id=?2 AND deleted_at IS NULL AND account_id COLLATE BINARY IS ?1
           AND (?1 IS NOT NULL OR cloud_id IS NULL)
         ORDER BY parent_folder_id IS NOT NULL,id",
    )?;
    let mut rows = folders.query(scope)?;
    while let Some(r) = rows.next()? {
        let parent = if let Some(id) = r.get::<_, Option<i64>>(3)? {
            let Some(&index) = ids.get(&id) else { continue };
            let folder = &batch.folders[index];
            if folder.parent.is_some() {
                continue;
            }
            Some(folder.key.clone())
        } else {
            None
        };
        let name = field(r, 4, 128 * 4, &mut budget)?;
        ensure!(
            name.chars().count() <= 128 && !name.trim().is_empty(),
            "Nome de pasta inválido."
        );
        let key = origin(r, owner.as_deref(), "folder")?;
        ids.insert(r.get(0)?, batch.folders.len());
        batch.folders.push(Folder { key, parent, name });
    }
    let mut notes = db.prepare(
        "SELECT id,client_note_id,created_at,folder_id,title,content,
                enhanced_content,transcript,updated_at
         FROM notes WHERE space_id=?2 AND deleted_at IS NULL AND account_id COLLATE BINARY IS ?1
           AND (owner_user_id IS NULL OR owner_user_id COLLATE BINARY IS ?1)
           AND (?1 IS NOT NULL OR cloud_id IS NULL)",
    )?;
    let mut rows = notes.query(scope)?;
    while let Some(r) = rows.next()? {
        let folder = if let Some(id) = r.get::<_, Option<i64>>(3)? {
            let Some(&index) = ids.get(&id) else { continue };
            Some(batch.folders[index].key.clone())
        } else {
            None
        };
        let title = field(r, 4, 1024 * 4, &mut budget)?;
        ensure!(title.chars().count() <= 1024, "Título muito longo.");
        let body = field(r, 5, 2 * 1024 * 1024, &mut budget)?;
        let enhanced = field(r, 6, 2 * 1024 * 1024, &mut budget)?;
        let transcript = transcript::plain_text(field(r, 7, 2 * 1024 * 1024, &mut budget)?)?;
        if [&title, &body, &enhanced, &transcript]
            .iter()
            .all(|s| s.trim().is_empty())
        {
            continue;
        }
        batch.notes.push(Note {
            key: origin(r, owner.as_deref(), "note")?,
            folder,
            title,
            body,
            enhanced,
            transcript,
            created: stamp(db, r, 2)?,
            updated: stamp(db, r, 8)?,
        });
    }
    let mut dictations = db.prepare(
        "SELECT id,client_transcription_id,coalesce(timestamp,created_at),text,raw_text
         FROM transcriptions WHERE status='completed' AND deleted_at IS NULL
           AND account_id COLLATE BINARY IS ?1 AND (?1 IS NOT NULL OR cloud_id IS NULL)",
    )?;
    let mut rows = dictations.query([&owner])?;
    while let Some(r) = rows.next()? {
        let text = field(r, 3, 256 * 1024, &mut budget)?;
        if text.trim().is_empty() {
            continue;
        }
        let raw = field(r, 4, 256 * 1024, &mut budget)?;
        batch.dictations.push(Dictation {
            key: origin(r, owner.as_deref(), "dictation")?,
            original: (!raw.trim().is_empty() && raw != text).then_some(raw),
            text,
            created: stamp(db, r, 2)?,
        });
    }
    let keys: HashSet<_> = batch
        .folders
        .iter()
        .map(|f| &f.key)
        .chain(batch.notes.iter().map(|n| &n.key))
        .chain(batch.dictations.iter().map(|d| &d.key))
        .collect();
    ensure!(
        keys.len() == batch.folders.len() + batch.notes.len() + batch.dictations.len(),
        "Há identificadores repetidos na cópia."
    );
    batch.skipped = count
        .checked_sub(keys.len())
        .context("Contagem inválida.")?;
    Ok(batch)
}

fn personal_space(db: &Connection) -> Result<(i64, Option<String>)> {
    let (n, owner): (usize, Option<String>) = db.query_row(
        "SELECT count(*),min(account_id) FROM device_accounts",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    ensure!(
        n == 0 || (n == 1 && owner.as_deref().is_some_and(valid_id)),
        "A cópia precisa ter apenas uma conta pessoal."
    );
    // Mesmo uma instalação com conta mantém uma área vazia para uso sem login.
    let mut query = db.prepare(
        "WITH occupied AS (
            SELECT space_id FROM notes WHERE deleted_at IS NULL
            UNION SELECT space_id FROM folders WHERE deleted_at IS NULL AND is_default=0
         )
         SELECT id,account_id,coalesce(id IN occupied,0) AS has_content
         FROM spaces WHERE kind='private' AND id>0 AND deleted_at IS NULL
         AND (account_id IS NOT NULL OR workspace_id IS NULL)
         AND (account_id COLLATE BINARY IS ?1 OR id IN occupied)
         ORDER BY has_content DESC,id LIMIT 2",
    )?;
    let mut spaces = query.query([&owner])?;
    let space = spaces
        .next()?
        .context("A cópia não tem uma área pessoal.")?;
    let id = space.get(0)?;
    let matching_owner = space.get::<_, Option<String>>(1)? == owner;
    let ambiguous = spaces
        .next()?
        .map(|row| row.get::<_, bool>(2))
        .transpose()?
        .unwrap_or(false);
    ensure!(
        matching_owner && !ambiguous,
        "A cópia contém mais de uma área pessoal."
    );
    Ok((id, owner))
}

fn valid_id(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 256 && !s.contains('\0')
}

fn origin(r: &Row<'_>, owner: Option<&str>, table: &str) -> Result<String> {
    let id = r.get::<_, i64>(0)?;
    ensure!(id > 0, "Registro inválido.");
    let identity = if let Some(client) = r.get_ref(1)?.as_str_or_null()? {
        ensure!(valid_id(client), "Identificador inválido.");
        format!("client:{client}")
    } else {
        let created = r.get_ref(2)?.as_str()?;
        ensure!(valid_id(created), "Registro sem data.");
        format!("row:{id}:{created}")
    };
    let bytes = Sha256::digest(format!(
        "{}\0{table}\0{identity}",
        owner.unwrap_or_default()
    ));
    Ok(format!("{bytes:x}"))
}

fn field(r: &Row<'_>, column: usize, limit: usize, budget: &mut usize) -> Result<String> {
    let s = r.get_ref(column)?.as_str_or_null()?.unwrap_or_default();
    ensure!(
        s.len() <= limit && !s.contains('\0'),
        "Texto inválido ou muito longo."
    );
    *budget = budget
        .checked_sub(s.len())
        .context("O lote de textos excede 64 MiB.")?;
    Ok(s.to_owned())
}

fn stamp(db: &Connection, r: &Row<'_>, column: usize) -> Result<String> {
    let s = r.get_ref(column)?.as_str()?;
    ensure!(
        (19..=40).contains(&s.len()) && !s.contains('\0'),
        "Data inválida."
    );
    Ok(db
        .prepare_cached(
            "SELECT datetime(?1,'localtime')
             WHERE datetime(substr(?1,1,19))=replace(substr(?1,1,19),'T',' ')",
        )?
        .query_row([s], |row| row.get(0))?)
}

#[cfg(test)]
#[path = "openwhispr/tests.rs"]
mod tests;
