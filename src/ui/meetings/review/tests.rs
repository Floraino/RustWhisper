use super::*;
#[test]
fn late_summary_cannot_overwrite_names_or_another_meeting() -> Result<()> {
    let mut db = History::open(std::path::Path::new(":memory:"))?;
    let id = db.begin_meeting("Bosque", None, 0)?;
    db.meeting_chunk(id, 2, 0, Channel::Pc, "Iniciar caminhada", &[])?;
    db.end_meeting(id, 3, false)?;
    let mut review = Review::default();
    review.open(&db, id)?;
    let (tx, result) = mpsc::channel();
    review.job = Some(Job {
        id,
        state: "",
        result,
    });
    let other = db.begin_meeting("Rio", None, 0)?;
    db.end_meeting(other, 0, false)?;
    review.open(&db, other)?;
    db.speakers(id, &["Lia".into()])?;
    tx.send((
        String::new(),
        "[00:00:00] PC · Iniciar caminhada".into(),
        Ok(Output::Summary("Geral".into(), "Antigo".into())),
    ))
    .ok()
    .unwrap();
    assert!(review.poll(&db).is_err());
    assert!(db.insight(id)?.summary.is_empty());
    assert!(db.insight(other)?.summary.is_empty());
    assert!(!review.busy());
    Ok(())
}

#[test]
#[ignore = "Requer o Qwen3 4B local"]
fn first_person_tasks_are_linked_to_the_right_person() -> Result<()> {
    let transcript = "[00:00:05] Lia · Já podemos começar a revisão do projeto?\n[00:00:14] Caio · Sim, deixei os exemplos na pasta da equipe.\n[00:00:31] Caio · Ficou decidido que vamos publicar o novo site na quarta-feira. Eu envio o texto até terça.\n[00:01:02] Lia · Vou conferir os links hoje. Quem pode preparar as imagens?";
    let response = meeting_chat::ask("Quem vai enviar o texto e quando?", transcript, "", "")?;
    assert_eq!(response.sources, [2]);
    assert!(response.text.contains("Caio") && response.text.contains("terça"));
    let summary = minutes::generate("", transcript, "Geral", "")?;
    assert!(
        summary
            .lines()
            .any(|s| s.starts_with("- [ ] ") && s.contains("Caio") && s.contains("terça"))
    );
    Ok(())
}
