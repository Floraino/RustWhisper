use anyhow::{Context, Result, ensure};
use std::{os::windows::ffi::OsStrExt, path::Path, ptr::null_mut};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
        System::Registry::{
            HKEY_CURRENT_USER, REG_SZ, RRF_NOEXPAND, RRF_RT_REG_SZ, RegDeleteKeyValueW,
            RegGetValueW, RegSetKeyValueW,
        },
    },
    core::{PCWSTR, w},
};

const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APP: PCWSTR = w!("RustWhisper");
const LIMIT: usize = 260;

fn command(exe: &Path) -> Result<Vec<u16>> {
    let path = exe.as_os_str().encode_wide();
    ensure!(
        exe.is_absolute() && !path.clone().any(|c| c < 32 || c == 34),
        "Caminho inválido para iniciar com o Windows."
    );
    let cmd = std::iter::once(34)
        .chain(path)
        .chain("\" --tray\0".encode_utf16())
        .collect::<Vec<_>>();
    ensure!(
        cmd.len() <= LIMIT,
        "Caminho longo demais para iniciar com o Windows."
    );
    Ok(cmd)
}

fn checked(result: u32) -> Result<()> {
    if result != ERROR_SUCCESS {
        return Err(std::io::Error::from_raw_os_error(result as i32))
            .context("Não consegui acessar o início com o Windows.");
    }
    Ok(())
}

fn registered(result: u32, data: &[u16], bytes: u32, expected: &[u16]) -> Result<bool> {
    if result == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    checked(result)?;
    // Comparar o comando completo impede remover ou sobrescrever outra instalação.
    ensure!(
        bytes as usize == size_of_val(expected) && data.starts_with(expected),
        "Outra instalação usa a entrada de inicialização do RustWhisper."
    );
    Ok(true)
}

fn read(expected: &[u16]) -> Result<bool> {
    let mut data = [0u16; LIMIT];
    let mut bytes = size_of_val(&data) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            APP,
            RRF_RT_REG_SZ | RRF_NOEXPAND,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    registered(status, &data, bytes, expected)
}

pub fn enabled() -> Result<bool> {
    read(&command(&std::env::current_exe()?)?)
}

pub fn set(enabled: bool) -> Result<()> {
    let cmd = command(&std::env::current_exe()?)?;
    if enabled == read(&cmd)? {
        return Ok(());
    }
    let status = unsafe {
        if enabled {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                APP,
                REG_SZ,
                cmd.as_ptr().cast(),
                size_of_val(cmd.as_slice()) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, APP)
        }
    };
    checked(status)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_MORE_DATA};

    #[test]
    fn only_quotes_the_absolute_executable_then_adds_the_tray_flag() {
        let cmd = command(Path::new(r"C:\Aplicativos\Voz 👂\Ditado ágil.exe")).unwrap();
        let expected = "\"C:\\Aplicativos\\Voz 👂\\Ditado ágil.exe\" --tray\0";
        assert_eq!(cmd, expected.encode_utf16().collect::<Vec<_>>());
        for path in [
            "app.exe",
            "C:\\app.exe\" --extra",
            "C:\\nul\0.exe",
            "C:\\x\n.exe",
        ] {
            assert!(command(Path::new(path)).is_err());
        }
        assert!(command(Path::new(&format!("C:\\{}.exe", "x".repeat(260)))).is_err());
    }

    #[test]
    fn missing_entry_is_off_but_access_errors_never_mean_off() {
        assert!(!registered(ERROR_FILE_NOT_FOUND, &[], 0, &[42, 0]).unwrap());
        assert!(registered(ERROR_ACCESS_DENIED, &[], 0, &[42, 0]).is_err());
        assert!(registered(ERROR_MORE_DATA, &[], 0, &[42, 0]).is_err());
        assert!(checked(ERROR_ACCESS_DENIED).is_err());
    }

    #[test]
    fn only_accepts_our_complete_command() {
        let cmd = [42, 0];
        assert!(registered(ERROR_SUCCESS, &cmd, 4, &cmd).unwrap());
        for (data, n) in [
            (&[43, 0][..], 4),
            (&[42, 0, 7], 6),
            (&cmd, 3),
            (&cmd, 2),
            (&cmd, 8),
        ] {
            assert!(registered(ERROR_SUCCESS, data, n, &cmd).is_err());
        }
    }
}
