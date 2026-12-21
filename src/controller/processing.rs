use super::*;
use rustwhisper::{
    cloud::Route,
    correction::Corrector,
    history::vocabulary::{self, Rule},
};
use std::sync::mpsc::{SyncSender, TryRecvError};

pub(super) struct Draft {
    pub original: String,
    response: Option<Receiver<Result<String>>>,
    deadline: Instant,
    cancel: Option<Cancel>,
}

impl Live {
    pub(super) fn remote_review(&self, policy: Option<(Route, bool)>) -> Option<Route> {
        if self.question.is_some() || self.settings.correct || self.settings.provider.is_some() {
            return None;
        }
        policy
            .filter(|(_, enabled)| *enabled)
            .map(|(route, _)| route)
    }
}

enum Job {
    Warm,
    Correct(String, Instant, Sender<Result<String>>),
}

pub(super) struct Worker(SyncSender<Job>);
impl Worker {
    pub fn start() -> Self {
        let (send, work) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let mut model = Corrector::default();
            let mut ready: Option<Instant> = None;
            while let Ok(job) = work.recv() {
                match job {
                    Job::Warm
                        if ready.is_none_or(|at| at.elapsed() >= Duration::from_secs(240)) =>
                    {
                        ready = model.warm().ok().map(|_| Instant::now());
                    }
                    Job::Correct(text, deadline, reply) if Instant::now() < deadline => {
                        let _ = reply.send(model.correct(&text));
                    }
                    _ => {}
                }
            }
        });
        Self(send)
    }

    pub fn warm(&self) {
        let _ = self.0.try_send(Job::Warm);
    }
}

impl Draft {
    pub fn remote(original: String, route: Route) -> Self {
        let (reply, response) = mpsc::channel();
        let cancel = Cancel::default();
        let flag = cancel.0.clone();
        let text = original.clone();
        let deadline = Instant::now() + Duration::from_secs(3);
        std::thread::spawn(move || {
            let result = rustwhisper::correction::correct_remote(route, &text, &flag);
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

    pub fn new(original: String, worker: Option<&Worker>) -> Self {
        let deadline = Instant::now() + Duration::from_secs(3);
        let response = worker.map(|worker| {
            let (reply, rx) = mpsc::channel();
            // Se a fila estiver cheia, o canal fecha e o texto segue sem revisão.
            let _ = worker
                .0
                .try_send(Job::Correct(original.clone(), deadline, reply));
            rx
        });
        Self {
            original,
            response,
            deadline,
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
        let draft = Draft::new("minha assinatura".into(), None);
        assert_eq!(poll(&draft), Some(("Equipe\n02/03/2026 16:05".into(), "")));
    }
    #[test]
    fn external_review_requires_a_local_final_dictation_and_its_own_permission() {
        use rustwhisper::cloud::{Provider, Route};
        let mut live = Live::default();
        let enabled = Some((Route::RouterFree, true));
        assert_eq!(live.remote_review(None), None);
        assert_eq!(live.remote_review(Some((Route::RouterFree, false))), None);
        assert_eq!(live.remote_review(enabled), Some(Route::RouterFree));
        live.question = Some(-1);
        assert_eq!(live.remote_review(enabled), None);
        live.question = None;
        live.settings.correct = true;
        assert_eq!(live.remote_review(enabled), None);
        live.settings.correct = false;
        live.settings.provider = Some(Provider::Groq);
        assert_eq!(live.remote_review(enabled), None);
    }
}
