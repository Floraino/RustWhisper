use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::thread;
use std::time::Duration;

const KEY: &str = "artificial-api-key_123";
const ANSWER: &str = r#"{"resposta":"Azul.","usadas":[1]}"#;

fn messages() -> Value {
    json!([
        {"role":"system", "content":"Responda em JSON."},
        {"role":"user", "content":r#"{"pergunta":"Qual a cor?","fontes":[{"numero":1,"titulo":"Flor","data":"03/02/2026 12:15","trecho":"Tulipa azul."}]}"#}
    ])
}

#[test]
fn pins_chat_endpoints_and_preview_models() {
    for (provider, url, id) in [
        (
            Provider::Groq,
            "https://api.groq.com/openai/v1/chat/completions",
            "openai/gpt-oss-120b",
        ),
        (
            Provider::OpenAI,
            "https://api.openai.com/v1/chat/completions",
            "gpt-5.4-mini",
        ),
        (
            Provider::OpenRouter,
            "https://openrouter.ai/api/v1/chat/completions",
            "openai/gpt-5.4-mini",
        ),
    ] {
        assert_eq!(endpoint(provider), url);
        assert_eq!(model(provider), id);
    }
}

fn reply() -> Value {
    json!({"choices":[{"finish_reason":"stop", "message":{"role":"assistant", "content":ANSWER}}]})
}

#[test]
fn inconsistent_token_totals_keep_the_entire_reservation() -> Result<()> {
    budget::set_limit(100)?;
    for usage in [
        json!({"prompt_tokens":50,"completion_tokens":10,"total_tokens":59}),
        json!({"prompt_tokens":50,"completion_tokens":10,"total_tokens":"60"}),
        json!({"prompt_tokens":50,"completion_tokens":10,"total_tokens":null}),
        json!({"prompt_tokens":u64::MAX,"completion_tokens":1,"total_tokens":0}),
    ] {
        let (hold, _) = budget::reserve(
            budget::rates(Provider::Groq, false),
            false,
            500,
            100,
            || Ok(()),
        )?;
        let before = budget::summary()?;
        let mut body = reply();
        body["usage"] = usage;
        let response = ureq::http::Response::new(ureq::Body::builder().data(body.to_string()));
        assert_eq!(
            parse(Ok(response), KEY, &AtomicBool::new(false), hold)?,
            ANSWER
        );
        assert_eq!(budget::summary()?, before);
    }
    Ok(())
}

#[test]
fn a_matching_or_omitted_token_total_settles_the_charge() -> Result<()> {
    budget::set_limit(100)?;
    for usage in [
        json!({"prompt_tokens":50,"completion_tokens":10,"total_tokens":60}),
        json!({"prompt_tokens":50,"completion_tokens":10}),
    ] {
        let (hold, _) = budget::reserve(
            budget::rates(Provider::Groq, false),
            false,
            500,
            100,
            || Ok(()),
        )?;
        let mut body = reply();
        body["usage"] = usage;
        let response = ureq::http::Response::new(ureq::Body::builder().data(body.to_string()));
        assert_eq!(
            parse(Ok(response), KEY, &AtomicBool::new(false), hold)?,
            ANSWER
        );
    }
    assert_eq!(budget::summary()?.reserved_nano, 0);
    assert_eq!(budget::summary()?.spent_nano, 47_200);
    Ok(())
}

fn send(
    request: ureq::RequestBuilder<ureq::typestate::WithBody>,
    provider: Provider,
    messages: Value,
    key: &str,
    cancelled: &AtomicBool,
) -> Result<String> {
    budget::set_limit(100)?;
    post(
        request,
        provider,
        false,
        false,
        &messages,
        || Ok(Zeroizing::new(key.to_owned())),
        cancelled,
        Instant::now() + Duration::from_secs(3),
    )?
    .context(UNAVAILABLE)
}

fn exchange(
    provider: Provider,
    status: u16,
    reply: &str,
    cancel_after_send: bool,
) -> Result<String> {
    let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let addr = server.local_addr()?;
    server.set_nonblocking(true)?;
    let timeout = Duration::from_secs(3);
    let request = agent()
        .post(format!("http://{addr}/chat/completions"))
        .config()
        .https_only(false)
        .timeout_global(Some(timeout))
        .build();
    let cancelled = AtomicBool::new(false);
    thread::scope(|scope| {
        let client = scope.spawn(|| send(request, provider, messages(), KEY, &cancelled));
        let stream = loop {
            match server.accept() {
                Ok((stream, _)) => break stream,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(!client.is_finished(), "O cliente não se conectou.");
                    thread::sleep(Duration::from_millis(2));
                }
                Err(error) => return Err(error.into()),
            }
        };
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(timeout))?;
        let mut stream = BufReader::new(stream);
        let mut headers = String::new();
        while !headers.ends_with("\r\n\r\n") {
            assert!(stream.read_line(&mut headers)? > 0);
        }
        assert!(headers.starts_with("POST /chat/completions HTTP/1.1"));
        let field = |name: &str| {
            headers
                .lines()
                .filter_map(|line| line.split_once(": "))
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .unwrap()
                .1
        };
        assert_eq!(field("authorization"), format!("Bearer {KEY}"));
        assert_eq!(field("content-type"), "application/json");
        let mut bytes = vec![0; field("content-length").parse()?];
        stream.read_exact(&mut bytes)?;
        let mut expected = json!({
            "messages": messages(), "model": model(provider), "stream": false,
            "response_format": {"type": "json_object"}, "max_completion_tokens": 2048
        });
        match provider {
            Provider::Groq => {
                expected["reasoning_effort"] = json!("low");
                expected["include_reasoning"] = json!(false);
            }
            Provider::OpenAI => expected["store"] = json!(false),
            Provider::OpenRouter => {
                expected["provider"] = json!({
                    "only":["openai"], "allow_fallbacks":false, "require_parameters":true, "data_collection":"deny",
                    "max_price":{"prompt":0.75,"completion":4.50,"request":0}
                })
            }
        }
        assert_eq!(serde_json::from_slice::<Value>(&bytes)?, expected);
        if cancel_after_send {
            cancelled.store(true, Ordering::Relaxed);
        }
        write!(
            stream.get_mut(),
            "HTTP/1.1 {status} Reply\r\nContent-Length: {}\r\nLocation: http://{addr}/other\r\nConnection: close\r\n\r\n{reply}",
            reply.len()
        )?;
        drop(stream);
        let result = client.join().unwrap();
        assert_eq!(
            server.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        result
    })
}

#[test]
fn one_bounded_json_request_per_provider_returns_only_message_content() -> Result<()> {
    for provider in [Provider::Groq, Provider::OpenAI, Provider::OpenRouter] {
        assert_eq!(
            exchange(provider, 200, &reply().to_string(), false)?,
            ANSWER
        );
    }
    Ok(())
}

#[test]
fn refuses_invalid_truncated_sensitive_or_action_responses() {
    let reject = |body: &str| {
        let err = exchange(Provider::OpenAI, 200, body, false).unwrap_err();
        assert_eq!(format!("{err:?}"), "Resposta inválida do serviço de chat.");
    };
    reject("Dados fictícios");
    reject("{}");
    reject(&format!("{}{}", reply(), " ".repeat(64 * 1024)));
    for (path, value) in [
        ("/error", json!({"message":KEY})),
        ("/choices/0/finish_reason", json!("length")),
        ("/choices/0/message/role", json!("user")),
        ("/choices/0/message/refusal", json!("Dados fictícios")),
        ("/choices/0/message/tool_calls", json!([{}])),
        ("/choices/0/message/function_call", json!({})),
        ("/choices/0/message/content", json!(1)),
        ("/choices/0/message/content", json!("  ")),
        ("/choices/0/message/content", json!("a\0b")),
        ("/choices/0/message/content", json!(KEY)),
        (
            "/choices/0/message/content",
            json!(r#"{"resposta":"\u0061rtificial-api-key_123","usadas":[1]}"#),
        ),
        ("/choices/1", json!({})),
    ] {
        let mut body = reply();
        let (prefix, field) = path.rsplit_once('/').unwrap();
        let parent = body.pointer_mut(prefix).unwrap();
        if let Some(items) = parent.as_array_mut() {
            items.push(value);
        } else {
            parent[field] = value;
        }
        reject(&body.to_string());
    }
}

#[test]
fn rejects_unexpected_or_oversized_messages_without_opening_a_connection() -> Result<()> {
    let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    server.set_nonblocking(true)?;
    let valid = messages();
    for invalid in [
        json!(null),
        json!([valid[0], valid[1], {"role":"user","content":"extra"}]),
        json!([valid[0], {"role":"assistant","content":"x"}]),
        json!([valid[0], {"role":"user","content":"x","audio":"som"}]),
        json!([valid[0], {"role":"user","content":[{}]}]),
        json!([valid[0], {"role":"user","content":" "}]),
        json!([{"role":"system","content":"Sem formato"}, valid[1]]),
        json!([valid[0], {"role":"user","content":"á".repeat(32768)}]),
    ] {
        let request = agent()
            .post(format!("http://{}/chat", server.local_addr()?))
            .config()
            .https_only(false)
            .timeout_global(Some(Duration::from_millis(100)))
            .build();
        let error = send(
            request,
            Provider::Groq,
            invalid,
            KEY,
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert_eq!(
            format!("{error:?}"),
            "Pergunta fora do formato ou do limite do chat."
        );
    }
    assert_eq!(
        server.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    Ok(())
}

#[test]
fn cancellation_prevents_sending_and_discards_late_replies() {
    let after = exchange(Provider::OpenRouter, 200, &reply().to_string(), true).unwrap_err();
    assert_eq!(after.to_string(), "Pergunta cancelada.");
    let before = complete(Route::RouterFree, messages(), &AtomicBool::new(true)).unwrap_err();
    assert_eq!(before.to_string(), "Pergunta cancelada.");
}

#[test]
fn errors_and_redirects_do_not_resend_or_reveal_response_details() {
    for status in [307, 401, 429, 500] {
        let error = exchange(
            Provider::Groq,
            status,
            &format!("dados fictícios {KEY}"),
            false,
        )
        .unwrap_err();
        assert_eq!(format!("{error:?}"), "Chat externo indisponível.");
    }
}

#[test]
fn only_an_authorized_free_quota_failure_can_change_destinations() {
    let cancelled = AtomicBool::new(false);
    for (route, attempts) in [
        (Route::RouterFree, 1),
        (Route::BothFree, 2),
        (Route::Paid(Provider::Groq), 1),
    ] {
        let mut visited = vec![];
        let result = dispatch(route, &cancelled, |p| {
            visited.push(p);
            Ok(None)
        });
        assert!(result.is_err());
        assert_eq!(visited.len(), attempts);
        assert_eq!(&visited, route.destinations());
    }
    let mut sent = vec![];
    assert!(
        dispatch(Route::BothFree, &cancelled, |p| {
            sent.push(p);
            cancelled.store(true, Ordering::Relaxed);
            Ok(None)
        })
        .is_err()
    );
    assert_eq!(sent, [Provider::OpenRouter]);
}

#[test]
fn router_free_request_rejects_paid_destinations_and_data_collection() -> Result<()> {
    let bytes = payload(Provider::OpenRouter, true, false, &messages())?;
    let data: Value = serde_json::from_str(&bytes)?;
    assert_eq!(data["model"], "openrouter/free");
    assert_eq!(
        data["provider"]["max_price"],
        json!({"prompt":0,"completion":0,"request":0})
    );
    assert_eq!(data["provider"]["data_collection"], "deny");
    assert_eq!(data["provider"]["zdr"], true);
    assert!(data.get("models").is_none());
    assert!(payload(Provider::OpenAI, true, false, &messages()).is_err());
    Ok(())
}

#[test]
fn accepts_notes_and_blocks_escaped_credentials_in_any_field() -> Result<()> {
    let mut body = reply();
    body["choices"][0]["message"]["content"] = json!(r#"{"texto":"Nota revisada."}"#);
    assert!(exchange(Provider::Groq, 200, &body.to_string(), false).is_ok());
    body["choices"][0]["message"]["content"] =
        json!(r#"{"resposta":"ok","outra":["\u0061rtificial-api-key_123"]}"#);
    assert!(exchange(Provider::Groq, 200, &body.to_string(), false).is_err());
    Ok(())
}

#[test]
fn paid_transmission_is_blocked_before_the_network_when_the_limit_is_zero() -> Result<()> {
    let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    server.set_nonblocking(true)?;
    let request = agent()
        .post(format!("http://{}/chat", server.local_addr()?))
        .config()
        .https_only(false)
        .timeout_global(Some(Duration::from_millis(100)))
        .build();
    let result = post(
        request,
        Provider::Groq,
        false,
        false,
        &messages(),
        || Ok(Zeroizing::new(KEY.to_owned())),
        &AtomicBool::new(false),
        Instant::now() + Duration::from_secs(1),
    );
    assert!(result.unwrap_err().to_string().contains("limite mensal"));
    assert_eq!(
        server.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    Ok(())
}

#[test]
fn waiting_for_the_budget_cannot_bypass_revocation_cancellation_or_expiry() -> Result<()> {
    #[derive(Clone, Copy)]
    enum Stop {
        Cancel,
        Revoke,
        Expire,
    }
    let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    server.set_nonblocking(true)?;
    budget::set_limit(100)?;
    let before = budget::summary()?;
    for stop in [Stop::Cancel, Stop::Revoke, Stop::Expire] {
        let timeout = match stop {
            Stop::Expire => Duration::from_millis(20),
            _ => Duration::from_secs(1),
        };
        let req = agent()
            .post(format!("http://{}/chat", server.local_addr()?))
            .config()
            .https_only(false)
            .timeout_global(Some(timeout))
            .build();
        let cancelled = AtomicBool::new(false);
        let revoked = AtomicBool::new(false);
        let lock = budget::tests::block_writes()?;
        let deadline = Instant::now() + timeout;
        let result = thread::scope(|scope| {
            let changed = if matches!(stop, Stop::Cancel) {
                &cancelled
            } else {
                &revoked
            };
            scope.spawn(move || {
                thread::sleep(Duration::from_millis(60));
                if !matches!(stop, Stop::Expire) {
                    changed.store(true, Ordering::Relaxed);
                }
                drop(lock);
            });
            post(
                req,
                Provider::Groq,
                false,
                false,
                &messages(),
                || {
                    ensure!(!revoked.load(Ordering::Relaxed), "Revogado");
                    Ok(Zeroizing::new(KEY.to_owned()))
                },
                &cancelled,
                deadline,
            )
        });
        let error = if matches!(stop, Stop::Revoke) {
            "Revogado"
        } else {
            CANCELLED
        };
        assert_eq!(result.unwrap_err().to_string(), error);
        assert_eq!(budget::summary()?, before);
        assert_eq!(
            server.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    Ok(())
}

#[test]
fn dev_mode_uses_the_cheap_model_and_charges_its_price() -> Result<()> {
    let read = |dev| -> Result<Value> {
        Ok(serde_json::from_str(&payload(
            Provider::OpenAI,
            false,
            dev,
            &messages(),
        )?)?)
    };
    assert_eq!(read(true)?["model"], "gpt-6-luna");
    assert_eq!(read(true)?["reasoning_effort"], "low");
    assert_eq!(read(true)?["store"], false);
    assert_eq!(read(false)?["model"], "gpt-5.4-mini");
    assert!(read(false)?.get("reasoning_effort").is_none());
    budget::set_limit(100)?;
    let rates = budget::rates(Provider::OpenAI, true);
    let (hold, _) = budget::reserve(rates, false, 500, 100, || Ok(()))?;
    hold.settle(50, 10)?;
    assert_eq!(budget::summary()?.spent_nano, 10_000);
    Ok(())
}
