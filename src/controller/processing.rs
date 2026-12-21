use super::*;
use rustwhisper::{
    correction::Corrector,
    history::vocabulary::{self, Rule},
};
use std::sync::mpsc::{SyncSender, TryRecvError};

pub(super) struct Draft {
    pub original: String,
    response: Option<Receiver<Result<String>>>,
    deadline: Instant,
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
}
