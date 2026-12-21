use anyhow::{Result, ensure};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
    System::Threading::{CreateEventW, SetEvent},
};

// O sinal permanece pendente se a abertura manual chegar antes da criação da bolinha.
pub(crate) fn open_event() -> Result<(OwnedHandle, bool)> {
    #[cfg(not(test))]
    let name = "Local\\RustWhisper.Open";
    #[cfg(test)]
    let name = format!("Local\\RustWhisper.Test.Open.{}", std::process::id());
    let wide: Vec<_> = name.encode_utf16().chain([0]).collect();
    let raw = unsafe { CreateEventW(std::ptr::null(), 0, 0, wide.as_ptr()) };
    let exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    ensure!(
        !raw.is_null(),
        "Não consegui verificar se o RustWhisper já está aberto."
    );
    Ok((unsafe { OwnedHandle::from_raw_handle(raw) }, exists))
}

pub fn acquire(tray: bool) -> Result<Option<OwnedHandle>> {
    let (event, exists) = open_event()?;
    if !exists {
        return Ok(Some(event));
    }
    if !tray {
        ensure!(
            unsafe { SetEvent(event.as_raw_handle()) } != 0,
            "Não consegui reabrir o painel."
        );
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
        System::Threading::WaitForSingleObject,
    };

    #[test]
    fn only_manual_relaunch_requests_open_and_last_close_allows_restart() {
        let first = acquire(true).unwrap().unwrap();
        let poll = || unsafe { WaitForSingleObject(first.as_raw_handle(), 0) };
        assert!(acquire(true).unwrap().is_none());
        assert_eq!(poll(), WAIT_TIMEOUT);
        assert!(acquire(false).unwrap().is_none());
        assert_eq!(poll(), WAIT_OBJECT_0);
        assert_eq!(poll(), WAIT_TIMEOUT);
        drop(first);
        assert!(acquire(false).unwrap().is_some());
    }
}
