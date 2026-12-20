use anyhow::{Result, ensure};
use std::fmt;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub(super) vk: u16,
    pub(super) modifiers: u32,
}

impl Default for Shortcut {
    fn default() -> Self {
        Self {
            vk: VK_F9,
            modifiers: MOD_CONTROL | MOD_ALT,
        }
    }
}

impl Shortcut {
    pub fn new(ctrl: bool, alt: bool, shift: bool, vk: u16) -> Result<Self> {
        let mut modifiers = 0;
        for (enabled, flag) in [(ctrl, MOD_CONTROL), (alt, MOD_ALT), (shift, MOD_SHIFT)] {
            if enabled {
                modifiers |= flag;
            }
        }
        Self::from_code((u32::from(vk) << 16) | modifiers)
    }

    pub fn from_code(code: u32) -> Result<Self> {
        let vk = (code >> 16) as u16;
        let modifiers = code & 0xffff;
        ensure!(
            modifiers & !(MOD_CONTROL | MOD_ALT | MOD_SHIFT) == 0
                && match vk {
                    VK_RCONTROL => modifiers == 0,
                    VK_F1..=VK_F24 => true,
                    VK_A..=VK_Z | VK_0..=VK_9 => modifiers & (MOD_CONTROL | MOD_ALT) != 0,
                    _ => false,
                },
            "Use Ctrl direito, F1 a F24 ou combine Ctrl ou Alt com uma letra ou número."
        );
        Ok(Self { vk, modifiers })
    }

    pub fn code(self) -> u32 {
        (u32::from(self.vk) << 16) | self.modifiers
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (flag, label) in [
            (MOD_CONTROL, "Ctrl+"),
            (MOD_ALT, "Alt+"),
            (MOD_SHIFT, "Shift+"),
        ] {
            if self.modifiers & flag != 0 {
                f.write_str(label)?;
            }
        }
        match self.vk {
            VK_RCONTROL => f.write_str("Ctrl direito"),
            VK_F1..=VK_F24 => write!(f, "F{}", self.vk - VK_F1 + 1),
            vk => write!(f, "{}", char::from(vk as u8)),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Event {
    Press(bool),
    Recorded(Shortcut),
}

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Ready,
    Down,
    WaitForRelease,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) active: Option<Shortcut>,
    pub(super) id: i32,
    paused: bool,
    phase: Phase,
}

impl State {
    fn rearm(&self, held: bool) -> Result<Phase> {
        ensure!(
            self.phase != Phase::Down,
            "Solte o atalho atual antes de configurá-lo."
        );
        Ok(if held {
            Phase::WaitForRelease
        } else {
            Phase::Ready
        })
    }

    pub(super) fn suspend(&mut self, paused: bool, held: bool) -> Result<()> {
        self.phase = self.rearm(held)?;
        self.paused = paused;
        Ok(())
    }

    pub(super) fn change(
        &mut self,
        next: Shortcut,
        held: bool,
        register: impl Fn(i32, Shortcut) -> bool,
        unregister: impl Fn(i32) -> bool,
    ) -> Result<()> {
        let phase = self.rearm(held)?;
        if self.active != Some(next) {
            // Reserve o novo antes de liberar o antigo. IDs diferentes descartam mensagens atrasadas.
            let id = self.id % 2 + 1;
            let polled = next.vk == VK_RCONTROL;
            ensure!(
                polled || register(id, next),
                "{next} indisponível. Escolha outro atalho."
            );
            if self.active.is_some_and(|key| key.vk != VK_RCONTROL) && !unregister(self.id) {
                if !polled {
                    unregister(id);
                }
                anyhow::bail!("Não consegui liberar o atalho anterior.");
            }
            self.active = Some(next);
            self.id = id;
        }
        self.phase = phase;
        Ok(())
    }

    pub(super) fn matches(&self, msg: &MSG) -> bool {
        msg.message == WM_HOTKEY
            && msg.wParam == self.id as usize
            && self.active.is_some_and(|key| {
                key.vk != VK_RCONTROL && msg.lParam as u32 & !MOD_NOREPEAT == key.code()
            })
    }

    pub(super) fn needs_poll(&self) -> bool {
        self.phase != Phase::Ready || self.active.is_some_and(|key| key.vk == VK_RCONTROL)
    }

    pub(super) fn sample(&mut self, signal: bool, held: bool) -> Option<Event> {
        let key = self.active?;
        match self.phase {
            Phase::Ready if signal || (key.vk == VK_RCONTROL && held) => {
                if self.paused {
                    self.phase = Phase::WaitForRelease;
                    Some(Event::Recorded(key))
                } else {
                    self.phase = Phase::Down;
                    Some(Event::Press(true))
                }
            }
            Phase::Down if !held => {
                self.phase = Phase::Ready;
                Some(Event::Press(false))
            }
            Phase::WaitForRelease if !held => {
                self.phase = Phase::Ready;
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_shortcuts_round_trip_and_have_readable_labels() {
        for vk in VK_F1..=VK_F24 {
            let key = Shortcut::new(false, false, false, vk).unwrap();
            assert_eq!(key.to_string(), format!("F{}", vk - VK_F1 + 1));
            assert_eq!(Shortcut::from_code(key.code()).unwrap(), key);
        }
        for (key, label) in [
            (Shortcut::default(), "Ctrl+Alt+F9"),
            (
                Shortcut::new(false, false, false, VK_RCONTROL).unwrap(),
                "Ctrl direito",
            ),
            (
                Shortcut::new(true, false, true, VK_0).unwrap(),
                "Ctrl+Shift+0",
            ),
            (Shortcut::new(false, true, false, VK_Z).unwrap(), "Alt+Z"),
        ] {
            assert_eq!(key.to_string(), label);
            assert_eq!(Shortcut::from_code(key.code()).unwrap(), key);
        }
    }

    #[test]
    fn reject_bare_text_keys_invalid_modifiers_and_corrupt_preferences() {
        for vk in [VK_A, VK_9, VK_RETURN, VK_LCONTROL, 0, 0xffff] {
            assert!(Shortcut::new(false, false, false, vk).is_err());
        }
        assert!(Shortcut::new(false, false, true, VK_A).is_err());
        assert!(Shortcut::new(true, false, false, VK_RCONTROL).is_err());
        for extra in [MOD_NOREPEAT, MOD_WIN, 0x10, 0x8000] {
            assert!(Shortcut::from_code(Shortcut::default().code() | extra).is_err());
        }
    }

    fn registered(key: Shortcut, held: bool) -> State {
        let mut state = State::default();
        state.change(key, held, |_, _| true, |_| panic!()).unwrap();
        state
    }

    #[test]
    fn conflict_keeps_previous_registration_and_ignores_stale_events() {
        let old = Shortcut::default();
        let new = Shortcut::new(false, false, false, VK_F4).unwrap();
        let mut state = registered(old, false);
        let mut message = MSG {
            message: WM_HOTKEY,
            wParam: state.id as usize,
            lParam: old.code() as isize,
            ..Default::default()
        };
        assert!(state.matches(&message));
        message.lParam ^= MOD_ALT as isize;
        assert!(!state.matches(&message));
        message.lParam ^= MOD_ALT as isize;
        message.wParam += 1;
        assert!(!state.matches(&message));
        message.wParam -= 1;
        message.message = WM_QUIT;
        assert!(!state.matches(&message));
        message.message = WM_HOTKEY;

        assert!(
            state
                .change(new, false, |_, _| false, |_| panic!())
                .is_err()
        );
        assert!(state.matches(&message));
        state
            .change(
                new,
                false,
                |id, _| id != message.wParam as i32,
                |id| id == message.wParam as i32,
            )
            .unwrap();
        assert!(!state.matches(&message));
        assert_eq!(state.active, Some(new));
    }

    #[test]
    fn registered_shortcut_emits_one_press_and_one_release_per_cycle() {
        let mut state = registered(Shortcut::default(), false);
        assert_eq!(state.sample(false, true), None);
        assert_eq!(state.sample(true, true), Some(Event::Press(true)));
        assert_eq!(state.sample(true, true), None);
        assert_eq!(state.sample(false, true), None);
        assert_eq!(state.sample(false, false), Some(Event::Press(false)));
        assert_eq!(state.sample(false, false), None);
        assert_eq!(state.sample(true, false), Some(Event::Press(true)));
        assert_eq!(state.sample(false, false), Some(Event::Press(false)));
    }

    #[test]
    fn right_control_waits_for_release_after_change_or_resume() {
        let key = Shortcut::new(false, false, false, VK_RCONTROL).unwrap();
        let mut state = registered(key, true);
        assert_eq!(state.sample(false, true), None);
        assert_eq!(state.sample(false, false), None);
        assert_eq!(state.sample(false, true), Some(Event::Press(true)));
        assert_eq!(state.sample(false, true), None);
        assert_eq!(state.sample(false, false), Some(Event::Press(false)));
        state.suspend(true, false).unwrap();
        assert_eq!(state.sample(false, true), Some(Event::Recorded(key)));
        state.suspend(false, true).unwrap();
        assert_eq!(state.sample(false, true), None);
        assert_eq!(state.sample(false, false), None);
        assert_eq!(state.sample(false, true), Some(Event::Press(true)));
    }

    #[test]
    fn suspension_records_the_registered_key_without_starting_dictation() {
        let key = Shortcut::default();
        let mut state = registered(key, false);
        state.suspend(true, false).unwrap();
        assert_eq!(state.sample(true, true), Some(Event::Recorded(key)));
        assert_eq!(state.sample(true, true), None);
        assert_eq!(state.sample(false, false), None);
        state.suspend(false, false).unwrap();
        assert_eq!(state.sample(true, true), Some(Event::Press(true)));
    }

    #[test]
    fn startup_conflict_disables_only_the_shortcut_until_a_successful_change() {
        let mut state = State::default();
        let key = Shortcut::default();
        assert!(
            state
                .change(key, false, |_, _| false, |_| panic!())
                .is_err()
        );
        assert!(!state.needs_poll());
        assert_eq!(state.sample(true, true), None);
        state.change(key, true, |_, _| true, |_| panic!()).unwrap();
        assert!(state.needs_poll());
        assert_eq!(state.sample(true, true), None);
        assert_eq!(state.sample(false, false), None);
        assert!(!state.needs_poll());
        assert_eq!(state.sample(true, true), Some(Event::Press(true)));
        assert!(state.suspend(true, true).is_err());
        assert_eq!(state.sample(false, false), Some(Event::Press(false)));
    }
}
