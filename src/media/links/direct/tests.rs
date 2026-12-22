use super::*;
use std::io::Cursor;

fn url(raw: &str) -> Url {
    Url::parse(raw).unwrap()
}

#[test]
fn only_public_https_and_no_credentials() {
    for raw in [
        "http://example.com/a.wav",
        "https://user:secret@example.com/a.wav",
        "https://example.com:8443/a.wav",
        "https://127.0.0.1/a.wav",
        "https://localhost/a.wav",
        "https://192.168.0.2/a.wav",
        "https://[::ffff:127.0.0.1]/a.wav",
        "https://[64:ff9b::7f00:1]/a.wav",
    ] {
        let error = check_url(&url(raw)).unwrap_err();
        assert!(!error.to_string().contains(raw));
        assert!(!error.to_string().contains("secret"));
    }
    assert!(check_url(&url("https://example.com/a.wav?token=fictional")).is_ok());
    assert!(check_url(&url("https://example.com:443/a.wav")).is_ok());
}

#[test]
fn resolver_rejects_actual_local_addresses() {
    let config = Config::builder().build();
    let local = "https://127.0.0.1/".parse().unwrap();
    let public = "https://1.1.1.1/".parse().unwrap();
    assert!(
        PublicResolver
            .resolve(&local, &config, NextTimeout::default())
            .is_err()
    );
    assert!(
        PublicResolver
            .resolve(&public, &config, NextTimeout::default())
            .is_ok()
    );
}

#[test]
fn redirects_are_resolved_and_revalidated() {
    let initial = url("https://example.com/previous/file.wav?token=Fictional");
    assert_eq!(
        redirect(&initial, "../next.wav").unwrap().path(),
        "/next.wav"
    );
    for destination in [
        "http://example.com/file.wav",
        "https://example.com:8443/file.wav",
        "//10.0.0.1/private",
        "https://bad.example:abc/",
    ] {
        assert!(redirect(&initial, destination).is_err());
    }
}

#[test]
fn content_format_must_be_media_and_titles_drop_path_and_query() {
    let source = url("https://example.com/private/Fictional.wav?token=Fictional");
    assert!(media_extension(Some("audio/wav; charset=utf-8"), &source).is_ok());
    assert!(media_extension(Some("application/octet-stream"), &source).is_ok());
    assert!(media_extension(Some("text/html"), &source).is_err());
    assert!(
        media_extension(
            Some("application/octet-stream"),
            &url("https://example.com/unknown")
        )
        .is_err()
    );
    let title = note_title(&source);
    assert!(title.contains("example.com"));
    assert!(!title.contains("Fictional"));
}

#[test]
fn copies_in_bounds_checks_length_and_stops_on_cancellation() {
    let stop = AtomicBool::new(false);
    let mut target = Vec::new();
    let mut ratios = Vec::new();
    copy_body(
        Cursor::new(b"abc"),
        &mut target,
        3,
        Some(3),
        &stop,
        &mut |ratio| ratios.push(ratio),
    )
    .unwrap();
    assert_eq!(target, b"abc");
    assert_eq!(ratios.last(), Some(&Some(1.0)));
    target.clear();
    assert!(
        copy_body(
            Cursor::new(b"abcd"),
            &mut target,
            3,
            None,
            &stop,
            &mut |_| {}
        )
        .is_err()
    );
    assert!(target.len() <= 3);
    assert!(
        copy_body(
            Cursor::new(b"ab"),
            &mut target,
            3,
            Some(3),
            &stop,
            &mut |_| {}
        )
        .is_err()
    );
    target.clear();
    stop.store(true, Ordering::Release);
    assert!(
        copy_body(
            Cursor::new(b"abc"),
            &mut target,
            3,
            Some(3),
            &stop,
            &mut |_| {}
        )
        .is_err()
    );
    assert!(target.is_empty());
}
