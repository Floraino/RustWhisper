#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Formal,
    Casual,
    Neutral,
    Original,
}

impl Tone {
    pub const ALL: [Self; 4] = [Self::Formal, Self::Casual, Self::Neutral, Self::Original];

    pub fn name(self) -> &'static str {
        match self {
            Self::Formal => "Formal",
            Self::Casual => "Casual",
            Self::Neutral => "Neutro",
            Self::Original => "Sem alteração",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Formal => "formal",
            Self::Casual => "casual",
            Self::Neutral => "neutral",
            Self::Original => "original",
        }
    }
}

pub struct App {
    pub name: &'static str,
    id: &'static str,
    start: Tone,
    // Executáveis do Windows sem extensão e identificadores do macOS, em minúsculas.
    programs: &'static [&'static str],
    sites: &'static [&'static str],
}

pub const APPS: [App; 10] = [
    App {
        name: "Outlook",
        id: "outlook",
        start: Tone::Formal,
        programs: &["outlook", "olk", "com.microsoft.outlook"],
        sites: &["outlook"],
    },
    App {
        name: "Gmail",
        id: "gmail",
        start: Tone::Formal,
        programs: &[],
        sites: &["gmail"],
    },
    App {
        name: "WhatsApp",
        id: "whatsapp",
        start: Tone::Casual,
        programs: &["whatsapp", "whatsapp.root", "net.whatsapp.whatsapp"],
        sites: &["whatsapp", "whatsapp web"],
    },
    App {
        name: "Telegram",
        id: "telegram",
        start: Tone::Casual,
        programs: &["telegram", "ru.keepcoder.telegram", "com.tdesktop.telegram"],
        sites: &["telegram", "telegram web"],
    },
    App {
        name: "Discord",
        id: "discord",
        start: Tone::Casual,
        programs: &["discord", "discordptb", "discordcanary", "com.hnc.discord"],
        sites: &["discord"],
    },
    App {
        name: "Teams",
        id: "teams",
        start: Tone::Neutral,
        programs: &["ms-teams", "teams", "com.microsoft.teams2"],
        sites: &["microsoft teams"],
    },
    App {
        name: "Slack",
        id: "slack",
        start: Tone::Neutral,
        programs: &["slack", "com.tinyspeck.slackmacgap"],
        sites: &["slack"],
    },
    App {
        name: "Word",
        id: "word",
        start: Tone::Neutral,
        programs: &["winword", "com.microsoft.word"],
        sites: &[],
    },
    App {
        name: "Editores de código e terminais",
        id: "code",
        start: Tone::Original,
        programs: &[
            "code",
            "code - insiders",
            "cursor",
            "windsurf",
            "zed",
            "devenv",
            "idea64",
            "pycharm64",
            "webstorm64",
            "rider64",
            "clion64",
            "goland64",
            "phpstorm64",
            "rustrover64",
            "studio64",
            "sublime_text",
            "notepad++",
            "windowsterminal",
            "openconsole",
            "conhost",
            "cmd",
            "powershell",
            "pwsh",
            "alacritty",
            "wezterm-gui",
            "mintty",
            "com.microsoft.vscode",
            "com.todesktop.230313mzl4w4u92",
            "dev.zed.zed",
            "com.apple.dt.xcode",
            "com.sublimetext.4",
            "com.apple.terminal",
            "com.googlecode.iterm2",
            "vscodium",
            "com.vscodium",
            "com.microsoft.vscodeinsiders",
            "com.exafunction.windsurf",
            "com.google.android.studio",
            "org.alacritty",
            "com.github.wez.wezterm",
            "net.kovidgoyal.kitty",
            "com.mitchellh.ghostty",
            "warp",
            "dev.warp.warp-stable",
            "eclipse",
            "neovide",
            "gvim",
            "emacs",
            "datagrip64",
            "rubymine64",
            "dataspell64",
            "tabby",
            "hyper",
        ],
        sites: &[],
    },
    App {
        name: "Outros aplicativos",
        id: "other",
        start: Tone::Neutral,
        programs: &[],
        sites: &[],
    },
];

pub const OTHER: usize = APPS.len() - 1;

// O Windows mostra alguns aplicativos da loja dentro do ApplicationFrameHost.
const HOSTS: [&str; 16] = [
    "chrome",
    "msedge",
    "firefox",
    "brave",
    "opera",
    "vivaldi",
    "arc",
    "applicationframehost",
    "com.google.chrome",
    "com.microsoft.edgemac",
    "org.mozilla.firefox",
    "com.brave.browser",
    "com.operasoftware.opera",
    "com.vivaldi.vivaldi",
    "company.thebrowser.browser",
    "com.apple.safari",
];

/// Programas em que uma mesma janela troca de site ou aplicativo.
pub fn is_host(program: &str) -> bool {
    HOSTS.contains(&program.to_lowercase().as_str())
}

/// Índice em APPS. O título só é pedido quando o programa hospeda vários destinos.
/// Sem programa ou título não há destino, e quem chama não deve enviar nada.
pub fn find(program: &str, title: impl FnOnce() -> String) -> Option<usize> {
    let program = program.to_lowercase();
    if program.is_empty() {
        return None;
    }
    if is_host(&program) {
        let title = title();
        return (!title.trim().is_empty()).then(|| site(&title).unwrap_or(OTHER));
    }
    // Cada editor da JetBrains tem o próprio identificador no Mac.
    let program = if program.starts_with("com.jetbrains.") {
        "idea64"
    } else {
        &program
    };
    Some(
        APPS.iter()
            .position(|app| app.programs.contains(&program))
            .unwrap_or(OTHER),
    )
}

// Retira contadores de avisos e de outras abas.
fn label(part: &str) -> &str {
    let mut part = part.trim().trim_start_matches('•').trim_start();
    if let Some((count, rest)) = part.strip_prefix('(').and_then(|p| p.split_once(") "))
        && count.starts_with(|c: char| c.is_ascii_digit())
    {
        part = rest;
    }
    for separator in [" e mais ", " and "] {
        if let Some((page, rest)) = part.rsplit_once(separator)
            && rest.starts_with(|c: char| c.is_ascii_digit())
        {
            part = page;
        }
    }
    part.trim()
}

fn site(title: &str) -> Option<usize> {
    const BROWSERS: [&str; 7] = [
        "Google Chrome",
        "Microsoft Edge",
        "Mozilla Firefox",
        "Chromium",
        "Brave",
        "Opera",
        "Vivaldi",
    ];
    let title = title.replace('\u{200b}', "");
    let known = |name: &str| {
        let name = name.to_lowercase();
        APPS.iter()
            .position(|app| app.sites.contains(&name.as_str()))
    };
    // O Discord é o único que põe o próprio nome no começo.
    let discord = title
        .split_once(" | ")
        .is_some_and(|(first, _)| label(first) == "Discord");
    let title = title
        .replace(" — ", " - ")
        .replace(" – ", " - ")
        .replace(" | ", " - ");
    let mut parts: Vec<_> = title.split(" - ").map(label).collect();
    let browser = parts
        .iter()
        .rposition(|part| BROWSERS.iter().any(|name| part.starts_with(name)));
    let edge = browser.is_some_and(|i| parts[i].starts_with("Microsoft Edge"));
    if let Some(i) = browser {
        parts.truncate(i);
    }
    // Só o fim identifica o site. O começo pode ser o assunto de um e-mail.
    let last = parts.pop()?;
    let end = known(last).or_else(|| {
        // shortcut: o Edge acrescenta o nome livre do perfil, então um resultado "WhatsApp - Site"
        // sem perfil passa por WhatsApp. Ler o endereço da página se isso atrapalhar.
        edge.then(|| parts.pop().and_then(known)).flatten()
    });
    end.or_else(|| discord.then(|| known("discord")).flatten())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones([Tone; APPS.len()]);

impl Default for Tones {
    fn default() -> Self {
        Self(std::array::from_fn(|i| APPS[i].start))
    }
}

impl Tones {
    pub fn get(self, app: usize) -> Tone {
        self.0[app]
    }

    pub fn set(&mut self, app: usize, tone: Tone) {
        self.0[app] = tone;
    }

    pub(crate) fn encode(self) -> String {
        let pairs: Vec<_> = APPS
            .iter()
            .zip(self.0)
            .map(|(app, tone)| format!("{}={}", app.id, tone.id()))
            .collect();
        pairs.join(",")
    }

    pub(crate) fn decode(saved: &str) -> Self {
        let mut tones = Self::default();
        for (app, tone) in saved.split(',').filter_map(|pair| pair.split_once('=')) {
            if let Some(i) = APPS.iter().position(|a| a.id == app)
                && let Some(tone) = Tone::ALL.into_iter().find(|t| t.id() == tone)
            {
                tones.set(i, tone);
            }
        }
        tones
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(program: &str, title: &str) -> &'static str {
        APPS[find(program, || title.into()).unwrap()].name
    }

    #[test]
    fn starts_with_the_agreed_tones() {
        let tones = Tones::default();
        for (program, tone) in [
            ("OUTLOOK", Tone::Formal),
            ("olk", Tone::Formal),
            ("WhatsApp", Tone::Casual),
            ("WhatsApp.Root", Tone::Casual),
            ("Telegram", Tone::Casual),
            ("Discord", Tone::Casual),
            ("ms-teams", Tone::Neutral),
            ("slack", Tone::Neutral),
            ("WINWORD", Tone::Neutral),
            ("notepad", Tone::Neutral),
            ("Code", Tone::Original),
            ("WindowsTerminal", Tone::Original),
            ("datagrip64", Tone::Original),
            ("emacs", Tone::Original),
            ("com.jetbrains.intellij.ce", Tone::Original),
        ] {
            // Um título fora dos navegadores nunca é lido.
            let app = find(program, || panic!("leu o título de {program}")).unwrap();
            assert_eq!(tones.get(app), tone, "{program}");
        }
    }

    #[test]
    fn recognizes_sites_in_the_usual_browser_titles() {
        for (program, title, expected) in [
            ("chrome", "(2) WhatsApp - Google Chrome", "WhatsApp"),
            ("chrome", "WhatsApp Web", "WhatsApp"),
            (
                "chrome",
                "Caixa de entrada (3) - ana@exemplo.invalid - Gmail - Google Chrome",
                "Gmail",
            ),
            (
                "firefox",
                "Email – Ana – Outlook — Mozilla Firefox",
                "Outlook",
            ),
            (
                "msedge",
                "(1) WhatsApp e mais 3 páginas - Pessoal - Microsoft\u{200b} Edge",
                "WhatsApp",
            ),
            (
                "msedge",
                "Chat | Ana | Microsoft Teams and 1 more page - Work - Microsoft\u{200b} Edge",
                "Teams",
            ),
            ("brave", "• Discord | #geral | Equipe - Brave", "Discord"),
            (
                "chrome",
                "geral (Canal) - Equipe - Slack - Google Chrome",
                "Slack",
            ),
            ("com.apple.safari", "Telegram Web", "Telegram"),
            ("applicationframehost", "WhatsApp", "WhatsApp"),
        ] {
            assert_eq!(name(program, title), expected, "{title}");
        }
    }

    #[test]
    fn a_subject_or_search_about_another_service_does_not_choose_its_tone() {
        for (title, expected) in [
            (
                "WhatsApp - ana@exemplo.invalid - Gmail - Google Chrome",
                "Gmail",
            ),
            (
                "Discord - Pesquisa Google - Google Chrome",
                "Outros aplicativos",
            ),
            (
                "Discord | Novidades - ana@exemplo.invalid - Gmail - Google Chrome",
                "Gmail",
            ),
            ("WhatsApp – Wikipédia - Google Chrome", "Outros aplicativos"),
            ("Contrato do Outlook - Google Chrome", "Outros aplicativos"),
            ("Google Chrome", "Outros aplicativos"),
        ] {
            assert_eq!(name("chrome", title), expected, "{title}");
        }
        assert_eq!(name("bloco", "WhatsApp"), "Outros aplicativos");
    }

    #[test]
    fn an_unreadable_destination_is_unknown_instead_of_another_app() {
        assert_eq!(find("", || panic!("leu o título")), None);
        assert_eq!(find("chrome", String::new), None);
    }

    #[test]
    fn saved_choices_survive_unknown_entries_and_new_apps() {
        let mut tones = Tones::default();
        tones.set(0, Tone::Casual);
        tones.set(OTHER, Tone::Original);
        assert_eq!(Tones::decode(&tones.encode()), tones);
        assert_eq!(Tones::decode(""), Tones::default());
        let partial = Tones::decode("removido=formal,slack=casual,word=inexistente,lixo");
        let mut expected = Tones::default();
        expected.set(6, Tone::Casual);
        assert_eq!(partial, expected);
    }
}
