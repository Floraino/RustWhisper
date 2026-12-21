use super::*;
use std::fs;

const SOURCE: &str = "
    PRAGMA journal_mode=WAL;
    CREATE TABLE device_accounts(account_id TEXT PRIMARY KEY);
    CREATE TABLE spaces(id INTEGER PRIMARY KEY, kind TEXT, account_id TEXT, workspace_id TEXT, deleted_at TEXT);
    CREATE TABLE folders(id INTEGER PRIMARY KEY, client_folder_id TEXT, parent_folder_id INTEGER,
        name TEXT, space_id INTEGER, account_id TEXT, deleted_at TEXT, is_default INTEGER DEFAULT 0, cloud_id TEXT,
        created_at DATETIME DEFAULT '2025-01-01 00:00:00');
    CREATE TABLE notes(id INTEGER PRIMARY KEY, client_note_id TEXT, folder_id INTEGER, title TEXT,
        content TEXT, enhanced_content TEXT, transcript TEXT, created_at DATETIME, updated_at DATETIME,
        space_id INTEGER, account_id TEXT, owner_user_id TEXT, deleted_at TEXT, cloud_id TEXT);
    CREATE TABLE transcriptions(id INTEGER PRIMARY KEY, client_transcription_id TEXT, text TEXT,
        raw_text TEXT, timestamp DATETIME, created_at DATETIME, status TEXT DEFAULT 'completed',
        account_id TEXT, deleted_at TEXT, cloud_id TEXT);
    INSERT INTO spaces VALUES(1,'private',NULL,NULL,NULL);
    INSERT INTO folders(id,client_folder_id,parent_folder_id,name,space_id)
        VALUES(2,'sub',3,'Ação',1),(3,'client',NULL,'Principal',1);
    INSERT INTO notes VALUES(5,'client',2,'Título','# Texto','Resumo','Transcrição',
        '2025-01-01 00:00:00','2025-01-01T02:00:00.123Z',1,NULL,NULL,NULL,NULL);
    INSERT INTO transcriptions(id,client_transcription_id,text,raw_text,timestamp,created_at)
        VALUES(6,'client','Tudo certo!','tudo certo','2025-01-01 00:00:00.123Z','2025-01-03 12:00:00');
";

fn fixture(extra: &str, check: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let path = std::env::temp_dir().join(format!(
        "rw cópia #25%30-{}-{:?}.db",
        std::process::id(),
        std::thread::current().id()
    ));
    fs::File::create_new(&path)?;
    let db = Connection::open(&path)?;
    db.execute_batch(SOURCE)?;
    db.execute_batch(extra)?;
    drop(db);
    let result = check(&path);
    fs::remove_file(path)?;
    result
}

#[test]
fn snapshot_is_immutable_and_keeps_links_text_and_local_times() -> Result<()> {
    fixture("", |path| {
        let before = fs::read(path)?;
        let batch = read(path)?;
        let again = read(path)?;
        assert_eq!(before, fs::read(path)?);
        for suffix in ["-wal", "-journal", "-shm"] {
            assert!(!Path::new(&format!("{}{suffix}", path.display())).exists());
        }
        assert_eq!(
            (
                batch.folders.len(),
                batch.notes.len(),
                batch.dictations.len(),
                batch.skipped
            ),
            (2, 1, 1, 0)
        );
        let (top, sub) = (&batch.folders[0], &batch.folders[1]);
        assert_eq!(top.name, "Principal");
        assert_eq!(sub.name, "Ação");
        assert_eq!(sub.parent.as_ref(), Some(&top.key));
        let (note, d) = (&batch.notes[0], &batch.dictations[0]);
        assert_eq!(note.folder.as_ref(), Some(&sub.key));
        assert_eq!(note.title, "Título");
        assert_eq!(note.body, "# Texto");
        assert_eq!(note.enhanced, "Resumo");
        assert_eq!(note.transcript, "Transcrição");
        assert_eq!(d.text, "Tudo certo!");
        assert_eq!(d.original.as_deref(), Some("tudo certo"));
        let db = Connection::open_in_memory()?;
        let local = |hour| {
            db.query_row(
                "SELECT datetime('2025-01-01', ?1, 'localtime')",
                [hour],
                |row| row.get::<_, String>(0),
            )
        };
        assert_eq!(note.created, local("+0 hours")?);
        assert_eq!(note.updated, local("+2 hours")?);
        assert_eq!(d.created, note.created);
        assert_ne!(top.key, note.key);
        assert_ne!(note.key, d.key);
        assert_eq!(again.notes[0].key, note.key);
        assert_eq!(again.dictations[0].key, d.key);
        Ok(())
    })
}

#[test]
fn skips_teams_deleted_or_incomplete_rows_and_dangling_links() -> Result<()> {
    fixture("
        INSERT INTO spaces VALUES (2,'team',NULL,'team',NULL),(3,'private',NULL,NULL,'gone');
        INSERT INTO folders(id,client_folder_id,name,space_id,deleted_at)
            VALUES (4,'x','Equipe',2,NULL),(5,'y','Removida',1,'gone');
        INSERT INTO notes SELECT id+10,'team',4,title,content,NULL,NULL,created_at,updated_at,2,NULL,NULL,NULL,NULL FROM notes;
        UPDATE notes SET folder_id=5 WHERE id=5;
        INSERT INTO notes(id,client_note_id,title,content,space_id,created_at,updated_at)
            VALUES (20,'deleted','Teste','',3,'2025-01-01 00:00:00','2025-01-01 00:00:00'),
            (21,'root','Raiz','',1,'2025-01-01 00:00:00','2025-01-01 00:00:00');
        INSERT INTO transcriptions(id,client_transcription_id,text,timestamp,status,deleted_at)
            VALUES (7,'z','Apagado','2025-01-01 00:00:00','completed','gone'),
            (8,'w','Incompleto','2025-01-01 00:00:00','failed',NULL),
            (9,'a',' ','2025-01-01 00:00:00','completed',NULL);
    ", |path| {
        let batch = read(path)?;
        assert_eq!((batch.folders.len(),batch.notes.len(),batch.dictations.len(),batch.skipped),(2,1,1,8));
        assert_eq!(batch.notes[0].title,"Raiz");
        assert!(batch.notes[0].folder.is_none());
        Ok(())
    })
}

#[test]
fn empty_workspace_does_not_hide_the_only_personal_notes() -> Result<()> {
    fixture(
        &format!(
            "{ACCOUNT}
      INSERT INTO spaces VALUES(3,'private','owner','empty',NULL);
      INSERT INTO folders(id,name,is_default,space_id,account_id) VALUES(4,'Default',1,3,'owner');"
        ),
        |path| {
            let mut b = read(path)?;
            assert_eq!(b.notes.len(), 1);
            assert_eq!(b.folders.len(), 2);
            let mut target = crate::history::History::open(Path::new(":memory:"))?;
            assert_eq!(target.filter_import(&mut b)?, 2);
            target.import(&b)?;
            let note = target.note(target.notes("titulo")?[0].id)?;
            assert_eq!(note.transcript, "Transcrição");
            assert_eq!(target.recent()?[0].text, "Tudo certo!");
            let mut second = read(path)?;
            assert_eq!(target.filter_import(&mut second)?, 0);
            assert!(second.notes.is_empty() && second.dictations.is_empty());
            Ok(())
        },
    )
}

const ACCOUNT: &str = "
    INSERT INTO device_accounts VALUES ('owner');
    UPDATE spaces SET account_id='owner',workspace_id='ws';
    INSERT INTO spaces VALUES(2,'private',NULL,NULL,NULL);
    UPDATE folders SET account_id='owner';
    UPDATE notes SET account_id='owner',owner_user_id='owner';
    UPDATE transcriptions SET account_id='owner';
";

#[test]
fn one_private_account_allows_an_empty_signed_out_space_but_not_another_owner() -> Result<()> {
    fixture(ACCOUNT, |path| {
        let note = read(path)?.notes.remove(0);
        assert!(!note.key.contains("owner"));
        let db = Connection::open(path)?;
        db.execute_batch("UPDATE notes SET owner_user_id='other';")?;
        drop(db);
        assert!(read(path)?.notes.is_empty());
        Ok(())
    })?;
    for extra in [
        "INSERT INTO device_accounts VALUES('other');",
        "INSERT INTO spaces VALUES(3,'private','owner','other',NULL); UPDATE notes SET space_id=3,folder_id=NULL;",
        "UPDATE notes SET account_id=NULL,owner_user_id=NULL,folder_id=NULL,space_id=2;",
    ] {
        fixture(&format!("{ACCOUNT}{extra}"), |path| {
            assert!(read(path).is_err());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn refuses_pending_sidecars_without_touching_them() -> Result<()> {
    fixture("", |path| {
        for suffix in ["-journal", "-wal"] {
            let side = format!("{}{suffix}", path.display());
            fs::File::create_new(&side)?;
            fs::write(&side, b"pending")?;
            assert!(read(path).is_err());
            assert_eq!(fs::read(&side)?, b"pending");
            fs::remove_file(side)?;
        }
        Ok(())
    })
}

#[test]
fn different_accounts_get_different_keys_even_for_identical_client_ids() -> Result<()> {
    fixture(ACCOUNT, |path| {
        let first = read(path)?;
        let db = Connection::open(path)?;
        db.execute_batch(
            "
            UPDATE device_accounts SET account_id='second';
            UPDATE spaces SET account_id='second' WHERE id=1;
            UPDATE folders SET account_id='second';
            UPDATE notes SET account_id='second', owner_user_id='second';
            UPDATE transcriptions SET account_id='second';
        ",
        )?;
        drop(db);
        let second = read(path)?;
        assert_ne!(first.folders[0].key, second.folders[0].key);
        assert_ne!(first.notes[0].key, second.notes[0].key);
        assert_ne!(first.dictations[0].key, second.dictations[0].key);
        Ok(())
    })
}

#[test]
fn excludes_unknown_cloud_owners_cycles_and_deleted_notes() -> Result<()> {
    fixture(
        "
        UPDATE folders SET parent_folder_id=2 WHERE id=3;
        UPDATE transcriptions SET cloud_id='unclaimed';
        UPDATE notes SET folder_id=NULL,cloud_id='unclaimed';
        INSERT INTO notes(id,space_id,deleted_at) VALUES(6,1,'gone');
    ",
        |path| {
            let b = read(path)?;
            assert_eq!(
                (
                    b.folders.len(),
                    b.notes.len(),
                    b.dictations.len(),
                    b.skipped
                ),
                (0, 0, 0, 5)
            );
            Ok(())
        },
    )
}

#[test]
fn rejects_incompatible_tables_bad_dates_and_excessive_input() -> Result<()> {
    for extra in [
        "DROP TABLE spaces;",
        "ALTER TABLE notes RENAME TO old; CREATE VIEW notes AS SELECT * FROM old;",
        "UPDATE notes SET created_at='now';",
        "UPDATE notes SET title='x'||char(0);",
        "UPDATE transcriptions SET text=replace(hex(zeroblob(131073)), '0','x');",
        "UPDATE folders SET name=hex(zeroblob(65));",
        "WITH RECURSIVE x(n) AS (VALUES(1) UNION ALL SELECT n+1 FROM x WHERE n<100001)
         INSERT INTO transcriptions(id,status) SELECT n+10,'failed' FROM x;",
    ] {
        fixture(extra, |path| {
            assert!(read(path).is_err(), "{extra}");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn refuses_computed_columns_and_duplicate_identifiers() -> Result<()> {
    for extra in [
        "ALTER TABLE notes RENAME COLUMN content TO base;
         ALTER TABLE notes ADD COLUMN content TEXT GENERATED ALWAYS AS (base) VIRTUAL;",
        "UPDATE folders SET client_folder_id='same';",
    ] {
        fixture(extra, |path| {
            assert!(read(path).is_err(), "{extra}");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn fallback_id_is_stable_after_renaming_or_editing_without_a_client_id() -> Result<()> {
    fixture("UPDATE notes SET client_note_id=NULL;", |path| {
        let first = read(path)?;
        Connection::open(path)?.execute_batch("UPDATE notes SET title='Outra';")?;
        let second = read(&path.canonicalize()?)?;
        assert_eq!(first.notes[0].key, second.notes[0].key);
        assert_ne!(first.notes[0].title, second.notes[0].title);
        Ok(())
    })
}

#[test]
fn extracts_only_spoken_lines_and_speaker_labels() -> Result<()> {
    fixture("UPDATE notes SET transcript='[ruído] Reunião';", |path| {
        assert_eq!(read(path)?.notes[0].transcript, "[ruído] Reunião");
        Ok(())
    })?;
    fixture(
        r#"UPDATE notes SET transcript='[
            {"id":"x","text":" Oi ","source":"mic","timestamp":123},
            {"speakerName":"Pessoa A","text":"Olá!","suggestedProfileId":1},
            {"speaker":"speaker_1","text":"Sim.","suggestedName":"Não copiar"},
            {"source":"system","text":"Obrigado."},
            {"text":"Fim"}
        ]';"#,
        |path| {
            assert_eq!(
                read(path)?.notes[0].transcript,
                "Você: Oi\nPessoa A: Olá!\nParticipante 2: Sim.\nOutros: Obrigado.\nFim"
            );
            Ok(())
        },
    )
}

#[test]
fn legacy_transcript_can_contain_quoted_speech() -> Result<()> {
    fixture(
        r#"UPDATE notes SET transcript='[ruído] Ela disse "sim".';"#,
        |path| {
            assert_eq!(
                read(path)?.notes[0].transcript,
                r#"[ruído] Ela disse "sim"."#
            );
            Ok(())
        },
    )
}

#[test]
fn never_falls_back_to_raw_json_when_a_segment_is_broken() -> Result<()> {
    for bad in [
        r#"[{"text":"\u0000"}]"#,
        r#"[{"metadata":3}]"#,
        r#"[{"text": "#,
    ] {
        fixture(&format!("UPDATE notes SET transcript='{bad}';"), |path| {
            assert!(read(path).is_err());
            Ok(())
        })?;
    }
    Ok(())
}
