use super::*;
use crate::chat::{Answer, Origin, Source};
use crate::history::{History, meetings::Channel};
use crate::recordings;

fn db() -> Result<History> {
    History::open(":memory:".as_ref())
}

fn pack(h: &History, audio: bool) -> Result<Vec<u8>> {
    let mut file = Vec::new();
    export(&h.0, &mut file, audio)?;
    Ok(file)
}

fn unpack(h: &mut History, mut bytes: &[u8], preview: bool) -> Result<Counts> {
    let tx = h.0.transaction()?;
    tx.execute_batch("PRAGMA defer_foreign_keys=ON")?;
    let counts = import(&tx, &mut bytes, preview)?;
    assert!(bytes.is_empty());
    tx.commit()?;
    Ok(counts)
}

#[test]
fn every_history_table_is_accounted_for() -> Result<()> {
    let h = db()?;
    let mut q = h.0.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' AND name!='settings' ORDER BY name")?;
    let actual = q
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut names: Vec<_> = TABLES.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    assert_eq!(actual, names);
    Ok(())
}

fn sample() -> Result<History> {
    let mut h = db()?;
    let wav = recordings::encode(&[0.0, -0.1, 0.1])?;
    h.save_with_audio("Teste curto", "Texto", 500, Some((&wav, 1)))?;
    h.save("Excluído", 700)?;
    h.delete(2)?;
    h.add_words("Exemplo")?;
    h.0.execute("INSERT INTO imports VALUES (?1)", ["a".repeat(64)])?;
    let root = h.add_folder(None, "Projeto")?;
    let sub = h.add_folder(Some(root), "Atas")?;
    let mut n = h.create_note(Some(sub), "Reunião às oito.")?;
    let answer = Answer {
        text: "Às oito.".into(),
        sources: vec![Source {
            revision: 0,
            origin: Origin::Note(n.id),
            stamp: n.created.clone(),
            title: n.title.clone(),
            excerpt: n.body.clone(),
        }],
    };
    let chat = h.save_turn(None, "Quando?", &answer)?;
    h.archive_chat(chat, true)?;
    n.body.push_str(" Nova versão.");
    h.save_note(&n)?;
    let m = h.begin_meeting("Exemplo", Some(sub), 7)?;
    h.meeting_chunk(m, 10, 0, Channel::Pc, "Validar o relatório.", &[0.1, 0.0])?;
    h.end_meeting(m, 11, false)?;
    h.speakers(m, &["Equipe".into()])?;
    h.put_template("Breve", "Use frases curtas")?;
    h.save_minutes(m, "Breve", "- [x] Relatório")?;
    h.answer(m, "O que validar?", "O relatório.", &[0])?;
    Ok(h)
}

#[test]
fn roundtrip_replaces_all_history_but_leaves_unrelated_tables_untouched() -> Result<()> {
    let source = sample()?;
    let mut target = db()?;
    target
        .0
        .execute_batch("CREATE TABLE local_secret(value); INSERT INTO local_secret VALUES (42)")?;
    target.save("Histórico anterior", 1234)?;
    target.add_words("Antigo")?;
    let bytes = pack(&source, true)?;
    let c = unpack(&mut target, &bytes, false)?;
    assert_eq!(
        c,
        Counts {
            dictations: 1,
            notes: 1,
            chats: 1,
            meetings: 1,
            rules: 1,
            recordings: 2,
            words: 3
        }
    );
    assert_eq!(pack(&target, true)?, bytes);
    assert_eq!(
        target
            .0
            .query_row("SELECT value FROM local_secret", [], |r| r.get::<_, i64>(0))?,
        42
    );
    assert!(!target.source_current(&target.turns(1)?[0].answer.sources[0])?);
    assert_eq!(target.questions(2)?[0].sources, [0]);
    assert_eq!(target.insight(2)?.labels, ["Equipe"]);
    Ok(())
}

#[test]
fn audio_is_opt_in_preview_avoids_wavs_and_expiration_is_absolute() -> Result<()> {
    let source = sample()?;
    let mut copy = db()?;
    let bytes = pack(&source, false)?;
    assert!(!bytes.windows(4).any(|x| x == b"RIFF"));
    assert_eq!(unpack(&mut copy, &bytes, false)?.recordings, 0);
    let mut bytes = pack(&source, true)?;
    assert_eq!(unpack(&mut copy, &bytes, true)?.recordings, 2);
    assert_eq!(copy.recording(1)?.len(), 0);
    let deadline: i64 = source
        .0
        .query_row("SELECT expires FROM recordings", [], |r| r.get(0))?;
    let i = bytes
        .windows(8)
        .position(|v| v == deadline.to_le_bytes())
        .unwrap();
    bytes[i..i + 8].copy_from_slice(&1i64.to_le_bytes());
    assert_eq!(unpack(&mut copy, &bytes, false)?.recordings, 1);
    assert!(copy.recording(1).is_err());
    source
        .0
        .execute_batch("UPDATE recordings SET expires=1; UPDATE meeting_clips SET expires=1")?;
    assert_eq!(pack(&source, true)?, pack(&source, false)?);
    Ok(())
}

#[test]
fn malformed_data_never_replaces_the_destination() -> Result<()> {
    let mut target = db()?;
    target.save("Preservado", 100)?;
    let good = pack(&sample()?, true)?;
    for bad in [
        &good[..3],
        &good[..good.len() - 1],
        &[NEW_ROW, TEXT, 255, 255, 255, 255],
    ] {
        assert!(unpack(&mut target, bad, false).is_err());
    }
    for sql in [
        "UPDATE daily_totals SET words=-1",
        "UPDATE vocabulary SET id=9223372036854775806",
        "UPDATE notes SET transcript=replace(hex(zeroblob(135000)), '0', char(10)) WHERE id=2; UPDATE meeting_details SET labels='[]'",
        "UPDATE daily_totals SET words=9223372036854775807,dictations=9223372036854775807,duration_ms=9223372036854775807",
        "UPDATE daily_totals SET day='2026-02-29'",
        "UPDATE dictations SET created_at='2026-01-01 00:00:60'",
        "UPDATE daily_totals SET duration_ms='item'",
        "UPDATE note_folders SET parent=id",
        "UPDATE meeting_details SET labels='[1]'",
        "UPDATE meeting_questions SET sources='[3]'",
        "UPDATE meeting_clips SET offset_s=50",
        "UPDATE meeting_clips SET expires=unixepoch()+91*86400",
        "UPDATE recordings SET wav=zeroblob(200)",
        "UPDATE meetings SET status=0",
        "UPDATE vocabulary SET trigger=''",
        "UPDATE citations SET revision=50",
        "UPDATE turns SET refs=0",
        "PRAGMA foreign_keys=OFF; UPDATE citations SET note=77",
    ] {
        let bad = sample()?;
        bad.0.execute_batch(sql)?;
        let bytes = pack(&bad, true)?;
        assert!(unpack(&mut target, &bytes, true).is_err(), "{sql}");
    }
    assert_eq!(target.recent()?[0].text, "Preservado");
    Ok(())
}
