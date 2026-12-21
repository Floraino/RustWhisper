use super::*;
use std::ffi::c_void;

// Um tap sem permissão também pode entregar pacotes de zeros.
pub(super) fn started(status: i32) -> Result<()> {
    match status {
        1 => Ok(()),
        -1 => bail!(
            "Confira a permissão de gravação de áudio do sistema em Privacidade e Segurança no Mac e tente de novo."
        ),
        _ => bail!("Não consegui iniciar a captura de áudio do Mac. Confira a saída de áudio."),
    }
}

pub(super) unsafe extern "C" fn receive(ctx: *const c_void, samples: *const f32, count: usize) {
    // Tap mantém a fila viva até a saída do último callback. O bloco nativo
    // valida o formato e empresta as amostras apenas nesta chamada.
    let buffer = unsafe { &*ctx.cast::<Mutex<Buffer>>() };
    if let Ok(mut audio) = buffer.lock() {
        if samples.is_null() || !samples.is_aligned() || count > 1_048_576 {
            audio.fail();
        } else {
            audio.push(unsafe { std::slice::from_raw_parts(samples, count) });
        }
    }
}

#[cfg(target_os = "macos")]
pub(super) use native::Tap;
#[cfg(target_os = "macos")]
pub use native::authorize_microphone;

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use std::cell::Cell;
    use std::ffi::{CString, c_char};
    use std::ptr::NonNull;

    unsafe extern "C" {
        fn rw_mic_authorize() -> bool;
        fn rw_tap_open(
            output: *const c_char,
            default_output: bool,
            rate: *mut u32,
            channels: *mut u32,
        ) -> *mut c_void;
        fn rw_tap_start(
            tap: *mut c_void,
            ctx: *const c_void,
            receive: unsafe extern "C" fn(*const c_void, *const f32, usize),
        ) -> i32;
        fn rw_tap_valid(tap: *mut c_void) -> bool;
        fn rw_tap_close(tap: *mut c_void);
    }

    pub fn authorize_microphone() -> Result<()> {
        ensure!(
            unsafe { rw_mic_authorize() },
            "Autorize o microfone em Privacidade e Segurança no Mac e tente novamente."
        );
        Ok(())
    }

    pub(crate) struct Tap {
        handle: NonNull<c_void>,
        last_check: Cell<Instant>,
    }

    impl Tap {
        pub(crate) fn open(device: &Device, default_output: bool) -> Result<Feed> {
            let name = CString::new(device.name()?)?;
            let (mut rate, mut channels) = (0, 0);
            let handle = NonNull::new(unsafe {
                rw_tap_open(name.as_ptr(), default_output, &mut rate, &mut channels)
            }).context("Não consegui abrir a saída do Mac. Confira o dispositivo e a permissão para gravar áudio do sistema.")?;
            let tap = Self {
                handle,
                last_check: Cell::new(Instant::now()),
            };
            ensure!(
                (8_000..=384_000).contains(&rate) && (1..=32).contains(&channels),
                "O formato da saída de áudio é incompatível."
            );
            let buffer = Arc::new(Mutex::new(Buffer::new(
                rate as usize,
                channels as usize,
                true,
            )));
            let result =
                unsafe { rw_tap_start(handle.as_ptr(), Arc::as_ptr(&buffer).cast(), receive) };
            // Fechar o tap antes de liberar a fila, inclusive se a permissão falhar.
            let feed = Feed {
                _stream: Source::Tap(tap),
                buffer,
            };
            started(result)?;
            Ok(feed)
        }

        pub(crate) fn check(&self) -> Result<()> {
            if self.last_check.get().elapsed() >= Duration::from_secs(1) {
                ensure!(
                    unsafe { rw_tap_valid(self.handle.as_ptr()) },
                    "A saída de áudio do Mac mudou ou foi desconectada."
                );
                self.last_check.set(Instant::now());
            }
            Ok(())
        }
    }

    impl Drop for Tap {
        fn drop(&mut self) {
            unsafe { rw_tap_close(self.handle.as_ptr()) };
        }
    }
}
