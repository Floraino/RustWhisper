use super::*;

#[test]
fn reads_overlaps_and_keeps_the_same_speaker() {
    let stdout = "Config\r\nStarted\r\n0.03 -- 3.5 speaker_04\r\n3.4 -- 5 speaker_00\r\n6 -- 7.09 speaker_04\r\n";
    let turns = parse_turns(stdout, 7., 8).unwrap();
    assert_eq!(turns.len(), 3);
    assert_eq!((turns[0].start, turns[0].end), (0.03, 3.5));
    assert_eq!(turns[2].end, 7.0);
    assert_ne!(turns[0].speaker, turns[1].speaker);
    assert_eq!(turns[0].speaker, turns[2].speaker);
    assert!(turns.iter().all(|t| t.speaker < 2));
}

#[test]
fn ignores_a_blip_and_keeps_the_most_active_voices_up_to_the_limit() {
    let stdout =
        "Started\n0 -- 0.2 speaker_01\n2 -- 4 speaker_02\n4 -- 7 speaker_09\n9 -- 14 speaker_11\n";
    let turns = parse_turns(stdout, 14., 8).unwrap();
    assert_eq!(turns.len(), 3);
    let turns = parse_turns(stdout, 14., 2).unwrap();
    assert_eq!(turns.len(), 2);
    assert_eq!((turns[0].start, turns[1].start), (4., 9.));
    assert_ne!(turns[0].speaker, turns[1].speaker);
    assert!(turns.iter().all(|t| t.speaker < 2));
}

#[test]
fn rejects_bogus_or_incomplete_results() {
    for line in [
        "NaN -- 2 speaker_01",
        "-1 -- 2 speaker_01",
        "1 -- inf speaker_01",
        "2 -- 1 speaker_01",
        "2 -- 2 speaker_01",
        "1 -- 42 speaker_01",
        "1 -- 2 speaker_A",
        "1 -- 2 speaker_01 extra",
        "1 -- 2",
        "invalid",
    ] {
        assert!(parse_turns(&format!("Started\n0 -- 1 speaker_01\n{line}"), 3., 8).is_err());
    }
    assert!(parse_turns("1 -- 2 speaker_00", 5., 8).is_err());
}

#[test]
fn uses_the_reference_threshold_for_each_duration() {
    assert_eq!(threshold(900.), 0.6);
    assert!((threshold(2250.) - 0.65).abs() < 1e-6);
    assert!((threshold(5400.) - 0.7).abs() < 1e-6);
}

mod local {
    use super::*;
    use crate::recordings;
    use std::fs;
    use std::io::Write;
    #[cfg(windows)]
    use std::path::Path;
    use std::process::Command;
    use std::time::Duration;

    fn fixture(name: &str, bytes: &[u8]) -> Result<std::path::PathBuf> {
        let dir = crate::engine::data_dir()?.join("bench/voices12");
        fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}-{name}.wav", std::process::id()));
        fs::File::create_new(&path)?.write_all(bytes)?;
        Ok(path)
    }

    #[test]
    fn validates_the_wav_and_speaker_limit_before_calling_the_engine() -> Result<()> {
        let mut audio = recordings::encode(&[0.; 16000])?;
        let path = fixture("validation", &audio)?;
        assert_eq!(wav_duration(&path)?, 1.);
        for limit in [0, 9] {
            assert!(identify(&path, limit).is_err());
        }
        for index in [0, 4, 22, 24, 34, 40] {
            audio[index] ^= 1;
            fs::write(&path, &audio)?;
            assert!(wav_duration(&path).is_err());
            audio[index] ^= 1;
        }
        fs::write(&path, &audio[..43])?;
        assert!(wav_duration(&path).is_err());
        fs::remove_file(path)?;
        Ok(())
    }

    #[test]
    fn timeout_stops_the_child() {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.args([
            "--exact",
            "diarization::tests::local::timeout_stops_the_child",
        ]);
        if std::env::var_os("RW_TEST_SLEEP").is_some() {
            std::thread::sleep(Duration::from_secs(30));
            return;
        }
        command.env("RW_TEST_SLEEP", "1");
        let started = std::time::Instant::now();
        let error = run(command, Duration::from_millis(100)).unwrap_err();
        assert!(error.to_string().contains("tempo"));
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "Requer setup-speakers.ps1 e vozes Maria e Zira do Windows."]
    fn distinguishes_two_alternating_synthetic_voices() -> Result<()> {
        assert!(available());
        let sample = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/diarization/voices.ps1"))
            .output()?;
        assert!(sample.status.success());
        let analyze = |bytes: &[u8]| -> Result<Vec<Turn>> {
            let mut wav = recordings::header(bytes.len() as u32).to_vec();
            wav.extend_from_slice(bytes);
            let path = fixture("synthetic meeting", &wav)?;
            let result = identify(&path, 8);
            fs::remove_file(path)?;
            result
        };
        assert!(analyze(&[0; 64_000])?.is_empty());
        let single = analyze(&sample.stdout[64_000..192_000])?;
        assert!(!single.is_empty());
        assert!(single.iter().all(|t| t.speaker == 0 && t.end <= 4.));
        let turns = analyze(&sample.stdout)?;
        assert!(turns.iter().all(|turn| turn.speaker < 2));
        let speakers = [3., 10., 15., 21.].map(|t| {
            turns
                .iter()
                .find(|turn| turn.start <= t && t <= turn.end)
                .unwrap()
                .speaker
        });
        assert_ne!(speakers[0], speakers[1]);
        assert_eq!(speakers[..2], speakers[2..]);
        Ok(())
    }
}
