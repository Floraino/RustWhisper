use super::*;

fn metadata(id: &str, availability: &str, live_status: &str, duration: u32) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "id": id,
        "availability": availability,
        "live_status": live_status,
        "duration": duration,
        "title": "Exemplo \r de fala\u{7}",
        "ext": "m4a",
        "filesize": 128,
    }))
    .unwrap()
}

#[test]
fn only_the_requested_public_video_within_the_duration_is_accepted() {
    let id = "abcdefghijk";
    let item = read_metadata(&metadata(id, "public", "not_live", 7200), id).unwrap();
    assert_eq!(item.title, "Exemplo  de fala");
    assert_eq!(item.extension, "m4a");
    assert_eq!(item.bytes, Some(128));
    for value in [
        metadata("12345678901", "public", "not_live", 5),
        metadata(id, "needs_auth", "not_live", 5),
        metadata(id, "unlisted", "not_live", 5),
        metadata(id, "public", "is_live", 5),
        metadata(id, "public", "not_live", 7201),
        metadata(id, "public", "not_live", 0),
        b"{}".to_vec(),
    ] {
        assert!(read_metadata(&value, id).is_err());
    }
}

#[test]
fn fake_pipe_discards_bytes_at_the_limit_without_writing_the_overflow() -> Result<()> {
    let mut bytes = Vec::new();
    let stop = AtomicBool::new(false);
    let (sender, stream) = sync_channel(2);
    sender.send(Ok(b"abcd".to_vec()))?;
    sender.send(Ok(b"efghij".to_vec()))?;
    drop(sender);
    let result = collect(
        &stream,
        8,
        &stop,
        Instant::now() + Duration::from_secs(2),
        |chunk, _| {
            bytes.extend_from_slice(chunk);
            Ok(())
        },
    );
    assert!(result.is_err());
    assert_eq!(bytes, b"abcd");
    Ok(())
}

#[test]
fn argument_boundary_never_loads_a_link_or_configuration_from_the_user() {
    assert!(video_url("--watch=x").is_err());
    assert!(video_url("abcdefghijk?secret").is_err());
    assert_eq!(
        video_url("abcdefghijk").unwrap(),
        "https://www.youtube.com/watch?v=abcdefghijk"
    );
    let command = command(
        Path::new("yt-dlp.exe"),
        Path::new("temp"),
        "abcdefghijk",
        FORMAT,
    )
    .unwrap();
    let args: Vec<_> = command.get_args().collect();
    for flag in [
        "--ignore-config",
        "--no-plugin-dirs",
        "--no-remote-components",
        "--no-js-runtimes",
        "--no-playlist",
        "--no-cookies",
        "--no-cookies-from-browser",
        "--no-wait-for-video",
    ] {
        assert!(args.contains(&std::ffi::OsStr::new(flag)));
    }
}

#[test]
fn waiting_for_more_audio_can_be_cancelled_or_expire() {
    let (_sender, stream) = sync_channel(1);
    let timeout = Instant::now() + Duration::from_secs(60);
    let stopped = AtomicBool::new(true);
    let error = collect(&stream, MAX_BYTES, &stopped, timeout, |_, _| panic!()).unwrap_err();
    assert_eq!(error.to_string(), CANCELLED);
    let active = AtomicBool::new(false);
    let error = collect(&stream, MAX_BYTES, &active, Instant::now(), |_, _| panic!()).unwrap_err();
    assert!(error.to_string().contains("tempo de espera"));
}
