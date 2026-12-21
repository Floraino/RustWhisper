use super::*;
use std::time::Duration;

#[test]
fn exact_device_only_and_no_ambiguous_choice() {
    let list = [("Fone", 1), ("Fone USB", 2), ("Fone", 3)];
    let options = || list.map(|(name, id)| (name.to_owned(), id)).into_iter();
    assert_eq!(named(options(), "Fone USB").unwrap(), 2);
    assert!(named(options(), "Fone").is_err());
    assert!(named(options(), "Ausente").is_err());
}

#[test]
fn repeated_drains_preserve_fractional_frames_and_mix_channels() {
    let mut pcm = Buffer::new(44_100, 2, false);
    let mut output = Vec::new();
    for _ in 0..100 {
        pcm.push(&[16384i16, 0].repeat(147));
        output.extend(pcm.drain(Instant::now()).unwrap());
    }
    assert_eq!(output.len(), 14_700 * RATE / 44_100);
    assert!(output.iter().all(|v| (v - 0.25).abs() < 0.00001));
}

#[test]
fn queue_limit_bounds_pending_audio_and_allows_meetings_over_ten_minutes() {
    let mut mic = Buffer::new(RATE, 1, false);
    let packet = vec![0.125f32; LIMIT];
    for _ in 0..=600 * RATE / LIMIT {
        mic.push(&packet);
        assert_eq!(mic.drain(Instant::now()).unwrap(), packet);
    }
    assert_eq!(mic.samples.capacity(), LIMIT);
}

#[test]
fn independent_sources_and_loopback_can_stay_silent() {
    let mut mic = Buffer::new(RATE, 1, false);
    let mut pc = Buffer::new(RATE, 1, true);
    mic.push(&[0.75f32]);
    pc.push(&[0.25f32]);
    assert_eq!(mic.drain(Instant::now()).unwrap(), [0.75]);
    assert_eq!(pc.drain(Instant::now()).unwrap(), [0.25]);
    let later = Instant::now() + Duration::from_secs(30);
    assert!(pc.drain(later).unwrap().is_empty());
    assert!(mic.drain(later).is_err());
    pc.fail();
    assert!(pc.drain(later).is_err());
}

#[test]
fn overflow_disconnect_and_invalid_packets_never_publish_partial_audio() {
    for packet in [vec![0.5f32], vec![0.5, f32::NAN], vec![0.25; 2 * LIMIT]] {
        let mut mic = Buffer::new(RATE, 2, false);
        mic.push(&[0.25f32, 0.25]);
        mic.push(&packet);
        assert!(mic.drain(Instant::now()).is_err());
        mic.push(&[0.75f32, 0.75]);
        assert!(mic.drain(Instant::now()).is_err());
        assert!(mic.samples.is_empty());
    }
}

#[test]
fn mute_drops_pending_audio_and_resampling_state_and_resume_can_fail() {
    let fresh = || Ok(Buffer::new(48_000, 1, true));
    let mut running = Some(fresh());
    running
        .as_mut()
        .unwrap()
        .as_mut()
        .unwrap()
        .push(&[0.5f32; 5]);
    switch(&mut running, true, || panic!());
    assert!(running.is_none());
    switch(&mut running, false, fresh);
    switch(&mut running, false, || panic!());
    let audio = running.as_mut().unwrap().as_mut().unwrap();
    audio.push(&[0.0f32; 4]);
    assert_eq!(audio.drain(Instant::now()).unwrap(), [0.0]);
    switch(&mut running, true, fresh);
    switch(&mut running, false, || anyhow::bail!("indisponível"));
    assert!(matches!(running, Some(Err(_))));
}
