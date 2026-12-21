use crate::{cloud::Provider, history::History};
use anyhow::{Result, ensure};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Note(i64),
    Dictation(i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub revision: i64,
    pub origin: Origin,
    pub title: String,
    pub stamp: String,
    pub excerpt: String,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Scope {
    #[default]
    All,
    Folder(i64),
    Note(i64),
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Period {
    #[default]
    All,
    Today,
    Yesterday,
    Week,
    Month,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Filter {
    pub scope: Scope,
    pub period: Period,
}

#[derive(Debug)]
pub struct Answer {
    pub text: String,
    pub sources: Vec<Source>,
}

pub const NO_EVIDENCE: &str = "Não encontrei informações suficientes nas fontes selecionadas.";
pub struct Preview {
    pub question: String,
    pub provider: Provider,
    pub sources: Vec<Source>,
}

impl Preview {
    pub fn validate(&self, db: &History) -> Result<()> {
        for source in &self.sources {
            ensure!(
                db.source_current(source)?,
                "Uma fonte mudou. Revise a pergunta e tente novamente."
            );
        }
        Ok(())
    }
}

pub enum Decision {
    Empty,
    Local(Vec<Source>),
    Review(Preview),
}

pub fn decide(question: &str, sources: Vec<Source>, service: Option<Provider>) -> Result<Decision> {
    ensure!(
        !question.trim().is_empty()
            && question.len() <= 2048
            && !question.contains(|c: char| c.is_control() && !matches!(c, '\n' | '\t' | '\r')),
        "Escreva uma pergunta de até 2 KB."
    );
    Ok(if sources.is_empty() {
        Decision::Empty
    } else if let Some(provider) = service {
        Decision::Review(Preview {
            question: question.into(),
            sources,
            provider,
        })
    } else {
        Decision::Local(sources)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cloud::Provider, history::History};
    use anyhow::Result;

    #[test]
    fn cloud_requires_frozen_preview_and_current_sources() -> Result<()> {
        let mut db = History::open(":memory:".as_ref())?;
        db.save("O protótipo chega amanhã.", 900)?;
        let entry = db.recent()?.remove(0);
        let sources = vec![Source {
            revision: 0,
            origin: Origin::Dictation(entry.id),
            title: "Ditado".into(),
            stamp: entry.stamp,
            excerpt: entry.text,
        }];
        let p = Provider::OpenRouter;
        let Decision::Review(preview) = decide("Quando chega?", sources.clone(), Some(p))? else {
            panic!()
        };
        assert_eq!(preview.provider, p);
        assert_eq!(preview.question, "Quando chega?");
        assert!(preview.validate(&db).is_ok());
        assert!(matches!(
            decide("Quando chega?", sources, None)?,
            Decision::Local(_)
        ));
        assert!(matches!(
            decide("Quando chega?", vec![], Some(p))?,
            Decision::Empty
        ));
        assert_eq!(db.dictation_text(entry.id)?, "O protótipo chega amanhã.");
        db.delete(entry.id)?;
        assert!(db.dictation_text(entry.id).is_err());
        assert!(preview.validate(&db).is_err());
        assert!(decide(" ", vec![], Some(p)).is_err());
        Ok(())
    }
}
