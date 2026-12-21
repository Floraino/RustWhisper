use super::*;
use std::cell::Cell;

#[test]
fn portable_shortcuts_validate_before_adapting() {
    assert_eq!(Shortcut::default().to_string(), "Globo/Fn");
    assert_eq!(Shortcut::default().code(), 0xa3 << 16);
    let keys = (0x70..=0x83).chain(0x30..=0x39).chain(0x41..=0x5a);
    let mut physical = std::collections::HashSet::new();
    for vk in keys {
        let key = Shortcut::new(true, true, true, vk).unwrap();
        assert_eq!(Shortcut::from_code(key.code()).unwrap(), key);
        assert!(physical.insert(key.physical()));
    }
    for vk in 0x84..=0x87 {
        assert_eq!(
            Shortcut::from_code((vk << 16) | 3).unwrap(),
            Shortcut::default()
        );
        assert!(Shortcut::new(false, false, false, vk as u16).is_err());
    }
    for bad in [
        0,
        u32::MAX,
        0x410000,
        0x300004,
        0xa30001,
        0x840008,
        0x880000,
    ] {
        assert!(Shortcut::from_code(bad).is_err());
    }
    assert_eq!(
        Shortcut::from_code(0x780003).unwrap().to_string(),
        "Ctrl+Option+F9"
    );
}

#[test]
fn globe_toggle_needs_a_clean_release_even_if_already_recording() {
    let mut state = State::default();
    let globe = Shortcut::default();
    for _ in 0..2 {
        assert_eq!(state.edge(globe, true, false), None);
        assert!(!state.interrupt());
        assert_eq!(state.edge(globe, false, false), None);
        assert_eq!(state.edge(globe, true, false), None);
        assert_eq!(state.edge(globe, false, false), Some(true));
        assert_eq!(state.edge(globe, false, false), None);
    }
}

#[test]
fn interrupted_hold_cancels_once_and_never_finishes_on_release() {
    let mut state = State::default();
    let globe = Shortcut::default();
    assert_eq!(state.edge(globe, true, true), Some(true));
    assert!(state.interrupt());
    assert!(!state.interrupt());
    assert_eq!(state.edge(globe, true, true), None);
    assert_eq!(state.edge(globe, false, true), None);
    assert_eq!(state.edge(globe, true, true), Some(true));
    assert_eq!(state.edge(globe, false, true), Some(false));
}

#[test]
fn other_shortcuts_are_unaffected_by_globe_combinations() {
    let mut state = State::default();
    let key = Shortcut::from_code(0x780003).unwrap();
    state.bind(key, |_| true).unwrap();
    assert_eq!(state.edge(key, true, false), Some(true));
    assert!(!state.interrupt());
    assert_eq!(state.edge(key, false, false), Some(false));
}

#[test]
fn changing_or_repeating_a_held_key_never_starts_a_second_recording() {
    let mut state = State::default();
    let globe = Shortcut::default();
    let other = Shortcut::from_code(0x780003).unwrap();
    assert_eq!(state.edge(other, true, true), None);
    assert_eq!(state.edge(globe, true, true), Some(true));
    assert_eq!(state.edge(globe, true, true), None);
    assert_eq!(state.edge(other, false, true), None);
    assert!(state.pause(true).is_err());
    assert!(state.bind(other, |_| true).is_err());
    assert_eq!(state.edge(globe, false, true), Some(false));
    assert_eq!(state.edge(globe, false, true), None);
    assert!(state.bind(other, |_| false).is_err());
    assert_eq!(state.active, globe);
}

#[test]
fn paused_key_records_only_a_binding_and_waits_for_release() {
    let mut state = State::default();
    let globe = Shortcut::default();
    let other = Shortcut::from_code(0x780003).unwrap();
    state.bind(other, |_| true).unwrap();
    state.pause(true).unwrap();
    assert_eq!(state.edge(globe, true, true), None);
    assert_eq!(state.recorded.take(), Some(globe));
    state.bind(globe, |_| true).unwrap();
    state.pause(false).unwrap();
    assert_eq!(state.edge(globe, true, true), None);
    assert_eq!(state.edge(globe, false, true), None);
    assert_eq!(state.edge(globe, true, true), Some(true));
}

#[test]
fn insertion_fails_closed_before_write_and_rechecks_before_enter() {
    let original = Target(7);
    for bad in ["", "   ", "x\0y", "x\u{1b}", "x\u{2029}", "x\ny", "x\ty"] {
        assert!(
            original
                .deliver(
                    bad,
                    true,
                    || (Some(original), false),
                    |_| panic!(),
                    || panic!()
                )
                .is_err()
        );
    }
    for changed in [Some(Target(8)), None] {
        assert!(
            original
                .deliver("Olá", true, || (changed, true), |_| panic!(), || panic!())
                .is_err()
        );
        let current = Cell::new(Some(original));
        assert!(
            original
                .deliver(
                    "Olá",
                    true,
                    || (current.get(), true),
                    |_| {
                        current.set(changed);
                        true
                    },
                    || panic!()
                )
                .is_err()
        );
    }
    assert!(
        original
            .deliver(
                "Olá",
                true,
                || (Some(original), true),
                |_| false,
                || panic!()
            )
            .is_err()
    );
}

#[test]
fn only_send_issues_enter_after_a_successful_write() {
    let original = Target(5);
    for send in [true, false] {
        let entered = Cell::new(false);
        original
            .deliver(
                "Um\r\nDois\t✓",
                send,
                || (Some(original), true),
                |text| {
                    assert_eq!(text.to_str().unwrap(), "Um\nDois\t✓");
                    true
                },
                || {
                    entered.set(true);
                    true
                },
            )
            .unwrap();
        assert_eq!(entered.get(), send);
    }
}

#[test]
fn instance_lock_follows_file_lifetime() {
    let path = std::env::temp_dir().join(format!("rw-mac-lock-{}-test", std::process::id()));
    std::fs::File::create_new(&path).unwrap();
    let first = instance::lock(&path).unwrap().unwrap();
    assert!(instance::lock(&path).unwrap().is_none());
    drop(first);
    assert!(instance::lock(&path).unwrap().is_some());
    std::fs::remove_file(path).unwrap();
}
