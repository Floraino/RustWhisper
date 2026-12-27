//! Mil palavras frequentes em pedidos a uma IA, com categoria e um exemplo de bom uso.
//! Contagem feita na parte em português do WildChat-1M (Ai2, ODC-BY 1.0).
use super::plain;
use std::collections::HashSet;
use std::sync::LazyLock;

pub const SOURCE: &str = "Contagem própria em pedidos em português do WildChat-1M (Ai2), licença ODC-BY 1.0. Os exemplos foram escritos para o aplicativo.";
/// Pessoas diferentes na amostra.
pub const PEOPLE: u32 = 2170;
const VAGUE: &str = "Palavras vagas";

pub struct Word {
    pub category: usize,
    pub name: &'static str,
    pub example: &'static str,
    /// Em quantas pessoas da amostra a palavra apareceu.
    pub people: u32,
    forms: Vec<String>,
    key: String,
}

pub struct Base {
    /// Nome da categoria e a orientação de uso dela.
    pub categories: Vec<(&'static str, &'static str)>,
    pub words: Vec<Word>,
}

pub static BASE: LazyLock<Base> = LazyLock::new(|| {
    let mut base = Base {
        categories: vec![],
        words: vec![],
    };
    for line in include_str!("words.txt").lines() {
        if let Some((name, tip)) = line.strip_prefix("# ").and_then(|l| l.split_once('|')) {
            base.categories.push((name, tip));
            continue;
        }
        let mut parts = line.split('|');
        if let (Some(people), Some(forms), Some(example)) =
            (parts.next(), parts.next(), parts.next())
        {
            base.words.push(Word {
                category: base.categories.len() - 1,
                name: forms.split(", ").next().unwrap_or(forms),
                example,
                people: people.parse().unwrap_or(0),
                forms: forms.split(", ").map(|f| plain(f).trim().into()).collect(),
                key: plain(&format!("{forms} {example}")),
            });
        }
    }
    base
});

/// Pesquisa sem diferenciar acentos nem maiúsculas. O nome da palavra vem antes do exemplo.
pub fn find(query: &str, category: Option<usize>) -> Vec<&'static Word> {
    let query = plain(query);
    let query = query.trim();
    let mut found: Vec<_> = BASE
        .words
        .iter()
        .filter(|w| category.is_none_or(|c| c == w.category) && w.key.contains(query))
        .collect();
    found.sort_by_key(|w| {
        let named = !query.is_empty() && w.forms.iter().any(|f| f.starts_with(query));
        (!named, std::cmp::Reverse(w.people))
    });
    found
}

/// As palavras vagas vêm primeiro e as muito comuns por último, porque dizem menos do pedido.
pub(super) fn said(speech: &str) -> Vec<&'static Word> {
    let text = plain(speech);
    let speech: HashSet<_> = text.split_whitespace().collect();
    // "e-mail" vira duas palavras na comparação.
    let heard = |f: &String| {
        speech.contains(f.as_str()) || f.contains(' ') && text.contains(&format!(" {f} "))
    };
    let mut found: Vec<_> = BASE
        .words
        .iter()
        .filter(|w| w.forms.iter().any(heard))
        .collect();
    found.sort_by_key(|w| (!w.vague(), w.people));
    found
}

impl Word {
    pub(super) fn vague(&self) -> bool {
        self.is(VAGUE)
    }

    pub(super) fn is(&self, category: &str) -> bool {
        BASE.categories[self.category].0 == category
    }
}
