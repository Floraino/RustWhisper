use super::*;
use std::time::{Duration, Instant};

#[test]
fn mac_poll_ignores_own_input_and_never_confirms_release_on_missing_metadata() {
    assert_eq!(mac_input(&[], 12), Some(false));
    assert_eq!(mac_input(&[12], 12), Some(false));
    assert_eq!(mac_input(&[12, 0], 12), None);
    assert_eq!(mac_input(&[12, 0, 23], 12), Some(true));
}

fn clock() -> impl Fn(u64) -> Instant {
    let start = Instant::now();
    move |secs| start + Duration::from_secs(secs)
}

#[test]
fn requires_two_seconds_unblocked_and_a_minute_idle_to_rearm() {
    let mut detector = Detector::default();
    let at = clock();
    for t in 0..=5 {
        assert!(!detector.observe(at(t), Some(true), t <= 3));
    }
    assert!(detector.observe(at(6), Some(true), false));
    assert!(!detector.observe(at(7), Some(true), false));
    for t in 8..=67 {
        assert!(!detector.observe(at(t), Some(false), false));
    }
    assert!(!detector.observe(at(68), Some(true), false));
    assert!(!detector.observe(at(70), Some(true), false));
    for t in 71..=131 {
        assert!(!detector.observe(at(t), Some(false), false));
    }
    assert!(!detector.observe(at(132), Some(true), false));
    assert!(detector.observe(at(134), Some(true), false));
}

#[test]
fn failure_and_suspension_interrupt_evidence_not_cooldown() {
    let mut detector = Detector::default();
    let at = clock();
    for (sec, sample) in [(0, Some(true)), (1, None), (2, Some(true)), (9, Some(true))] {
        assert!(!detector.observe(at(sec), sample, false));
    }
    assert!(detector.observe(at(11), Some(true), false));
    for sec in 12..=80 {
        assert!(!detector.observe(at(sec), None, false));
    }
    assert!(!detector.observe(at(81), Some(true), false));
    assert!(!detector.observe(at(83), Some(true), false));
    detector.dismiss(at(84));
    for t in 85..=385 {
        assert!(!detector.observe(at(t), Some(true), false));
    }
    assert!(detector.observe(at(386), Some(true), false));
}

#[test]
fn long_call_ends_once_after_five_seconds_without_remote_audio() {
    let mut end = AutoEnd::default();
    let at = clock();
    for t in 0..=38 {
        assert!(!end.tick(at(t), Some(t < 30), true, t == 33, false));
    }
    assert!(end.tick(at(39), Some(false), true, false, false));
    assert!(!end.tick(at(40), Some(false), true, false, false));
}

#[test]
fn brief_access_needs_sixty_seconds_of_both_channels_quiet_and_unmuted_mic() {
    let mut end = AutoEnd::default();
    let at = clock();
    for t in 0..189 {
        assert!(!end.tick(at(t), Some(t < 29), t == 101, t == 128, t < 90));
    }
    assert!(end.tick(at(189), Some(false), false, false, false));
}

#[test]
fn lost_signal_and_sleep_cannot_finish_a_live_call() {
    let mut end = AutoEnd::default();
    let at = clock();
    for t in 0..=90 {
        assert!(!end.tick(at(t), Some(t < 87), false, false, false));
    }
    for t in 91..140 {
        assert!(!end.tick(at(t), None, false, false, false));
    }
    for t in 180..240 {
        assert!(!end.tick(at(t), None, false, false, false));
    }
    assert!(end.tick(at(240), None, false, false, false));
}

#[test]
fn device_flap_or_resume_does_not_arm_early_stop() {
    let at = clock();
    let mut end = AutoEnd::default();
    for t in 0..=99 {
        let active = !(40..44).contains(&t);
        assert!(!end.tick(at(t), Some(active), false, false, true));
    }
    for t in 150..=220 {
        assert!(!end.tick(at(t), Some(false), false, false, true));
    }
}
