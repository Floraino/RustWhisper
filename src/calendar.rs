use anyhow::{Result, anyhow, ensure};
use url::Url;
use zeroize::Zeroizing;

mod ics;
mod recurrence;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod vault;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feed {
    Google,
    Outlook,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub title: String,
    pub start: i64,
    pub end: i64,
}

const INVALID: &str = "Confira o link privado iCalendar (.ics) do provedor escolhido.";

fn valid_part(s: &str) -> bool {
    if s.is_empty() || matches!(s, "." | "..") {
        return false;
    }
    let mut bytes = s.bytes();
    while let Some(c) = bytes.next() {
        if c == b'%' {
            if !matches!(
                (bytes.next(), bytes.next()),
                (Some(b'4'), Some(b'0')) | (Some(b'2'), Some(b'B' | b'b'))
            ) {
                return false;
            }
        } else if !c.is_ascii_alphanumeric() && !b".@+-_~".contains(&c) {
            return false;
        }
    }
    true
}

impl Feed {
    fn validate(self, link: &str) -> Result<()> {
        ensure!(link.len() <= 2048, INVALID);
        let url = Url::parse(link).map_err(|_| anyhow!(INVALID))?;
        ensure!(
            url.as_str() == link
                && url.scheme() == "https"
                && url.port().is_none()
                && url.username().is_empty()
                && url.password().is_none()
                && url.query().is_none()
                && url.fragment().is_none(),
            INVALID
        );
        let path: Vec<_> = url.path().split('/').collect();
        let valid = match (self, url.host_str(), path.as_slice()) {
            (
                Self::Google,
                Some("calendar.google.com"),
                ["", "calendar", "ical", id, secret, "basic.ics"],
            ) => valid_part(id) && secret.strip_prefix("private-").is_some_and(valid_part),
            (
                Self::Outlook,
                Some("outlook.office365.com" | "outlook.live.com" | "outlook.office.com"),
                ["", "owa", "calendar", id, secret, "calendar.ics"],
            ) => valid_part(id) && valid_part(secret),
            _ => false,
        };
        ensure!(valid, INVALID);
        Ok(())
    }

    pub fn connected(self) -> Result<bool> {
        Ok(vault::read(self)?.is_some())
    }

    pub fn disconnect(self) -> Result<()> {
        vault::clear(self)
    }

    pub fn connect(self, url: &str) -> Result<Vec<Event>> {
        self.connect_with(url, download)
    }

    fn connect_with(
        self,
        url: &str,
        fetch: impl FnOnce(&str) -> Result<Zeroizing<Vec<u8>>>,
    ) -> Result<Vec<Event>> {
        self.validate(url)?;
        let events = decode(&fetch(url)?)?;
        vault::write(self, url)?;
        Ok(events)
    }

    pub fn refresh(self) -> Result<Vec<Event>> {
        let link = vault::read(self)?.ok_or_else(|| anyhow!("Agenda desconectada."))?;
        decode(&download(&link)?)
    }
}

fn decode(data: &[u8]) -> Result<Vec<Event>> {
    let text = std::str::from_utf8(data).map_err(|_| anyhow!("Formato de agenda inválido."))?;
    ics::parse(text, jiff::Timestamp::now().as_second())
}

fn download(link: &str) -> Result<Zeroizing<Vec<u8>>> {
    const FAILURE: &str = "Não foi possível ler a agenda. Confira a conexão e o link privado.";
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .build()
        .into();
    // Erros HTTP podem conter o endereço privado.
    let mut response = agent.get(link).call().map_err(|_| anyhow!(FAILURE))?;
    ensure!(response.status() == 200, FAILURE);
    let data = response
        .body_mut()
        .with_config()
        .limit(8 * 1024 * 1024)
        .read_to_vec()
        .map_err(|_| anyhow!("Falha ao ler a agenda. O limite é de 8 MB."))?;
    Ok(Zeroizing::new(data))
}

#[cfg(not(windows))]
mod vault {
    use super::*;
    const MESSAGE: &str = "O cofre de agendas requer Windows.";
    pub(super) fn read(_: Feed) -> Result<Option<Zeroizing<String>>> {
        anyhow::bail!(MESSAGE)
    }
    pub(super) fn write(_: Feed, _: &str) -> Result<()> {
        anyhow::bail!(MESSAGE)
    }
    pub(super) fn clear(_: Feed) -> Result<()> {
        anyhow::bail!(MESSAGE)
    }
}
