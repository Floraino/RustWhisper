use super::{Counts, Outcome, Preview, Task, archive, rows};
use crate::{history::History, settings::Settings};
use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, TransactionBehavior};
use std::path::{Path, PathBuf};

const MAGIC: &[u8] = b"RustWhisper\0\x01";
const INVALID: &str =
    "Não consegui abrir o backup. Confira a senha, o arquivo e a versão do aplicativo.";

fn check_password(password: &str) -> Result<()> {
    ensure!(
        password.trim().chars().count() >= 8 && password.chars().count() <= 256,
        "Use uma senha de 8 a 256 caracteres."
    );
    Ok(())
}

// Mesmo conteúdo na prévia e na restauração. No primeiro caso o banco é descartável.
fn decode(
    db: &Connection,
    path: &Path,
    password: &str,
    settings: Settings,
    preview: bool,
) -> Result<((Counts, Settings), [u8; 32])> {
    db.execute_batch("PRAGMA defer_foreign_keys=ON")?;
    archive::read(path, password, |input| {
        let mut magic = [0; MAGIC.len()];
        input.read_exact(&mut magic)?;
        ensure!(magic == MAGIC, INVALID);
        let mut len = [0; 1];
        input.read_exact(&mut len)?;
        let mut bytes = vec![0; len[0] as usize];
        input.read_exact(&mut bytes)?;
        let portable = settings.with_portable(&bytes)?;
        let counts = rows::import(db, input, preview)?;
        Ok((counts, portable))
    })
}

fn inspect(path: &Path, password: &str) -> Result<(Counts, [u8; 32])> {
    let mut scratch = History::open(Path::new(":memory:"))?;
    scratch.0.execute_batch("PRAGMA temp_store=MEMORY")?;
    let tx = scratch.0.transaction()?;
    let ((counts, _), digest) = decode(&tx, path, password, Settings::default(), true)?;
    Ok((counts, digest))
}

fn export(db: &Connection, path: &Path, password: &str, audio: bool) -> Result<()> {
    let portable = Settings::read(db)?.portable()?;
    archive::write(
        path,
        password,
        |out| {
            out.write_all(MAGIC)?;
            out.write_all(&[u8::try_from(portable.len())?])?;
            out.write_all(&portable)?;
            rows::export(db, out, audio)
        },
        |tmp| {
            inspect(tmp, password)?;
            Ok(())
        },
    )
}

fn safety_copy(db: &Connection, root: &Path, password: &str) -> Result<PathBuf> {
    let dir = root.join("backups");
    std::fs::create_dir_all(&dir)?;
    let now = jiff::Zoned::now();
    let stamp = now.strftime("%Y-%m-%d_%H-%M-%S-%9f");
    let path = dir.join(format!("Antes-de-restaurar-{stamp}.rwb"));
    export(db, &path, password, true)?;
    Ok(path)
}

fn revision(db: &Connection) -> Result<(u64, i64)> {
    // total_changes acompanha esta conexão. data_version inclui o editor de notas.
    Ok((
        db.total_changes(),
        db.query_row("PRAGMA data_version", [], |r| r.get(0))?,
    ))
}

fn replace(tx: rusqlite::Transaction<'_>, view: &Preview) -> Result<()> {
    let settings = Settings::read(&tx).context("Não consegui ler as preferências locais.")?;
    let ((_, portable), digest) = decode(&tx, &view.path, &view.password, settings, false)
        .context("Não consegui reler o arquivo.")?;
    ensure!(digest == view.digest, "O arquivo mudou desde a prévia.");
    portable
        .write(&tx)
        .context("Falha ao restaurar preferências.")?;
    tx.commit().context("Não consegui concluir a restauração.")
}

impl History {
    pub fn backup(&mut self, task: Task, root: &Path) -> Result<Outcome> {
        let behavior = if matches!(task, Task::Restore(_)) {
            TransactionBehavior::Immediate
        } else {
            TransactionBehavior::Deferred
        };
        let tx = self
            .0
            .transaction_with_behavior(behavior)
            .context("Banco ocupado. Tente novamente.")?;
        let active: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM meetings WHERE status=0)",
            [],
            |r| r.get(0),
        )?;
        ensure!(!active, "Termine a reunião antes de continuar.");
        let result = match task {
            Task::Create {
                path,
                password,
                audio,
            } => {
                check_password(&password)?;
                ensure!(
                    !path.try_exists()?,
                    "Esse nome já existe. Escolha um novo arquivo."
                );
                export(&tx, &path, &password, audio).context(
                    "Não consegui salvar e verificar o backup. Confira o espaço livre e a pasta.",
                )?;
                Outcome::Created(path)
            }
            Task::Preview { path, password } => {
                check_password(&password)?;
                let (incoming, digest) = inspect(&path, &password).context(INVALID)?;
                Outcome::Preview(Box::new(Preview {
                    incoming,
                    current: rows::counts(&tx)?,
                    path,
                    password,
                    digest,
                    revision: revision(&tx)?,
                }))
            }
            Task::Restore(view) => {
                ensure!(
                    view.revision == revision(&tx)?,
                    "Os dados deste dispositivo mudaram. Abra a prévia novamente."
                );
                let safety = safety_copy(&tx, root, &view.password)
                    .context("Falha ao guardar a cópia de segurança. Confira o espaço livre. Seus dados foram mantidos.")?;
                if let Err(error) = replace(tx, &view) {
                    anyhow::bail!(
                        "{error} Seus dados foram mantidos. Cópia de segurança em {}",
                        safety.display()
                    );
                }
                return Ok(Outcome::Restored(safety));
            }
        };
        tx.commit()
            .context("Não consegui concluir a operação. Confira o espaço livre e tente de novo.")?;
        Ok(result)
    }
}
