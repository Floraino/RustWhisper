use anyhow::{Result, ensure};
use std::fmt;

// Códigos do arquivo da fase 13. Os índices físicos vêm de Events.h (kVK_ANSI_*).
const GLOBE: u16 = 0xa3;
const F1: u16 = 0x70;
const FUNCTION: [u16; 20] = [
    122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80, 90,
];
const DIGIT: [u16; 10] = [29, 18, 19, 20, 21, 23, 22, 26, 28, 25];
const LETTER: [u16; 26] = [
    0, 11, 8, 2, 14, 3, 5, 4, 34, 38, 40, 37, 46, 45, 31, 35, 12, 15, 1, 17, 32, 9, 13, 7, 16, 6,
];
const INVALID: &str = "Use Globo/Fn, F1 a F20 ou combine Ctrl ou Option com uma letra ou número.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut(u32);

impl Default for Shortcut {
    fn default() -> Self {
        Self(u32::from(GLOBE) << 16)
    }
}

impl Shortcut {
    pub fn new(ctrl: bool, alt: bool, shift: bool, vk: u16) -> Result<Self> {
        ensure!(!(0x84..=0x87).contains(&vk), INVALID);
        Self::from_code(
            u32::from(vk) << 16 | u32::from(shift) << 2 | u32::from(ctrl) << 1 | u32::from(alt),
        )
    }

    pub fn from_code(code: u32) -> Result<Self> {
        let vk = (code >> 16) as u16;
        let modifiers = code & 0xffff;
        ensure!(
            modifiers <= 7
                && match vk {
                    GLOBE => modifiers == 0,
                    F1..=0x87 => true,
                    0x30..=0x39 | 0x41..=0x5a => modifiers & 3 != 0,
                    _ => false,
                },
            INVALID
        );
        Ok(if (0x84..=0x87).contains(&vk) {
            Self::default()
        } else {
            Self(code)
        })
    }

    pub fn code(self) -> u32 {
        self.0
    }

    fn vk(self) -> u16 {
        (self.0 >> 16) as u16
    }

    pub(super) fn physical(self) -> u16 {
        match self.vk() {
            GLOBE => 63,
            vk @ 0x30..=0x39 => DIGIT[(vk - 0x30) as usize],
            vk @ 0x41..=0x5a => LETTER[(vk - 0x41) as usize],
            vk => FUNCTION[(vk - F1) as usize],
        }
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (flag, label) in [(2, "Ctrl+"), (1, "Option+"), (4, "Shift+")] {
            if self.0 & flag != 0 {
                f.write_str(label)?;
            }
        }
        match self.vk() {
            GLOBE => f.write_str("Globo/Fn"),
            vk @ F1..=0x83 => write!(f, "F{}", vk - F1 + 1),
            vk => write!(f, "{}", char::from(vk as u8)),
        }
    }
}

#[derive(Clone, Copy)]
enum Release {
    Finish,
    Toggle,
    Ignore,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) active: Shortcut,
    pub(super) recorded: Option<Shortcut>,
    pressed: Option<(Shortcut, Release)>,
    paused: bool,
}

impl State {
    fn rearm(&self) -> Result<()> {
        ensure!(
            matches!(self.pressed, None | Some((_, Release::Ignore))),
            "Solte o atalho antes de configurá-lo."
        );
        Ok(())
    }

    pub(super) fn pause(&mut self, paused: bool) -> Result<()> {
        self.rearm()?;
        self.recorded = None;
        self.paused = paused;
        Ok(())
    }

    pub(super) fn bind(
        &mut self,
        next: Shortcut,
        register: impl FnOnce(Shortcut) -> bool,
    ) -> Result<()> {
        self.rearm()?;
        ensure!(
            register(next),
            "{next} indisponível. Confira a permissão de Acessibilidade ou escolha outro atalho."
        );
        self.active = next;
        self.pressed = self.pressed.filter(|&(key, _)| key == next);
        Ok(())
    }

    pub(super) fn interrupt(&mut self) -> bool {
        let Some((key, release)) = self.pressed else {
            return false;
        };
        if key != Shortcut::default() {
            return false;
        }
        // Só uma pressão já enviada ao controlador pode cancelar um ditado em andamento.
        self.pressed = Some((key, Release::Ignore));
        matches!(release, Release::Finish)
    }

    pub(super) fn edge(&mut self, key: Shortcut, down: bool, hold: bool) -> Option<bool> {
        if !down {
            let (held, release) = self.pressed?;
            if held != key {
                return None;
            }
            self.pressed = None;
            return match release {
                Release::Finish => Some(false),
                Release::Toggle => (!hold).then_some(true),
                Release::Ignore => None,
            };
        }
        if self.pressed.is_some()
            || (key != self.active && !(self.paused && key == Shortcut::default()))
        {
            return None;
        }
        if self.paused {
            self.pressed = Some((key, Release::Ignore));
            self.recorded = Some(key);
            None
        } else if !hold && key == Shortcut::default() {
            self.pressed = Some((key, Release::Toggle));
            None
        } else {
            self.pressed = Some((key, Release::Finish));
            Some(true)
        }
    }
}
