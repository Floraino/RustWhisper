pub mod chat;
use anyhow::{Context, Result, anyhow, bail, ensure};
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use ureq::http::HeaderValue;
use zeroize::Zeroizing;

#[cfg(windows)]
mod vault;

#[cfg(not(windows))]
mod vault {
    use super::*;
    const UNSUPPORTED: &str = "O cofre de chaves requer Windows.";
    pub(super) fn read(_: Provider) -> Result<Option<Zeroizing<String>>> {
        bail!(UNSUPPORTED)
    }
    pub(super) fn write(_: Provider, _: &str) -> Result<()> {
        bail!(UNSUPPORTED)
    }
    pub(super) fn clear(_: Provider) -> Result<()> {
        bail!(UNSUPPORTED)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Groq,
    OpenAI,
    OpenRouter,
}

impl Provider {
    pub fn name(self) -> &'static str {
        match self {
            Self::Groq => "Groq",
            Self::OpenAI => "OpenAI",
            Self::OpenRouter => "OpenRouter",
        }
    }

    pub fn has_key(self) -> Result<bool> {
        Ok(vault::read(self)?.is_some())
    }

    pub fn set_key(self, key: &str) -> Result<()> {
        vault::write(self, key)
    }

    pub fn clear_key(self) -> Result<()> {
        vault::clear(self)
    }

    fn endpoint(self) -> Result<(&'static str, &'static str, &'static str)> {
        match self {
            Self::Groq => Ok((
                "https://api.groq.com/openai/v1/audio/transcriptions",
                "whisper-large-v3-turbo",
                "language",
            )),
            Self::OpenAI => Ok((
                "https://api.openai.com/v1/audio/transcriptions",
                "gpt-transcribe",
                "languages[]",
            )),
            Self::OpenRouter => bail!("O OpenRouter não recebe áudio."),
        }
    }

    pub fn transcribe(self, wav: &[u8], cancelled: &AtomicBool) -> Result<String> {
        let (url, model, language) = self.endpoint()?;
        crate::recordings::validate(wav)?;
        let key = vault::read(self)?.context("Salve a chave do serviço escolhido.")?;
        upload(agent().post(url), model, language, &key, wav, cancelled)
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(45)))
        .build()
        .into()
}

const UNAVAILABLE: &str = "Transcrição externa indisponível.";
const INVALID: &str = "Resposta inválida do serviço de transcrição.";

struct Upload<'a, R> {
    inner: R,
    cancelled: &'a AtomicBool,
}

impl<R: Read> Read for Upload<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(std::io::Error::other("Envio cancelado."));
        }
        self.inner.read(out)
    }
}

fn upload(
    request: ureq::RequestBuilder<ureq::typestate::WithBody>,
    model: &str,
    language: &str,
    key: &str,
    wav: &[u8],
    cancelled: &AtomicBool,
) -> Result<String> {
    const BOUNDARY: &str = "RustWhisper-57c343d0266144868b833a30";
    ensure!(
        !wav.windows(BOUNDARY.len())
            .any(|part| part == BOUNDARY.as_bytes()),
        "Não foi possível preparar o áudio."
    );
    let start = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\n{model}\r\n\
        --{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{language}\"\r\n\r\npt\r\n\
        --{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"ditado.wav\"\r\n\
        Content-Type: audio/wav\r\n\r\n"
    );
    let end = format!("\r\n--{BOUNDARY}--\r\n");
    // Envia o WAV em memória sem outra cópia nem arquivo temporário.
    let mut body = Upload {
        inner: start.as_bytes().chain(wav).chain(end.as_bytes()),
        cancelled,
    };
    let mut auth = HeaderValue::from_str(&Zeroizing::new(format!("Bearer {key}")))
        .map_err(|_| anyhow!("Chave inválida."))?;
    auth.set_sensitive(true);
    ensure!(!cancelled.load(Ordering::Relaxed), "Envio cancelado.");
    let mut response = request
        .header("Authorization", auth)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .header("Content-Length", start.len() + wav.len() + end.len())
        .send(ureq::SendBody::from_reader(&mut body))
        .map_err(|_| anyhow!(UNAVAILABLE))?;
    ensure!(response.status().as_u16() == 200, UNAVAILABLE);
    let bytes = response
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_to_vec()
        .map_err(|_| anyhow!(INVALID))?;
    let reply: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| anyhow!(INVALID))?;
    let text = reply["text"].as_str().context(INVALID)?;
    ensure!(
        reply.get("error").is_none()
            && !text.trim().is_empty()
            && !text.contains(key)
            && !text.contains(|c: char| c.is_control() && !matches!(c, '\r' | '\n' | '\t')),
        INVALID
    );
    Ok(text.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[cfg(test)]
mod tests;
