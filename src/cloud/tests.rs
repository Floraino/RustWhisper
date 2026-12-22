use super::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::thread;

const KEY: &str = "artificial-api-key_123";

#[test]
fn cancelling_blocks_further_upload_reads() {
    let cancelled = AtomicBool::new(false);
    let mut reader = Upload {
        inner: &b"artificial"[..],
        cancelled: &cancelled,
    };
    let mut part = [0; 2];
    assert_eq!(reader.read(&mut part).unwrap(), 2);
    cancelled.store(true, Ordering::Relaxed);
    assert!(reader.read(&mut part).is_err());
}

#[test]
fn provider_pins_endpoint_model_and_portuguese_hint() {
    assert_eq!(
        Provider::Groq.endpoint().unwrap(),
        (
            "https://api.groq.com/openai/v1/audio/transcriptions",
            "whisper-large-v3-turbo",
            "language"
        )
    );
    assert_eq!(
        Provider::OpenAI.endpoint().unwrap(),
        (
            "https://api.openai.com/v1/audio/transcriptions",
            "gpt-transcribe",
            "languages[]"
        )
    );
    assert!(Provider::OpenRouter.endpoint().is_err());
    assert!(
        Provider::OpenRouter
            .transcribe(&wav(), Language::default(), &AtomicBool::new(false))
            .is_err()
    );
}

#[test]
fn independent_accounts_have_distinct_names() {
    assert_ne!(
        vault::target(Provider::OpenAI),
        vault::target(Provider::OpenRouter)
    );
    assert!(vault::target(Provider::Groq).ends_with("/Groq"));
    assert!(vault::target(Provider::Groq).starts_with("RustWhisperTest/"));
}

#[test]
fn vault_round_trip_is_isolated_per_provider() -> Result<()> {
    let provider = Provider::Groq;
    assert!(vault::target(provider).starts_with("RustWhisperTest/"));
    assert!(!provider.has_key()?);
    struct Cleanup(Provider);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = self.0.clear_key();
        }
    }
    let _cleanup = Cleanup(provider);
    provider.set_key(KEY)?;
    assert!(provider.has_key()?);
    assert!(!Provider::OpenAI.has_key()?);
    assert!(!Provider::OpenRouter.has_key()?);
    for invalid in ["", " ", "tem espaço", "x\r\nfoo", "a\0b", &"x".repeat(2561)] {
        assert!(provider.set_key(invalid).is_err());
    }
    assert_eq!(vault::read(provider)?.unwrap().as_str(), KEY);
    provider.set_key("replacement-artificial")?;
    assert_eq!(
        vault::read(provider)?.unwrap().as_str(),
        "replacement-artificial"
    );
    provider.clear_key()?;
    provider.clear_key()?;
    assert!(!provider.has_key()?);
    Ok(())
}

#[test]
fn production_requires_authenticated_https_without_proxy_or_redirect() {
    let client = agent();
    let config = client.config();
    assert!(config.https_only());
    assert_eq!(
        config.tls_config().provider(),
        ureq::tls::TlsProvider::Rustls
    );
    assert!(!config.tls_config().disable_verification());
    assert!(config.proxy().is_none());
    assert_eq!(config.max_redirects(), 0);
    assert!(config.timeouts().global.is_some());
}

fn wav() -> Vec<u8> {
    crate::recordings::encode(&[0.25; 3200]).unwrap()
}

fn exchange(provider: Provider, status: u16, reply: &str) -> Result<String> {
    exchange_in(Language::default(), provider, status, reply)
}

fn exchange_in(spoken: Language, provider: Provider, status: u16, reply: &str) -> Result<String> {
    let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let addr = server.local_addr()?;
    let (_, model, language) = provider.endpoint()?;
    let request = agent()
        .post(format!("http://{addr}/transcribe"))
        .config()
        .https_only(false)
        .timeout_global(Some(Duration::from_secs(3)))
        .build();
    let audio = wav();
    let worker = thread::spawn(move || {
        upload(
            request,
            model,
            (language, spoken),
            KEY,
            &audio,
            &AtomicBool::new(false),
        )
    });
    server.set_nonblocking(true)?;
    let stream = loop {
        match server.accept() {
            Ok((stream, _)) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(!worker.is_finished(), "O cliente não se conectou.");
                thread::sleep(Duration::from_millis(2));
            }
            Err(error) => return Err(error.into()),
        }
    };
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut stream = BufReader::new(stream);
    let mut headers = String::new();
    while !headers.ends_with("\r\n\r\n") {
        assert!(stream.read_line(&mut headers)? > 0);
    }
    assert!(headers.starts_with("POST /transcribe HTTP/1.1"));
    let field = |name: &str| {
        headers
            .lines()
            .filter_map(|line| line.split_once(": "))
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .unwrap()
            .1
    };
    assert_eq!(field("authorization"), format!("Bearer {KEY}"));
    let boundary = field("content-type")
        .strip_prefix("multipart/form-data; boundary=")
        .unwrap();
    let mut bytes = vec![0; field("content-length").parse()?];
    stream.read_exact(&mut bytes)?;
    let parts = String::from_utf8_lossy(&bytes);
    assert!(parts.contains(&format!("name=\"model\"\r\n\r\n{model}\r\n")));
    match spoken.code() {
        Some(code) => {
            assert!(parts.contains(&format!("name=\"{language}\"\r\n\r\n{code}\r\n")))
        }
        None => assert!(!parts.contains("name=\"language")),
    }
    assert!(
        parts.contains("name=\"file\"; filename=\"ditado.wav\"\r\nContent-Type: audio/wav\r\n\r\n")
    );
    assert!(bytes.ends_with(&[wav(), format!("\r\n--{boundary}--\r\n").into_bytes()].concat()));
    assert!(!parts.contains(KEY));

    write!(
        stream.get_mut(),
        "HTTP/1.1 {status} Reply\r\nContent-Length: {}\r\nLocation: http://{addr}/other\r\nConnection: close\r\n\r\n{reply}",
        reply.len()
    )?;
    drop(stream);
    let result = worker.join().unwrap();
    assert_eq!(
        server.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    result
}

#[test]
fn each_service_receives_only_the_final_wav_and_returns_text() -> Result<()> {
    for provider in [Provider::Groq, Provider::OpenAI] {
        assert_eq!(
            exchange(
                provider,
                200,
                r#"{"text":"  Tulipa azul. ","languages":[{"code":"pt"}]}"#
            )?,
            "Tulipa azul."
        );
    }
    Ok(())
}

#[test]
fn errors_and_redirects_do_not_resend_or_disclose_data() {
    for status in [307, 401, 429, 500] {
        let error = exchange(
            Provider::Groq,
            status,
            &format!(r#"{{"text":"{KEY} fala-ficticia"}}"#),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), UNAVAILABLE);
        let details = format!("{error:?}");
        assert!(!details.contains(KEY) && !details.contains("fala-ficticia"));
    }
}

#[test]
fn invalid_or_sensitive_responses_are_never_returned() {
    for reply in [
        "x",
        "{}",
        r#"{"text":1}"#,
        r#"{"text":" "}"#,
        r#"{"text":"a\u0000b"}"#,
        r#"{"text":"fala-ficticia","error":"interno"}"#,
        &format!(r#"{{"text":"{KEY}"}}"#),
        &format!(r#"{{"text":"{}"}}"#, "a".repeat(256 * 1024)),
    ] {
        let error = exchange(Provider::OpenAI, 200, reply).unwrap_err();
        assert_eq!(error.to_string(), INVALID);
        let details = format!("{error:?}");
        assert!(!details.contains(KEY) && !details.contains("fala-ficticia"));
    }
}

#[test]
fn upload_names_the_chosen_language_and_omits_it_when_detecting() -> Result<()> {
    for provider in [Provider::Groq, Provider::OpenAI] {
        for tag in ["en-US", "nb-NO", "auto"] {
            let spoken = Language::from_tag(tag).unwrap();
            let text = exchange_in(spoken, provider, 200, r#"{"text":"Blue tulip."}"#)?;
            assert_eq!(text, "Blue tulip.");
        }
    }
    Ok(())
}
