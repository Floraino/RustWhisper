use super::{Provider, Route, Upload, agent, budget};
use anyhow::{Context, Result, anyhow, ensure};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use ureq::http::HeaderValue;
use zeroize::Zeroizing;

const UNAVAILABLE: &str = "Chat externo indisponível.";
const INVALID: &str = "Resposta inválida do serviço de chat.";
const INVALID_INPUT: &str = "Pergunta fora do formato ou do limite do chat.";
const CANCELLED: &str = "Pergunta cancelada.";
const LIMIT: usize = 64 * 1024;

// Só o HTTP 429 representa cota indisponível. Um erro de rede pode ocultar um envio já realizado.
fn dispatch(
    route: Route,
    cancelled: &AtomicBool,
    mut attempt: impl FnMut(Provider) -> Result<Option<String>>,
) -> Result<String> {
    for &provider in route.destinations() {
        ensure!(!cancelled.load(Ordering::Relaxed), CANCELLED);
        if let Some(answer) = attempt(provider)? {
            return Ok(answer);
        }
    }
    anyhow::bail!("Cota de IA indisponível. Tente mais tarde.")
}

fn endpoint(provider: Provider) -> &'static str {
    match provider {
        Provider::Groq => "https://api.groq.com/openai/v1/chat/completions",
        Provider::OpenAI => "https://api.openai.com/v1/chat/completions",
        Provider::OpenRouter => "https://openrouter.ai/api/v1/chat/completions",
    }
}

/// Modelo da OpenAI no Modo Dev, sete vezes mais barato que o das outras funções.
pub const DEV_MODEL: &str = "gpt-6-luna";

pub fn model(provider: Provider) -> &'static str {
    match provider {
        Provider::Groq => "openai/gpt-oss-120b",
        Provider::OpenAI => "gpt-5.4-mini",
        Provider::OpenRouter => "openai/gpt-5.4-mini",
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Purpose {
    /// Texto que o usuário acabou de conferir e confirmar.
    Confirmed,
    /// Revisão com tom, que tem autorização própria.
    Automatic,
    /// Ligar o Modo Dev autoriza os ditados dos programas escolhidos.
    Dev,
}

/// Aplicar somente à prévia de texto que o usuário acabou de confirmar.
pub fn complete(route: Route, messages: Value, cancelled: &AtomicBool) -> Result<String> {
    request(route, messages, cancelled, Purpose::Confirmed)
}

/// Pedido do Modo Dev, num modelo barato.
pub fn improve(route: Route, messages: Value, cancelled: &AtomicBool) -> Result<String> {
    request(route, messages, cancelled, Purpose::Dev)
}

pub(crate) fn request(
    route: Route,
    messages: Value,
    cancelled: &AtomicBool,
    purpose: Purpose,
) -> Result<String> {
    let deadline = Instant::now()
        + match purpose {
            Purpose::Automatic => Duration::from_millis(2600),
            Purpose::Dev => Duration::from_secs(20),
            Purpose::Confirmed => Duration::from_secs(45),
        };
    dispatch(route, cancelled, |provider| {
        post(
            agent().post(endpoint(provider)),
            provider,
            route.free(),
            purpose == Purpose::Dev,
            &messages,
            || route.key(provider, purpose == Purpose::Automatic),
            cancelled,
            deadline,
        )
    })
}

const OUTPUT: u64 = 2048;

#[allow(clippy::too_many_arguments)]
fn post(
    request: ureq::RequestBuilder<ureq::typestate::WithBody>,
    provider: Provider,
    free: bool,
    dev: bool,
    messages: &Value,
    authorize: impl FnOnce() -> Result<Zeroizing<String>>,
    cancelled: &AtomicBool,
    deadline: Instant,
) -> Result<Option<String>> {
    let bytes = payload(provider, free, dev, messages)?;
    let mut body = Upload {
        inner: bytes.as_bytes(),
        cancelled,
    };
    let active = || !cancelled.load(Ordering::Relaxed) && Instant::now() < deadline;
    ensure!(active(), CANCELLED);
    let (hold, (key, auth)) = budget::reserve(
        budget::rates(provider, dev),
        free,
        bytes.len(),
        OUTPUT,
        || {
            ensure!(active(), CANCELLED);
            let key = authorize()?;
            let mut auth =
                HeaderValue::from_str(&Zeroizing::new(format!("Bearer {}", key.as_str())))
                    .map_err(|_| anyhow!("Chave inválida."))?;
            auth.set_sensitive(true);
            ensure!(active(), CANCELLED);
            Ok((key, auth))
        },
    )?;
    let request = request
        .header("Authorization", auth)
        .header("Content-Type", "application/json")
        .header("Content-Length", bytes.len())
        .config()
        .timeout_global(Some(deadline.saturating_duration_since(Instant::now())))
        .build();
    if !active() {
        hold.abort_unsent()?;
        anyhow::bail!(CANCELLED);
    }
    let response = request.send(ureq::SendBody::from_reader(&mut body));
    ensure!(!cancelled.load(Ordering::Relaxed), CANCELLED);
    // Sem endereço não houve conexão, então nada foi enviado nem cobrado.
    if matches!(response, Err(ureq::Error::HostNotFound)) {
        hold.abort_unsent()?;
        anyhow::bail!(UNAVAILABLE);
    }
    if matches!(response, Err(ureq::Error::StatusCode(429))) {
        return Ok(None);
    }
    parse(response, &key, cancelled, hold).map(Some)
}

fn payload(provider: Provider, free: bool, dev: bool, messages: &Value) -> Result<String> {
    let pair = messages.as_array().context(INVALID_INPUT)?;
    ensure!(pair.len() == 2, INVALID_INPUT);
    for (message, role) in pair.iter().zip(["system", "user"]) {
        let text = message["content"].as_str().context(INVALID_INPUT)?;
        ensure!(
            message.as_object().is_some_and(|m| m.len() == 2)
                && message["role"] == role
                && text.len() <= LIMIT
                && !text.trim().is_empty()
                && (role != "system" || text.contains("JSON")),
            INVALID_INPUT
        );
    }
    let mut payload = json!({
        "model":model(provider), "stream":false, "max_completion_tokens":OUTPUT,
        "response_format":{"type":"json_object"}
    });
    payload["messages"] = messages.clone();
    match provider {
        Provider::Groq => {
            payload["reasoning_effort"] = json!("low");
            payload["include_reasoning"] = json!(false);
        }
        Provider::OpenAI => {
            ensure!(!free, INVALID_INPUT);
            payload["store"] = json!(false);
            if dev {
                payload["model"] = json!(DEV_MODEL);
                payload["reasoning_effort"] = json!("low");
            }
        }
        Provider::OpenRouter if free => {
            payload["model"] = json!("openrouter/free");
            payload["provider"] = json!({
                "data_collection":"deny", "zdr":true, "require_parameters":true,
                "max_price":{"prompt":0,"completion":0,"request":0}
            });
        }
        Provider::OpenRouter => {
            payload["provider"] = json!({
                "only":["openai"], "allow_fallbacks":false, "require_parameters":true, "data_collection":"deny",
                "max_price":{"prompt":0.75,"completion":4.50,"request":0}
            })
        }
    }
    let bytes = payload.to_string();
    ensure!(bytes.len() <= LIMIT, INVALID_INPUT);
    Ok(bytes)
}

fn parse(
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    key: &str,
    cancelled: &AtomicBool,
    hold: budget::Reservation,
) -> Result<String> {
    ensure!(!cancelled.load(Ordering::Relaxed), CANCELLED);
    let mut response = response.map_err(|_| anyhow!(UNAVAILABLE))?;
    ensure!(response.status().as_u16() == 200, UNAVAILABLE);
    let bytes = response
        .body_mut()
        .with_config()
        .limit(LIMIT as u64)
        .read_to_vec()
        .map_err(|_| anyhow!(INVALID))?;
    let reply: Value = serde_json::from_slice(&bytes).map_err(|_| anyhow!(INVALID))?;
    let choice = &reply["choices"][0];
    let message = &choice["message"];
    let text = message["content"].as_str().context(INVALID)?;
    ensure!(
        reply.get("error").is_none()
            && reply["choices"].as_array().is_some_and(|a| a.len() == 1)
            && choice["finish_reason"] == "stop"
            && message["role"] == "assistant"
            && message["refusal"].is_null()
            && message["tool_calls"].is_null()
            && message["function_call"].is_null()
            && !text.trim().is_empty()
            && !text.contains(key)
            && !text.contains(|c: char| c.is_control() && !matches!(c, '\r' | '\n' | '\t')),
        INVALID
    );
    ensure!(!cancelled.load(Ordering::Relaxed), CANCELLED);
    // O conteúdo pode usar escapes JSON para representar caracteres da chave.
    let inner: Value = serde_json::from_str(text).map_err(|_| anyhow!(INVALID))?;
    ensure!(
        inner.is_object() && !inner.to_string().contains(key),
        INVALID
    );
    // Sem contagem confiável, a reserva integral continua no teto mensal.
    let usage = &reply["usage"];
    if let (Some(input), Some(output)) = (
        usage["prompt_tokens"].as_u64(),
        usage["completion_tokens"].as_u64(),
    ) && let Some(sum) = input.checked_add(output)
        && usage
            .get("total_tokens")
            .is_none_or(|v| v.as_u64() == Some(sum))
    {
        hold.settle(input, output)?;
    }
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests;
