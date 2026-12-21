use super::*;
#[test]
fn process_only_transcribed_audio_and_remove_on_success_or_failure() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "rw-voices-{}-{}",
        std::process::id(),
        jiff::Timestamp::now().as_nanosecond()
    ));
    fs::create_dir(&root)?;
    for success in [true, false] {
        let mut temp = Audio::create(&root, 100)?;
        let path = temp.path.clone();
        temp.append(&vec![0.15; RATE])?;
        temp.append(&vec![0.25; RATE])?;
        let output = temp.process(|wav| {
            let reader = hound::WavReader::open(wav)?;
            assert_eq!(reader.spec().sample_rate, 16000);
            assert_eq!(reader.duration(), 32000);
            if !success {
                anyhow::bail!("teste")
            }
            Ok([(0., 0.2, 0), (0.2, 1.1, 1), (1.1, 2., 0)]
                .map(|(start, end, speaker)| Turn {
                    start,
                    end,
                    speaker,
                })
                .into())
        });
        if success {
            assert_eq!(output?, ["Pessoa 2", "Pessoa 1"])
        } else {
            assert!(output.is_err())
        }
        assert!(!path.exists());
    }
    let temp = Audio::create(&root, 101)?;
    let path = temp.path.clone();
    drop(temp);
    assert!(!path.exists());
    fs::write(&path, [])?;
    let other = path.with_file_name("outro.wav");
    fs::write(&other, [])?;
    recover(&root)?;
    assert!(other.is_file() && !path.exists());
    fs::remove_file(&other)?;
    fs::remove_dir(path.parent().unwrap())?;
    fs::remove_dir(root)?;
    Ok(())
}
