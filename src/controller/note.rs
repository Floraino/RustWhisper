use super::*;

// Um único valor atômico preserva o destino no instante do atalho.
// IDs positivos são notas, zero é externo e IDs negativos identificam rascunhos de chat.
pub(crate) fn input_target(external: bool, foreground: bool, focused: i64) -> Option<i64> {
    if external {
        return None;
    }
    // O seletor nativo pertence ao processo, mas tem outra janela em primeiro plano.
    (focused == i64::MIN || (foreground && focused != 0)).then_some(focused)
}

impl Live {
    pub(crate) fn voice_settings(&self) -> Settings {
        let mut cfg = self.settings;
        if self.nemotron {
            cfg.provider = None;
        }
        if self.question.is_some() {
            cfg.provider = None;
            cfg.retention = 0;
            cfg.correct = false;
        }
        cfg
    }

    pub(super) fn send_question(&self, updates: &Sender<Update>, text: String) -> bool {
        let Some(key) = self.question else {
            return false;
        };
        // Mesmo se o painel fechar, uma pergunta não vira um ditado.
        let _ = updates.send(Update::Question(key, text));
        true
    }
}

pub(super) fn send_note(
    updates: &Sender<Update>,
    note: Option<i64>,
    choice: Choice,
    text: &str,
) -> bool {
    if let (Some(id), Choice::Save) = (note, choice) {
        return updates.send(Update::IntoNote(id, text.to_owned())).is_ok();
    }
    false
}

#[test]
fn backup_picker_blocks_the_voice_shortcut_but_external_editors_still_work() {
    assert_eq!(input_target(false, false, i64::MIN), Some(i64::MIN));
    assert_eq!(input_target(false, true, i64::MIN), Some(i64::MIN));
    assert_eq!(input_target(true, false, i64::MIN), None);
}

#[test]
fn note_input_never_falls_through_to_a_different_target() {
    let start = Action::Key(true, None, input_target(false, true, 4));
    let next = input_target(false, true, 9);
    assert!(matches!(start, Action::Key(true, None, Some(4))));
    assert_eq!(next, Some(9));
    assert_eq!(input_target(true, true, 4), None);
    assert_eq!(input_target(false, false, 4), None);
    assert_eq!(input_target(false, true, 0), None);
    let (tx, rx) = mpsc::channel();
    assert!(!send_note(&tx, Some(8), Choice::Copy, "Teste"));
    assert!(!send_note(&tx, None, Choice::Save, "Teste"));
    assert!(rx.try_recv().is_err());
    assert!(send_note(&tx, Some(8), Choice::Save, "Um\ntexto."));
    assert!(matches!(rx.try_recv(),Ok(Update::IntoNote(8,text)) if text=="Um\ntexto."));
}
#[test]
fn speaking_a_question_never_uses_cloud_retention_or_external_delivery() {
    let mut live = Live::default();
    live.settings.provider = Some(rustwhisper::cloud::Provider::Groq);
    live.settings.retention = 7;
    live.question = input_target(false, true, -3);
    assert_eq!(live.question, Some(-3));
    assert_eq!(input_target(true, true, -3), None);
    let cfg = live.voice_settings();
    assert!(cfg.provider.is_none());
    assert_eq!(cfg.retention, 0);
    let (tx, rx) = mpsc::channel();
    assert!(live.send_question(&tx, "Teste?".into()));
    assert!(matches!(rx.try_recv(),Ok(Update::Question(-3,s)) if s=="Teste?"));
    live.question = None;
    assert!(!live.send_question(&tx, "Ditado".into()));
    assert_eq!(live.voice_settings().retention, 7);
    assert!(live.voice_settings().provider.is_some());
}

#[test]
fn nemotron_dictation_never_uses_the_external_audio_provider() {
    let mut live = Live::default();
    live.settings.provider = Some(rustwhisper::cloud::Provider::Groq);
    live.settings.retention = 7;
    live.nemotron = true;
    let voice = live.voice_settings();
    assert_eq!(voice.provider, None);
    assert_eq!(voice.retention, 7);
    assert_eq!(
        live.settings.provider,
        Some(rustwhisper::cloud::Provider::Groq)
    );
}
