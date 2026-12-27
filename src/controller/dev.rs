use super::*;
use rustwhisper::cloud::Route;
use rustwhisper::dev::{self, Config, Proposal};

/// O que vale para um ditado do Modo Dev, decidido quando a fala começa.
pub(super) struct Plan {
    words: String,
    route: Option<Route>,
    cancel: Cancel,
}

impl Plan {
    pub fn new(
        live: &Live,
        config: Option<Config>,
        front: impl FnOnce(&Config) -> bool,
    ) -> Option<Self> {
        let config = config?;
        // A base e a conferência de fatos foram escritas para o português do Brasil.
        (config.enabled
            && live.note.is_none()
            && live.question.is_none()
            && live.settings.language == rustwhisper::language::Language::default()
            && front(&config))
        .then(|| Self {
            words: config.words,
            route: Route::selected().ok().flatten(),
            cancel: Cancel::default(),
        })
    }

    pub fn external(&self) -> bool {
        self.route.is_some()
    }

    pub fn start(&self, id: u64, speech: String, results: Sender<Action>) {
        let (words, route) = (self.words.clone(), self.route);
        let flag = self.cancel.0.clone();
        std::thread::spawn(move || {
            let ai = route.map(|route| {
                move |messages| rustwhisper::cloud::chat::improve(route, messages, &flag)
            });
            let proposal = dev::prepare(&words, &speech, ai);
            let _ = results.send(Action::Proposal(id, proposal));
        });
    }
}

impl Live {
    pub(super) fn propose(&mut self, proposal: Proposal) {
        self.text = dev::compose(
            &proposal.request,
            proposal.suggestions.iter().map(String::as_str),
        )
        .into();
        self.proposal = Some(Arc::new(proposal));
    }

    /// O painel só reescreve um texto que ainda está em conferência no Modo Dev.
    pub(super) fn rewrite(&mut self, id: u64, stage: Stage, text: &str) {
        if self.proposal.is_some() && stage == Stage::Review && id == self.id {
            self.text = dev::compose(text, std::iter::empty()).into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enabled() -> Option<Config> {
        Some(Config {
            enabled: true,
            ..Default::default()
        })
    }

    #[test]
    fn other_dictations_never_look_at_the_front_program() {
        let unread = |_: &Config| panic!("consultou o programa sem necessidade");
        let mut live = Live::default();
        assert!(Plan::new(&live, None, unread).is_none());
        assert!(Plan::new(&live, Some(Config::default()), unread).is_none());
        live.note = Some(1);
        assert!(Plan::new(&live, enabled(), unread).is_none());
        live.note = None;
        live.question = Some(-1);
        assert!(Plan::new(&live, enabled(), unread).is_none());
        live.question = None;
        assert!(Plan::new(&live, enabled(), |_| false).is_none());
    }

    #[test]
    fn only_the_current_proposal_can_be_rewritten() {
        let mut live = Live {
            id: 4,
            text: "ditado comum".into(),
            ..Default::default()
        };
        live.rewrite(4, Stage::Review, "outro");
        assert_eq!(&*live.text, "ditado comum");
        live.propose(Proposal {
            speech: "faz um modal".into(),
            request: "Crie um modal.".into(),
            suggestions: vec!["Fechar com Esc".into()],
            notice: "",
        });
        assert!(live.text.contains("1) Fechar com Esc"));
        live.rewrite(3, Stage::Review, "atrasado");
        live.rewrite(4, Stage::Transcribing, "cedo");
        assert!(live.text.starts_with("Crie um modal."));
        live.rewrite(4, Stage::Review, "linha 1\nlinha 2");
        assert_eq!(&*live.text, "linha 1 linha 2");
    }
}
