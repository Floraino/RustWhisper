use super::*;
use std::io::{Seek, SeekFrom, Write};

fn wav(rate: u32, channels: u16, length: usize) -> tempfile::NamedTempFile {
    let f = tempfile::NamedTempFile::new().unwrap();
    let format = hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::new(f.reopen().unwrap(), format).unwrap();
    for _ in 0..length {
        wav.write_sample(16_384_i16).unwrap();
        if channels == 2 {
            wav.write_sample(0_i16).unwrap();
        }
    }
    wav.finalize().unwrap();
    f
}

#[test]
fn resamples_stereo_across_packets_and_preserves_the_tail() {
    let f = wav(44_100, 2, 44_100 * 21);
    let mut parts = Vec::new();
    decode(f.path(), &AtomicBool::new(false), |audio, progress| {
        assert!(audio.iter().all(|&value| (value - 0.25).abs() < 0.0001));
        parts.push((audio.len(), progress));
        Ok(())
    })
    .unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].0, 20 * 16_000);
    assert_eq!(parts[1], (16_000, Some(1.0)));
    assert!((parts[0].1.unwrap() - 20.0 / 21.0).abs() < 0.0001);
}

#[test]
fn keeps_speech_band_and_reduces_aliasing() {
    let mut converter = Converter::new(48_000, None).unwrap();
    let mut result = Vec::new();
    let mut emit = |audio: Vec<f32>, _| {
        result.extend(audio);
        Ok(())
    };
    for sample in [1.0, 0.0, -1.0].into_iter().cycle().take(300) {
        converter.push(sample, &mut emit).unwrap();
    }
    converter.finish(&mut emit).unwrap();
    assert_eq!(result, vec![0.0; 100]);
}

#[test]
fn upsamples_without_dropping_the_last_sample() {
    let f = wav(8_000, 1, 1_001);
    let mut count = 0;
    decode(f.path(), &AtomicBool::new(false), |audio, _| {
        count += audio.len();
        Ok(())
    })
    .unwrap();
    assert_eq!(count, 2_002);
}

#[test]
fn rejects_invalid_media_and_cancelled_read() {
    let f = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(f.path(), b"nao e uma gravacao").unwrap();
    let err = decode(f.path(), &AtomicBool::new(false), |_, _| panic!()).unwrap_err();
    assert!(err.to_string().contains("formato"));
    let err = decode(f.path(), &AtomicBool::new(true), |_, _| panic!()).unwrap_err();
    assert!(err.to_string().contains("cancelada"));
}

#[test]
fn stops_after_the_current_callback_when_cancelled() {
    let f = wav(16_000, 1, 16_000 * 21);
    let flag = AtomicBool::new(false);
    let mut parts = 0;
    let result = decode(f.path(), &flag, |_, _| {
        parts += 1;
        flag.store(true, Ordering::Relaxed);
        Ok(())
    });
    assert!(result.unwrap_err().to_string().contains("cancelada"));
    assert_eq!(parts, 1);
}

#[test]
fn rejects_truncated_wave_instead_of_finishing_it() {
    let f = wav(16_000, 1, 16_000 * 22);
    let file = f.reopen().unwrap();
    file.set_len(file.metadata().unwrap().len() - 16_000)
        .unwrap();
    assert!(decode(f.path(), &AtomicBool::new(false), |_, _| Ok(())).is_err());
}

#[test]
fn rejects_long_file_from_metadata_or_during_conversion() {
    let f = wav(16_000, 1, 1);
    let mut file = f.reopen().unwrap();
    let size = 2 * 16_000 * 7_201_u32;
    file.seek(SeekFrom::Start(4)).unwrap();
    file.write_all(&(36 + size).to_le_bytes()).unwrap();
    file.seek(SeekFrom::Start(40)).unwrap();
    file.write_all(&size.to_le_bytes()).unwrap();
    let err = decode(f.path(), &AtomicBool::new(false), |_, _| panic!()).unwrap_err();
    assert!(err.to_string().contains("duas horas"));

    let mut converter = Converter::new(16_000, None).unwrap();
    converter.input_frames = 16_000 * 7_200;
    assert!(
        converter
            .push(0.0, &mut |_, _| panic!())
            .unwrap_err()
            .to_string()
            .contains("duas horas")
    );
}

#[test]
fn preserves_an_audio_gap_reported_by_the_container() {
    let mut converter = Converter::new(16_000, None).unwrap();
    let mut audio = Vec::new();
    let mut emit = |samples, _| {
        audio.extend(samples);
        Ok(())
    };
    converter.align(0.25, &mut emit).unwrap();
    converter.push(0.25, &mut emit).unwrap();
    converter.finish(&mut emit).unwrap();
    assert_eq!(audio.len(), 4_001);
    assert!(audio[..4_000].iter().all(|sample| *sample == 0.0));
    assert_eq!(audio[4_000], 0.25);
}
