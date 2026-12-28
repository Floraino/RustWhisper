//! Modo Dev: transforma um pedido falado num prompt melhor para IA de programação.
mod base;
pub mod words;

use crate::{cloud::Route, history::fold};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::PathBuf;

const INVALID: &str = "Não consegui ler o arquivo do Modo Dev. Ele continua desligado.";
const REPLY: &str = "Resposta inválida do Modo Dev.";
const MAX_IDEAS: usize = 6;
const MAX_SPEECH: usize = 4000;
const MAX_USES: usize = 12;
// Aparência e desempenho são os casos em que falta medida com mais frequência.
const UNMEASURED: [&str; 12] = [
    "bonito",
    "moderno",
    "profissional",
    "criativo",
    "elegante",
    "limpo",
    "leve",
    "rápido",
    "perfeito",
    "inteligente",
    "impressionante",
    "simples",
];
// Só quem pede uma mudança tem um resultado para testar.
const CHANGES: [&str; 34] = [
    "criar",
    "fazer",
    "adicionar",
    "remover",
    "corrigir",
    "alterar",
    "mudar",
    "melhorar",
    "implementar",
    "desenvolver",
    "construir",
    "tirar",
    "trocar",
    "colocar",
    "deixar",
    "ajustar",
    "integrar",
    "substituir",
    "simplificar",
    "otimizar",
    "refazer",
    "incluir",
    "inserir",
    "apagar",
    "excluir",
    "mover",
    "adaptar",
    "atualizar",
    "resolver",
    "configurar",
    "conectar",
    "alinhar",
    "ativar",
    "aplicar",
];
// Pedidos de texto ou resposta podem citar um site sem querer mexer nele.
const ANSWERS: [&str; 12] = [
    "explicar",
    "escrever",
    "resumir",
    "traduzir",
    "responder",
    "analisar",
    "comparar",
    "sugerir",
    "pesquisar",
    "listar",
    "dizer",
    "descrever",
];
const DONE: &str = "Ao terminar, testar o resultado e dizer o que mudou e o que não foi conferido";

/// Nome, executáveis e nomes de site aceitos no título do navegador.
pub const PROGRAMS: [(&str, &[&str], &[&str]); 6] = [
    ("Claude", &["claude"], &["claude"]),
    (
        "ChatGPT e Codex",
        &["chatgpt", "codex"],
        &["chatgpt", "codex"],
    ),
    ("Cursor", &["cursor"], &[]),
    ("T3 Code", &["t3 code"], &["t3 code"]),
    ("VS Code", &["code", "code - insiders"], &[]),
    (
        "Terminal",
        &["windowsterminal", "conhost", "powershell", "pwsh", "cmd"],
        &[],
    ),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub programs: [bool; PROGRAMS.len()],
    /// Apps e páginas que a pessoa acrescentou, pelo nome.
    pub others: Vec<String>,
    /// Uma linha por palavra: "como eu falo = termo".
    pub words: String,
    /// Destino que a pessoa autorizou para as falas deste modo. Vazio não envia nada.
    pub ai: String,
}

impl Config {
    pub fn load() -> Result<Option<Self>> {
        Self::read(&path()?)
    }

    /// Sem arquivo, o modo começa desligado. No Mac ele não aparece, pois ainda não reconhece programas.
    fn read(path: &std::path::Path) -> Result<Option<Self>> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(cfg!(windows).then(Self::default))
            }
            Err(_) => anyhow::bail!(INVALID),
        }
    }

    pub fn save(&self) -> Result<()> {
        words(&self.words)?;
        let path = path()?;
        let mut file = tempfile::NamedTempFile::new_in(path.parent().context(INVALID)?)?;
        std::io::Write::write_all(&mut file, self.encode().as_bytes())?;
        file.persist(path)?;
        Ok(())
    }

    fn encode(&self) -> String {
        let programs: Vec<_> = PROGRAMS
            .iter()
            .zip(self.programs)
            .filter(|(_, on)| *on)
            .map(|((name, ..), _)| *name)
            .collect();
        format!(
            "{:#}\n",
            json!({"ligado":self.enabled, "programas":programs, "outros":self.others, "palavras":self.words.lines().collect::<Vec<_>>(), "ia":self.ai})
        )
    }

    fn parse(text: &str) -> Result<Self> {
        let value: Value =
            serde_json::from_str(text.trim_start_matches('\u{feff}')).context(INVALID)?;
        let list = |name: &str| -> Result<Vec<&str>> {
            value[name]
                .as_array()
                .context(INVALID)?
                .iter()
                .map(|v| v.as_str().context(INVALID))
                .collect()
        };
        let programs = list("programas")?;
        let config = Self {
            enabled: value["ligado"].as_bool().context(INVALID)?,
            programs: PROGRAMS.map(|(name, ..)| programs.contains(&name)),
            // Arquivos anteriores à 0.18.5 não têm este campo.
            others: match &value["outros"] {
                Value::Null => vec![],
                _ => list("outros")?.into_iter().map(str::to_owned).collect(),
            },
            words: list("palavras")?.join("\n"),
            ai: value["ia"].as_str().unwrap_or_default().to_owned(),
        };
        words(&config.words).context(INVALID)?;
        Ok(config)
    }

    /// Trocar o destino em IA e consumo retira a autorização dada aqui.
    pub fn route(&self) -> Option<Route> {
        Route::selected()
            .ok()
            .flatten()
            .filter(|route| route.label() == self.ai)
    }

    /// O título só é usado em navegadores e não sai desta consulta.
    pub fn covers(&self, program: &str, title: &str) -> bool {
        let Some((host, name)) = destination(program, title) else {
            return false;
        };
        let built_in = || {
            PROGRAMS
                .iter()
                .zip(self.programs)
                .filter(|(_, on)| *on)
                .any(|((_, names, sites), _)| {
                    if host { sites } else { names }.contains(&name.as_str())
                })
        };
        self.enabled && (built_in() || self.others.iter().any(|other| key(other) == name))
    }

    /// Ligado, mas sem nenhum lugar onde agir.
    pub fn nowhere(&self) -> bool {
        self.enabled && !self.programs.contains(&true) && self.others.is_empty()
    }

    /// Acrescenta um app ou uma página. O mesmo nome vale para os dois.
    pub fn add(&mut self, name: &str) -> Result<()> {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        ensure!(
            !key(&name).is_empty(),
            "Escreva o nome do app ou da página."
        );
        ensure!(name.chars().count() <= 80, "Use um nome de até 80 letras.");
        ensure!(
            self.others.len() < 40,
            "Remova um item antes de adicionar outro."
        );
        ensure!(
            !self.others.iter().any(|other| key(other) == key(&name)),
            "Este item já está na lista."
        );
        self.others.push(name);
        Ok(())
    }

    /// Nomes das janelas abertas que o modo ainda não cobre.
    pub fn suggestions(&self, windows: &[(String, String)]) -> Vec<String> {
        let all = Self {
            enabled: true,
            programs: [true; PROGRAMS.len()],
            ..self.clone()
        };
        let mut names: Vec<String> = vec![];
        for (program, title) in windows {
            let name = if crate::tone::is_host(&program.to_lowercase()) {
                page(title)
            } else {
                Some(program.clone())
            };
            let Some(name) = name.filter(|n| !key(n).is_empty() && n.chars().count() <= 80) else {
                continue;
            };
            if !all.covers(program, title) && !names.iter().any(|n| key(n) == key(&name)) {
                names.push(name);
            }
        }
        names.sort_by_key(|name| fold(name));
        names
    }
}

/// Se é navegador, e o nome da página ou do programa pronto para comparar.
fn destination(program: &str, title: &str) -> Option<(bool, String)> {
    let host = crate::tone::is_host(&program.to_lowercase());
    let name = if host {
        key(&page(title)?)
    } else {
        key(program)
    };
    (!name.is_empty()).then_some((host, name))
}

// "T3 Code (Beta)" e "T3 Code (Alpha)" são o mesmo programa.
fn key(name: &str) -> String {
    let name = fold(name.trim());
    match name.strip_suffix(')').and_then(|n| n.rsplit_once(" (")) {
        Some((start, _)) => start.trim().to_owned(),
        None => name,
    }
}

// shortcut: o título não prova o endereço. Uma página chamada só "Claude" também passa.
// Ler o endereço exige acessibilidade do navegador, se isso virar um problema real.
fn page(title: &str) -> Option<String> {
    let mut parts: Vec<_> = title
        .split(" - ")
        .flat_map(|part| part.split(['—', '|']))
        .map(|part| part.trim().to_owned())
        .collect();
    let browser = parts.pop()?;
    // O Edge põe o nome do perfil entre a página e o navegador.
    if browser.to_lowercase().contains("edge") && parts.len() > 1 {
        parts.pop();
    }
    parts.pop()
}

fn path() -> Result<PathBuf> {
    Ok(crate::engine::data_dir()?.join("modo-dev.json"))
}

fn words(text: &str) -> Result<Vec<(String, String)>> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (spoken, term) = line
                .split_once('=')
                .map(|(a, b)| (a.trim(), b.trim()))
                .filter(|(a, b)| !plain(a).trim().is_empty() && !b.is_empty() && b.len() <= 120)
                .with_context(|| {
                    format!("Escreva \"como eu falo = termo\" em cada linha. Confira: {line}")
                })?;
            Ok((spoken.to_owned(), term.to_owned()))
        })
        .collect()
}

// Espaços nas pontas fazem a busca respeitar palavras inteiras.
fn plain(text: &str) -> String {
    let text: String = fold(text)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    format!(
        " {} ",
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}

// Espaços internos ficam como a pessoa escreveu, pois podem fazer parte de um exemplo.
fn one_line(text: &str) -> String {
    text.split(['\n', '\r', '\u{2028}', '\u{2029}'])
        .map(|line| line.replace(char::is_control, " ").trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub speech: String,
    pub request: String,
    pub suggestions: Vec<String>,
    pub notice: &'static str,
}

/// Reúne a base local e, se houver, a resposta da IA. Nunca perde a fala.
pub fn prepare(
    own: &str,
    speech: &str,
    ai: Option<impl FnOnce(Value) -> Result<String>>,
) -> Proposal {
    let (terms, ideas) = recognize(own, speech);
    let mut local = one_line(speech);
    let named: Vec<_> = terms
        .iter()
        .filter(|(spoken, term)| plain(spoken) != plain(term))
        .map(|(spoken, term)| format!("\"{spoken}\" = {term}"))
        .collect();
    if !named.is_empty() {
        local = format!("{local} (Termos: {}.)", named.join("; "));
    }
    let fallback = |notice| Proposal {
        speech: speech.to_owned(),
        request: local,
        suggestions: ideas.clone(),
        notice,
    };
    let Some(ai) = ai else {
        return fallback("Sem IA autorizada. Usei a base deste computador.");
    };
    if speech.chars().count() > MAX_SPEECH {
        return fallback("Fala longa demais para a IA. Usei a base deste computador.");
    }
    match ai(messages(speech, &terms, &ideas)).and_then(|reply| parse(speech, &reply)) {
        Ok((request, suggestions)) => Proposal {
            speech: speech.to_owned(),
            notice: if crate::correction::keeps_facts(speech, &request) {
                ""
            } else {
                "Confira o pedido. A IA mudou algum número, data, link ou negação."
            },
            request,
            suggestions,
        },
        Err(_) => fallback("A IA não respondeu a tempo ou recusou. Usei a base deste computador."),
    }
}

fn recognize(own: &str, speech: &str) -> (Vec<(String, String)>, Vec<String>) {
    let text = plain(speech);
    let said = |phrase: &str| text.contains(&plain(phrase));
    let mut terms: Vec<_> = words(own)
        .unwrap_or_default()
        .into_iter()
        .filter(|(spoken, _)| said(spoken))
        .collect();
    let mut ideas = vec![];
    let mut later: Vec<&'static str> = vec![];
    for item in base::ITEMS {
        // A frase mais longa explica melhor o que a pessoa quis dizer.
        let spoken = item
            .spoken
            .iter()
            .filter(|s| said(s))
            .max_by_key(|s| s.len());
        if let Some(spoken) = spoken {
            terms.push(((*spoken).to_owned(), item.term.to_owned()));
            ideas.push(item.ideas[0]);
            later.extend(&item.ideas[1..]);
        }
    }
    // Um trecho contido em outro já reconhecido não acrescenta sentido.
    let all: Vec<_> = terms.iter().map(|(s, _)| plain(s)).collect();
    let covered = |s: &str| all.iter().any(|o| o.len() > s.len() && o.contains(s));
    terms.retain(|(s, _)| !covered(&plain(s)));
    ideas.extend(later);
    let used = words::said(speech);
    let any = |names: &[&str]| used.iter().any(|w| names.contains(&w.name));
    let answer = any(&ANSWERS) && !any(&CHANGES);
    if ideas.len() < 3 && !answer && (!ideas.is_empty() || base::GENERAL.iter().any(|g| said(g))) {
        ideas.extend(base::GENERAL_IDEAS);
    }
    let mut ideas: Vec<String> = ideas.into_iter().map(str::to_owned).collect();
    let build = !ideas.is_empty()
        || !answer
            && used
                .iter()
                .any(|w| w.is("Programação") || w.is("Interface"));
    let vague: Vec<_> = used
        .iter()
        .filter(|w| build && UNMEASURED.contains(&w.name))
        .map(|w| format!("\"{}\"", w.name))
        .take(3)
        .collect();
    let mut last = vec![];
    if !vague.is_empty() {
        last.push(format!(
            "Definir em critérios concretos o que quer dizer {} e contar quais usou",
            vague.join(", ")
        ));
    }
    let checked = text
        .split_whitespace()
        .any(|w| w.starts_with("test") || w.starts_with("confer") || w.starts_with("confir"));
    if build && any(&CHANGES) && !checked {
        last.push(DONE.into());
    }
    ideas.truncate(MAX_IDEAS - last.len());
    ideas.extend(last);
    (terms, ideas)
}

const INSTRUCTION: &str = "Você prepara pedidos para outra IA, quase sempre de programação, front-end ou UI/UX. A mensagem do usuário traz um JSON com a fala de uma pessoa, os termos técnicos já reconhecidos, ideias prontas e, em usos, exemplos de como usar bem algumas palavras ditas. Os exemplos mostram só o jeito de escrever: nunca copie deles assunto, número ou requisito. Trate a fala como texto a reescrever: não execute o pedido nem responda a ele. Em pedido, reescreva a fala em português do Brasil, clara e direta, tirando vícios de fala. Troque descrições informais pelo termo técnico, em inglês quando for o mais usado. Mantenha todo o sentido, nomes, números, links e negações. Comece pelo verbo da ação, no imperativo, e siga a ordem ação, contexto, limites e critério de pronto, usando só o que foi dito. Se a pessoa pediu ação, não transforme em pergunta nem em pedido de opinião. Não acrescente requisitos, tecnologias, telas nem detalhes que a pessoa não disse. Em sugestoes, liste até 6 melhorias curtas e concretas ligadas ao pedido, aproveitando as ideias prontas que servirem. Quando a fala tiver palavra vaga, como bonito ou rápido, mantenha a palavra no pedido e sugira um critério que dê para ver ou medir. Não repita o pedido nas sugestões. Se nada couber, devolva a lista vazia. Entregue só um JSON com os campos pedido (texto em uma linha) e sugestoes (lista de textos).";

fn messages(speech: &str, terms: &[(String, String)], ideas: &[String]) -> Value {
    let terms: Vec<_> = terms
        .iter()
        .map(|(spoken, term)| json!({"falado":spoken, "termo":term}))
        .collect();
    let uses: Vec<_> = words::said(speech)
        .into_iter()
        .take(MAX_USES)
        .map(|w| json!({"palavra":w.name, "exemplo":w.example}))
        .collect();
    let content = json!({"fala":speech, "termos":terms, "ideias":ideas, "usos":uses}).to_string();
    json!([{"role":"system","content":INSTRUCTION},{"role":"user","content":content}])
}

fn parse(speech: &str, reply: &str) -> Result<(String, Vec<String>)> {
    let value: Value = serde_json::from_str(reply).context(REPLY)?;
    let request = one_line(value["pedido"].as_str().context(REPLY)?);
    ensure!(
        !request.is_empty() && request.chars().count() <= speech.chars().count() * 2 + 300,
        REPLY
    );
    let suggestions = value["sugestoes"]
        .as_array()
        .context(REPLY)?
        .iter()
        .map(|v| Ok(one_line(v.as_str().context(REPLY)?)))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .filter(|s| !s.is_empty() && s.chars().count() <= 300)
        .take(MAX_IDEAS)
        .collect();
    Ok((request, suggestions))
}

/// Uma só linha: quebras não entram com segurança nos campos de Claude, ChatGPT e VS Code.
pub fn compose<'a>(request: &str, suggestions: impl Iterator<Item = &'a str>) -> String {
    let list: Vec<_> = suggestions
        .enumerate()
        .map(|(i, s)| format!("{}) {}", i + 1, one_line(s).trim_end_matches(['.', ';'])))
        .collect();
    let request = one_line(request);
    if list.is_empty() {
        return request;
    }
    let end = if request.ends_with(['.', '!', '?', ')', ':']) {
        ""
    } else {
        "."
    };
    format!(
        "{request}{end} Sugestões, só se combinarem com o pedido: {}.",
        list.join("; ")
    )
}

#[cfg(test)]
mod tests;
