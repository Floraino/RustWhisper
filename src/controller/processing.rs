use super::*;
use rustwhisper::{
    cloud::Route,
    history::vocabulary::{self, Rule},
    language::Language,
    tone::{self, Tone},
};
use std::sync::mpsc::TryRecvError;

pub(super) struct Draft {
    pub original: String,
    response: Option<Receiver<Result<String>>>,
    deadline: Instant,
    cancel: Option<Cancel>,
}

impl Live {
    // O aplicativo em foco só é consultado quando a correção já está autorizada.
    pub(super) fn remote_review(
        &self,
        policy: Option<(Route, bool)>,
        front: impl FnOnce() -> Option<usize>,
    ) -> Option<(Route, Tone)> {
        // A conferência de números, datas e negações só entende português do Brasil.
        if self.question.is_some()
            || self.settings.provider.is_some()
            || self.settings.language != Language::default()
        {
            return None;
        }
        let (route, _) = policy.filter(|(_, enabled)| *enabled)?;
        let app = if self.note.is_some() {
            tone::OTHER
        } else {
            front()?
        };
        let tone = self.settings.tones.get(app);
        (tone != Tone::Original).then_some((route, tone))
    }
}

impl Draft {
    pub fn remote(original: String, route: Route, tone: Tone) -> Self {
        let (reply, response) = mpsc::channel();
        let cancel = Cancel::default();
        let flag = cancel.0.clone();
        let text = original.clone();
        let deadline = Instant::now() + Duration::from_secs(3);
        std::thread::spawn(move || {
            let result = rustwhisper::correction::correct_remote(route, tone, &text, &flag);
            let _ = reply.send(result);
        });
        Self {
            original,
            response: Some(response),
            deadline,
            cancel: Some(cancel),
        }
    }

    pub fn external(&self) -> bool {
        self.cancel.is_some()
    }

    pub fn new(original: String) -> Self {
        Self {
            original,
            response: None,
            deadline: Instant::now(),
            cancel: None,
        }
    }

    pub fn poll(&self, rules: &[Rule], date: &str, time: &str) -> Option<(String, &'static str)> {
        let corrected = match &self.response {
            Some(rx) if Instant::now() < self.deadline => match rx.try_recv() {
                Err(TryRecvError::Empty) => return None,
                Ok(Ok(text)) if vocabulary::preserves(rules, &self.original, &text) => Some(text),
                _ => None,
            },
            _ => None,
        };
        let warning = if self.response.is_some() && corrected.is_none() {
            "Sem revisão da IA."
        } else {
            ""
        };
        let text = corrected.as_deref().unwrap_or(&self.original);
        Some(match vocabulary::expand(rules, text, date, time) {
            Ok(value) => (value, warning),
            Err(_) => (
                self.original.clone(),
                "Texto longo demais para expandir. Mantive o original.",
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustwhisper::history::vocabulary::Kind;

    fn pending() -> (mpsc::Sender<Result<String>>, Draft) {
        let (reply, rx) = mpsc::channel();
        (
            reply,
            Draft {
                original: "bom dia minha assinatura".into(),
                cancel: None,
                response: Some(rx),
                deadline: Instant::now() + Duration::from_secs(3),
            },
        )
    }

    fn poll(draft: &Draft) -> Option<(String, &'static str)> {
        let rule = Rule {
            id: 1,
            kind: Kind::Snippet,
            trigger: "minha assinatura".into(),
            value: "Equipe\n{{data}} {{hora}}".into(),
        };
        draft.poll(&[rule], "02/03/2026", "16:05")
    }

    #[test]
    fn corrects_before_expanding_and_protects_triggers() {
        let (tx, draft) = pending();
        assert!(poll(&draft).is_none());
        tx.send(Ok("Bom dia, minha assinatura.".into())).unwrap();
        assert_eq!(
            poll(&draft),
            Some(("Bom dia, Equipe\n02/03/2026 16:05.".into(), ""))
        );
        let (tx, draft) = pending();
        tx.send(Ok("Bom dia, minha, assinatura.".into())).unwrap();
        let (text, warning) = poll(&draft).unwrap();
        assert_eq!(text, "bom dia Equipe\n02/03/2026 16:05");
        assert!(!warning.is_empty());
    }

    #[test]
    fn never_waits_for_late_or_failed_corrections() {
        for expired in [true, false] {
            let (tx, mut draft) = pending();
            if expired {
                draft.deadline = Instant::now();
                tx.send(Ok("Bom dia, minha assinatura.".into())).unwrap();
            } else {
                drop(tx);
            }
            let (text, warning) = poll(&draft).unwrap();
            assert_eq!(text, "bom dia Equipe\n02/03/2026 16:05");
            assert!(!warning.is_empty());
        }
        let (tx, draft) = pending();
        drop(draft);
        assert!(tx.send(Ok("atrasado".into())).is_err());
    }

    #[test]
    fn no_model_needed_for_snippets() {
        let draft = Draft::new("minha assinatura".into());
        assert_eq!(poll(&draft), Some(("Equipe\n02/03/2026 16:05".into(), "")));
    }

    #[test]
    fn external_review_requires_a_local_final_dictation_and_its_own_permission() {
        use rustwhisper::cloud::Provider;
        let mut live = Live::default();
        let enabled = Some((Route::RouterFree, true));
        let unread = || panic!("consultou o aplicativo sem autorização");
        assert_eq!(live.remote_review(None, unread), None);
        assert_eq!(
            live.remote_review(Some((Route::RouterFree, false)), unread),
            None
        );
        live.question = Some(-1);
        assert_eq!(live.remote_review(enabled, unread), None);
        live.question = None;
        live.settings.provider = Some(Provider::Groq);
        assert_eq!(live.remote_review(enabled, unread), None);
        live.settings.provider = None;
        for tag in ["en-US", "auto", "pt-PT"] {
            live.settings.language = Language::from_tag(tag).unwrap();
            assert_eq!(live.remote_review(enabled, unread), None);
        }
        live.settings.language = Language::default();
        live.note = Some(1);
        assert_eq!(
            live.remote_review(enabled, unread),
            Some((Route::RouterFree, Tone::Neutral))
        );
    }

    #[test]
    fn each_app_uses_its_tone_and_the_unchanged_one_sends_nothing() {
        let mut live = Live::default();
        let enabled = Some((Route::RouterFree, true));
        let review = |live: &Live, program: &str| {
            live.remote_review(enabled, || tone::find(program, String::new))
                .map(|(_, tone)| tone)
        };
        assert_eq!(review(&live, "outlook"), Some(Tone::Formal));
        assert_eq!(review(&live, "whatsapp"), Some(Tone::Casual));
        assert_eq!(review(&live, "code"), None);
        assert_eq!(review(&live, "com.jetbrains.intellij"), None);
        // Sem saber o destino, ele pode ser um aplicativo marcado como Sem alteração.
        assert_eq!(review(&live, ""), None);
        live.settings.tones.set(tone::OTHER, Tone::Original);
        assert_eq!(review(&live, "notepad"), None);
    }
}
