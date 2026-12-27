#[path = "macos/shortcut.rs"]
mod shortcut;
#[cfg(test)]
#[path = "macos/tests.rs"]
mod tests;

use anyhow::{Result, ensure};
pub use shortcut::Shortcut;
use shortcut::State;
use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char};
use std::rc::Rc;

unsafe extern "C" {
    fn rw_keys_open(callback: extern "C" fn(u32, bool)) -> bool;
    fn rw_keys_close();
    fn rw_keys_registered(code: u32) -> bool;
    fn rw_keys_bind(code: u32, physical: u16) -> bool;
    fn rw_input_focus(lines: *mut bool) -> u64;
    fn rw_input_current(target: u64) -> bool;
    fn rw_input_write(target: u64, text: *const c_char) -> bool;
    fn rw_input_enter(target: u64) -> bool;
    fn rw_input_launch();
    fn rw_input_reopen();
    fn rw_input_at_login() -> bool;
    fn rw_input_startup(change: i32) -> i32;
    fn rw_front_program(name: *mut c_char, size: usize) -> i32;
    fn rw_front_title(pid: i32, title: *mut c_char, size: usize);
}

/// Destino do ditado para escolher o tom. O título não sai desta consulta.
pub fn front_app() -> Option<usize> {
    let text = |read: &dyn Fn(*mut c_char, usize)| {
        let mut bytes = [0u8; 4096];
        read(bytes.as_mut_ptr().cast(), bytes.len());
        CStr::from_bytes_until_nul(&bytes)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let pid = std::cell::Cell::new(0);
    let program = text(&|name, size| pid.set(unsafe { rw_front_program(name, size) }));
    crate::tone::find(&program, || {
        text(&|title, size| unsafe { rw_front_title(pid.get(), title, size) })
    })
}

/// O Modo Dev ainda não reconhece programas no Mac.
pub fn running() -> Vec<(String, String)> {
    vec![]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target(u64);

impl Target {
    fn focused() -> (Option<Self>, bool) {
        let mut lines = false;
        let id = unsafe { rw_input_focus(&mut lines) };
        ((id != 0).then_some(Self(id)), lines)
    }

    pub fn capture() -> Option<Self> {
        Self::focused().0
    }

    pub fn is_current(&self) -> bool {
        unsafe { rw_input_current(self.0) }
    }

    pub fn is_reachable(&self) -> bool {
        self.is_current()
    }

    /// O Modo Dev ainda não reconhece programas no Mac.
    pub fn program(&self) -> Option<(String, String)> {
        None
    }

    pub fn icon(&self) -> Option<crate::float_types::Icon> {
        None
    }

    pub fn supports_lines(&self) -> bool {
        Self::focused() == (Some(*self), true)
    }

    pub fn insert(&self, text: &str, send_enter: bool) -> Result<()> {
        self.deliver(
            text,
            send_enter,
            Self::focused,
            |s| unsafe { rw_input_write(self.0, s.as_ptr()) },
            || unsafe { rw_input_enter(self.0) },
        )
    }

    fn deliver(
        &self,
        text: &str,
        send_enter: bool,
        focused: impl Fn() -> (Option<Self>, bool),
        write: impl FnOnce(&CStr) -> bool,
        enter: impl FnOnce() -> bool,
    ) -> Result<()> {
        let (current, lines) = focused();
        ensure!(
            current == Some(*self),
            "O foco mudou. Use Copiar no histórico."
        );
        ensure!(
            !text.trim().is_empty()
                && !text.chars().any(|c| {
                    matches!(c, '\u{2028}' | '\u{2029}')
                        || c.is_control() && !(lines && matches!(c, '\r' | '\n' | '\t'))
                }),
            "Texto incompatível com este campo. Use Copiar no histórico."
        );
        let text = CString::new(text.replace("\r\n", "\n").replace('\r', "\n"))?;
        ensure!(
            write(&text),
            "Não consegui confirmar a inserção. Confira o campo antes de copiar do histórico."
        );
        if send_enter {
            ensure!(
                focused().0 == Some(*self) && enter(),
                "Texto inserido. O Enter foi cancelado."
            );
        }
        Ok(())
    }
}

type Callback = Rc<dyn Fn(Option<Shortcut>, bool)>;
thread_local! {
    // O AppKit entrega os eventos na thread principal. A ponte não guarda ponteiros para objetos Rust.
    static LISTENER: RefCell<Option<Callback>> = const { RefCell::new(None) };
}

extern "C" fn event(code: u32, down: bool) {
    let key = match code {
        0 => None,
        code => match Shortcut::from_code(code) {
            Ok(key) => Some(key),
            Err(_) => return,
        },
    };
    if let Some(callback) = LISTENER.with(|s| s.borrow().clone()) {
        callback(key, down);
    }
}

#[must_use]
pub struct Hotkey(Rc<RefCell<State>>);

impl Hotkey {
    pub fn is_registered(&self) -> bool {
        unsafe { rw_keys_registered(self.0.borrow().active.code()) }
    }

    pub fn change(&self, shortcut: Shortcut) -> Result<()> {
        self.0.borrow_mut().bind(shortcut, |key| unsafe {
            rw_keys_bind(key.code(), key.physical())
        })
    }

    pub fn suspend(&self, paused: bool) -> Result<()> {
        self.0.borrow_mut().pause(paused)
    }

    pub fn recorded(&self) -> Option<Shortcut> {
        self.0.borrow_mut().recorded.take()
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        LISTENER.with(|s| s.take());
        unsafe { rw_keys_close() };
    }
}

pub fn listen(
    shortcut: Shortcut,
    on_press: impl Fn(bool, Option<Target>) + Send + 'static,
    hold: impl Fn() -> bool + 'static,
    interrupted: impl Fn() + 'static,
) -> Result<Hotkey> {
    ensure!(
        unsafe { rw_keys_open(event) },
        "Não consegui iniciar o serviço de atalhos."
    );
    let state = Rc::new(RefCell::new(State::default()));
    state.borrow_mut().active = shortcut;
    let listener = Hotkey(state.clone());
    LISTENER.with(|slot| {
        slot.replace(Some(Rc::new(move |key, down| {
            let Some(key) = key else {
                if state.borrow_mut().interrupt() {
                    interrupted();
                }
                return;
            };
            let edge = state.borrow_mut().edge(key, down, hold());
            if let Some(pressed) = edge {
                on_press(pressed, if pressed { Target::capture() } else { None });
            }
        })))
    });
    // Um conflito na inicialização precisa deixar o usuário trocar a tecla nas preferências.
    let _ = listener.change(shortcut);
    Ok(listener)
}

pub mod instance {
    use anyhow::Result;
    use std::fs::{File, TryLockError};
    use std::path::Path;

    pub(super) fn lock(path: &Path) -> Result<Option<File>> {
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }

    pub fn acquire(tray: bool) -> Result<Option<File>> {
        let root = crate::engine::data_dir()?;
        std::fs::create_dir_all(&root)?;
        let handle = lock(&root.join("app.lock"))?;
        if handle.is_some() {
            unsafe { super::rw_input_launch() }
        } else if !tray {
            unsafe { super::rw_input_reopen() }
        }
        Ok(handle)
    }
}

pub mod startup {
    use anyhow::{Result, bail, ensure};

    pub fn at_login() -> bool {
        unsafe { super::rw_input_at_login() }
    }

    fn status(change: i32) -> Result<bool> {
        match unsafe { super::rw_input_startup(change) } {
            0 => Ok(false),
            1 => Ok(true),
            2 => bail!("Autorize o RustWhisper nos Itens de Início do Mac."),
            _ => bail!("Não consegui acessar os Itens de Início do Mac."),
        }
    }

    pub fn enabled() -> Result<bool> {
        status(-1)
    }

    pub fn set(enabled: bool) -> Result<()> {
        ensure!(
            status(i32::from(enabled))? == enabled,
            "Confira os Itens de Início do Mac."
        );
        Ok(())
    }
}
