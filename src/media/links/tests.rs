use super::*;

#[test]
fn links_only_accept_a_single_remote_https_address() {
    for raw in [
        "http://example.test/fala.wav",
        "file:///C:/dados/fala.wav",
        "https://user:pass@example.test/fala.wav",
        "https://example.test:8443/fala.wav",
        "https://example.test/fala.wav\nhttps://example.test/outra.wav",
    ] {
        assert!(Link::parse(raw).is_err());
    }
    let input = Link::parse(" https://example.test/fala.wav?chave=ficticia ").unwrap();
    assert!(matches!(input.0, Kind::Direct(_)));
}

#[test]
fn youtube_keeps_only_the_id_for_the_individual_video() {
    for raw in [
        "https://www.youtube.com/watch?v=FAKE-VIDEO1&list=FICTICIA&t=45s",
        "https://youtu.be/FAKE-VIDEO1?si=ficticio",
        "https://m.youtube.com/shorts/FAKE-VIDEO1",
        "https://youtube.com/embed/FAKE-VIDEO1",
    ] {
        assert!(matches!(Link::parse(raw).unwrap().0, Kind::Youtube(id) if id == "FAKE-VIDEO1"));
    }
    for raw in [
        "https://youtube.com/playlist?list=FICTICIA",
        "https://youtube.com/live/FAKE-VIDEO1",
        "https://youtu.be/FAKE-VIDEO1/outra-coisa",
        "https://youtube.com/watch?v=FAKE-VIDEO1&v=FAKE-VIDEO2",
        "https://youtube.com/watch?v=../arquivo.exe",
    ] {
        assert!(Link::parse(raw).is_err());
    }
    let other = Link::parse("https://youtube.com.example.test/fala.wav").unwrap();
    assert!(matches!(other.0, Kind::Direct(_)));
}

#[test]
#[ignore = "Exercita HTTPS público com fixture sintética do projeto Hound"]
fn downloads_a_public_synthetic_wav_over_https() -> Result<()> {
    let link = Link::parse(
        "https://raw.githubusercontent.com/ruuda/hound/master/testsamples/pcmwaveformat-16bit-44100Hz-mono.wav",
    )?;
    let temp = tempfile::tempdir()?;
    let (file, title) = link.download(temp.path(), &AtomicBool::default(), &mut |_| {})?;
    assert!(file.starts_with(temp.path()));
    assert_eq!(title, "Transcrição de raw.githubusercontent.com");
    let values = hound::WavReader::open(file)?
        .samples::<i16>()
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(values, [2, -3, 5, -7]);
    Ok(())
}

#[test]
#[ignore = "Exercita o download público autorizado, com yt-dlp instalado"]
fn downloads_a_public_youtube_audio_and_decodes_it_locally() -> Result<()> {
    let link = Link::parse("https://www.youtube.com/watch?v=YE7VzlLtp-4")?;
    let temp = tempfile::tempdir()?;
    let cancelled = AtomicBool::default();
    let (file, title) = link.download(temp.path(), &cancelled, &mut |_| {})?;
    assert!(file.starts_with(temp.path()));
    assert_eq!(title, "Big Buck Bunny");
    let mut samples = 0;
    super::super::decode::decode(&file, &cancelled, |pcm, _| {
        samples += pcm.len();
        Ok(())
    })?;
    assert!(samples >= 500 * crate::engine::RATE);
    Ok(())
}
