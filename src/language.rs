#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    /// Código do Nemotron, também gravado nas preferências.
    pub tag: &'static str,
    pub name: &'static str,
}

const fn language(tag: &'static str, name: &'static str) -> Language {
    Language { tag, name }
}

// Só entram idiomas dos dois motores e com letras que a Noto Sans do aplicativo desenha.
pub const LANGUAGES: [Language; 27] = [
    language("pt-BR", "Português (Brasil)"),
    language("auto", "Detectar automaticamente"),
    language("de-DE", "Alemão"),
    language("bg-BG", "Búlgaro"),
    language("hr-HR", "Croata"),
    language("da-DK", "Dinamarquês"),
    language("sk-SK", "Eslovaco"),
    language("es-US", "Espanhol (América)"),
    language("es-ES", "Espanhol (Espanha)"),
    language("et-EE", "Estoniano"),
    language("fi-FI", "Finlandês"),
    language("fr-FR", "Francês"),
    language("nl-NL", "Holandês"),
    language("hu-HU", "Húngaro"),
    language("en-US", "Inglês (EUA)"),
    language("en-GB", "Inglês (Reino Unido)"),
    language("it-IT", "Italiano"),
    language("nb-NO", "Norueguês"),
    language("pl-PL", "Polonês"),
    language("pt-PT", "Português (Portugal)"),
    language("ro-RO", "Romeno"),
    language("ru-RU", "Russo"),
    language("sv-SE", "Sueco"),
    language("cs-CZ", "Tcheco"),
    language("tr-TR", "Turco"),
    language("uk-UA", "Ucraniano"),
    language("vi-VN", "Vietnamita"),
];

impl Default for Language {
    fn default() -> Self {
        LANGUAGES[0]
    }
}

impl Language {
    pub fn from_tag(tag: &str) -> Option<Self> {
        LANGUAGES.into_iter().find(|l| l.tag == tag)
    }

    /// Código de duas letras do Whisper e dos serviços externos. `None` pede detecção.
    pub fn code(self) -> Option<&'static str> {
        match self.tag {
            "auto" => None,
            "nb-NO" => Some("no"),
            tag => Some(&tag[..2]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_unique_and_translate_to_whisper_codes() {
        for (i, language) in LANGUAGES.into_iter().enumerate() {
            assert_eq!(Language::from_tag(language.tag), Some(language));
            assert!(LANGUAGES[i + 1..].iter().all(|l| l.name != language.name));
        }
        let code = |tag| Language::from_tag(tag).unwrap().code();
        assert_eq!(Language::default().code(), Some("pt"));
        assert_eq!(code("pt-PT"), Some("pt"));
        assert_eq!(code("nb-NO"), Some("no"));
        assert_eq!(code("auto"), None);
        assert_eq!(Language::from_tag("xx"), None);
    }
}
