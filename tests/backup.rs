use anyhow::Result;
use rustwhisper::history::{
    History,
    backup::{Outcome, Task},
    meetings::Channel,
};
use zeroize::Zeroizing;

// Um teste de integração compila a biblioteca sem cfg(test), com o custo de produção.
#[test]
#[ignore = "Exercita o arquivo real em modo otimizado, sem usar o perfil do Windows"]
fn transfer_with_production_settings_and_audio() -> Result<()> {
    let folder = tempfile::tempdir()?;
    let root = folder.path();
    let archive = root.join("cópia de teste.rwb");
    let password = || Zeroizing::new("Uma frase artificial para teste".to_owned());
    let mut a = History::open(&root.join("a.sqlite"))?;
    let meeting = a.begin_meeting("Revisão", None, 1)?;
    a.meeting_chunk(
        meeting,
        20,
        0,
        Channel::Pc,
        "Um sinal sintético.",
        &[0.25; 320000],
    )?;
    a.end_meeting(meeting, 20, false)?;
    a.backup(
        Task::Create {
            path: archive.clone(),
            password: password(),
            audio: true,
        },
        root,
    )?;
    assert!(archive.metadata()?.len() > 640000);
    let b_path = root.join("b.sqlite");
    let mut b = History::open(&b_path)?;
    b.save("Texto de outro perfil", 1000)?;
    let preview = |password| Task::Preview {
        path: archive.clone(),
        password,
    };
    assert!(
        b.backup(preview(Zeroizing::new("Senha diferente".into())), root)
            .is_err()
    );
    let Outcome::Preview(view) = b.backup(preview(password()), root)? else {
        panic!()
    };
    assert_eq!(view.incoming.recordings, 1);
    let Outcome::Restored(safety) = b.backup(Task::Restore(view), root)? else {
        panic!()
    };
    assert!(safety.is_file());
    drop(b);
    let restored = History::open(&b_path)?;
    assert!(restored.recent()?.is_empty());
    let clips = restored.meeting_clips(meeting)?;
    assert_eq!(restored.meeting_audio(clips[0].id)?.len(), 640044);
    Ok(())
}
