use super::{Provider, Upload, agent, vault};
use anyhow::{Context, Result, anyhow, ensure};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use ureq::http::HeaderValue;
use zeroize::Zeroizing;

const UNAVAILABLE: &str = "Chat externo indisponível.";
const INVALID: &str = "Resposta inválida do serviço de chat.";
const INVALID_INPUT: &str = "Pergunta fora do formato ou do limite do chat.";
const CANCELLED: &str = "Pergunta cancelada.";
const LIMIT: usize = 64 * 1024;

fn endpoint(provider: Provider) -> &'static str {
    match provider {
        Provider::Groq => "https://api.groq.com/openai/v1/chat/completions",
        Provider::OpenAI => "https://api.openai.com/v1/chat/completions",
        Provider::OpenRouter => "https://openrouter.ai/api/v1/chat/completions",
    }
}

pub fn model(provider: Provider) -> &'static str {
    match provider {
        Provider::Groq => "openai/gpt-oss-120b",
        Provider::OpenAI => "gpt-5.4-mini",
        Provider::OpenRouter => "openai/gpt-5.4-mini",
    }
}

/// O chamador deve obter a confirmação desta prévia para este provedor a cada pergunta.
pub fn ask_confirmed(
    provider: Provider,
    messages: Value,
    cancelled: &AtomicBool,
) -> Result<String> {
    ensure!(!cancelled.load(Ordering::Relaxed), CANCELLED);
    let key = vault::read(provider)?.context("Salve a chave do serviço escolhido.")?;
    send(
        agent().post(endpoint(provider)),
        provider,
        messages,
        &key,
        cancelled,
    )
}

fn send(
    request: ureq::RequestBuilder<ureq::typestate::WithBody>,
    provider: Provider,
    messages: Value,
    key: &str,
    cancelled: &AtomicBool,
) -> Result<String> {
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
        "model":model(provider), "stream":false, "max_completion_tokens":2048,
        "response_format":{"type":"json_object"}
    });
    payload["messages"] = messages;
    match provider {
        Provider::Groq => {
            payload["reasoning_effort"] = json!("low");
            payload["include_reasoning"] = json!(false);
        }
        Provider::OpenAI => payload["store"] = json!(false),
        Provider::OpenRouter => {
            payload["provider"] = json!({
                "only":["openai"], "allow_fallbacks":false, "require_parameters":true, "data_collection":"deny"
            })
        }
    }
    let bytes = payload.to_string();
    ensure!(bytes.len() <= LIMIT, INVALID_INPUT);
    let mut body = Upload {
        inner: bytes.as_bytes(),
        cancelled,
    };
    let mut auth = HeaderValue::from_str(&Zeroizing::new(format!("Bearer {key}")))
        .map_err(|_| anyhow!("Chave inválida."))?;
    auth.set_sensitive(true);
    ensure!(!cancelled.load(Ordering::Relaxed), CANCELLED);
    let response = request
        .header("Authorization", auth)
        .header("Content-Type", "application/json")
        .header("Content-Length", bytes.len())
        .send(ureq::SendBody::from_reader(&mut body));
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
        !inner["resposta"].as_str().context(INVALID)?.contains(key),
        INVALID
    );
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests;
