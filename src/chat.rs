#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Note(i64),
    Dictation(i64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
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
