use super::*;
use rustwhisper::cloud::Route;
use rustwhisper::dev::{self, Config, Proposal};
use rustwhisper::language::Language;

/// O destino de um ditado do Modo Dev, decidido quando a fala começa.
pub(super) struct Plan {
    program: (String, String),
    external: bool,
    cancel: Cancel,
}

impl Plan {
    pub fn new(
        live: &Live,
        config: Option<Config>,
        program: impl FnOnce() -> Option<(String, String)>,
    ) -> Option<Self> {
        let config = config.filter(|c| c.enabled)?;
        // A base e a conferência de fatos foram escritas para o português do Brasil.
        let language = live.settings.language;
        if live.note.is_some()
            || live.question.is_some()
            || !(language == Language::default() || Some(language) == Language::from_tag("auto"))
        {
            return None;
        }
        let program = program()?;
        config.covers(&program.0, &program.1).then(|| Self {
            program,
            external: false,
            cancel: Cancel::default(),
        })
    }

    pub fn external(&self) -> bool {
        self.external
    }

    /// Quem desligou o modo ou retirou a autorização durante a fala não envia nada.
    fn route(&self, config: &Config) -> Option<Route> {
        config
            .covers(&self.program.0, &self.program.1)
            .then(|| config.route())
            .flatten()
    }

    pub fn start(&mut self, id: u64, speech: String, results: Sender<Action>) {
        let config = Config::load().ok().flatten().unwrap_or_default();
        let route = self.route(&config);
        self.external = route.is_some();
        let flag = self.cancel.0.clone();
        std::thread::spawn(move || {
            let ai = route.map(|route| {
                move |messages| rustwhisper::cloud::chat::improve(route, messages, &flag)
            });
            let proposal = dev::prepare(&config.words, &speech, ai);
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
    pub(super) fn rewrite(&mut self, id: u64, stage: Stage, text: &str) -> bool {
        let current = self.proposal.is_some() && stage == Stage::Review && id == self.id;
        if current {
            self.text = dev::compose(text, std::iter::empty()).into();
        }
        current && !self.text.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enabled() -> Option<Config> {
        Some(Config {
            enabled: true,
            programs: [true; dev::PROGRAMS.len()],
            ..Default::default()
        })
    }

    #[test]
    fn other_dictations_never_look_at_the_front_program() {
        let unread = || panic!("consultou o programa sem necessidade");
        let mut live = Live::default();
        assert!(Plan::new(&live, None, unread).is_none());
        assert!(Plan::new(&live, Some(Config::default()), unread).is_none());
        live.note = Some(1);
        assert!(Plan::new(&live, enabled(), unread).is_none());
        live.note = None;
        live.question = Some(-1);
        assert!(Plan::new(&live, enabled(), unread).is_none());
        live.question = None;
        assert!(Plan::new(&live, enabled(), || None).is_none());
    }

    #[test]
    fn turning_it_off_while_speaking_withdraws_the_ai() {
        let mut live = Live::default();
        let front = || Some(("code".to_owned(), String::new()));
        assert!(
            Plan::new(&live, enabled(), || Some((
                "whatsapp".into(),
                String::new()
            )))
            .is_none()
        );
        live.settings.language = Language::from_tag("en-US").unwrap();
        assert!(Plan::new(&live, enabled(), front).is_none());
        live.settings.language = Language::from_tag("auto").unwrap();
        let plan = Plan::new(&live, enabled(), front).unwrap();
        assert_eq!(plan.route(&Config::default()), None);
    }

    #[test]
    fn only_the_current_proposal_can_be_rewritten() {
        let mut live = Live {
            id: 4,
            text: "ditado comum".into(),
            ..Default::default()
        };
        assert!(!live.rewrite(4, Stage::Review, "outro"));
        assert_eq!(&*live.text, "ditado comum");
        live.propose(Proposal {
            speech: "faz um modal".into(),
            request: "Crie um modal.".into(),
            suggestions: vec!["Fechar com Esc".into()],
            notice: "",
        });
        assert!(live.text.contains("1) Fechar com Esc"));
        assert!(!live.rewrite(3, Stage::Review, "atrasado"));
        assert!(!live.rewrite(4, Stage::Transcribing, "cedo"));
        assert!(live.text.starts_with("Crie um modal."));
        assert!(!live.rewrite(4, Stage::Review, " "));
        assert!(live.rewrite(4, Stage::Review, "linha 1\nlinha 2"));
        assert_eq!(&*live.text, "linha 1 linha 2");
    }
}
