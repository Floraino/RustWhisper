use super::Provider;
use anyhow::{Result, anyhow, ensure};
use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
use windows_sys::Win32::Security::Credentials::*;
use zeroize::{Zeroize, Zeroizing};

const UNAVAILABLE: &str = "Não foi possível acessar o cofre do Windows.";
const INVALID: &str = "Chave inválida. Confira a chave do serviço escolhido.";

pub(super) fn target(provider: Provider) -> String {
    #[cfg(not(test))]
    let root = "RustWhisper";
    #[cfg(test)]
    let root = {
        use std::sync::LazyLock;
        use std::time::SystemTime;
        static RUN: LazyLock<SystemTime> = LazyLock::new(SystemTime::now);
        format!("RustWhisperTest/{}/{:?}", std::process::id(), *RUN)
    };
    format!("{root}/{}", provider.name())
}

fn wide(provider: Provider) -> Vec<u16> {
    target(provider).encode_utf16().chain([0]).collect()
}

fn validate(key: &str) -> Result<()> {
    ensure!(
        (1..=CRED_MAX_CREDENTIAL_BLOB_SIZE as usize).contains(&key.len())
            && key
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-._~+/=".contains(&c)),
        INVALID
    );
    Ok(())
}

pub(super) fn write(provider: Provider, key: &str) -> Result<()> {
    validate(key)?;
    let mut name = wide(provider);
    let record = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: name.as_mut_ptr(),
        CredentialBlobSize: key.len() as u32,
        CredentialBlob: key.as_ptr().cast_mut(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // CredWriteW só lê a chave e o nome durante a chamada.
    ensure!(unsafe { CredWriteW(&record, 0) } != 0, UNAVAILABLE);
    Ok(())
}

pub(super) fn read(provider: Provider) -> Result<Option<Zeroizing<String>>> {
    let name = wide(provider);
    let mut record = std::ptr::null_mut();
    if unsafe { CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut record) } == 0 {
        ensure!(unsafe { GetLastError() } == ERROR_NOT_FOUND, UNAVAILABLE);
        return Ok(None);
    }
    // O bloco devolvido pelo Windows inclui a chave e precisa ser liberado mesmo em caso de erro.
    let key = unsafe {
        let data = (*record).CredentialBlob;
        let len = (*record).CredentialBlobSize;
        let key = if data.is_null() || len == 0 || len > CRED_MAX_CREDENTIAL_BLOB_SIZE {
            Err(anyhow!(INVALID))
        } else {
            let bytes = std::slice::from_raw_parts_mut(data, len as usize);
            let decoded = std::str::from_utf8(bytes)
                .map(|s| Zeroizing::new(s.to_owned()))
                .map_err(|_| anyhow!(INVALID));
            bytes.zeroize();
            decoded
        };
        CredFree(record.cast());
        key?
    };
    validate(&key)?;
    Ok(Some(key))
}

pub(super) fn clear(provider: Provider) -> Result<()> {
    let name = wide(provider);
    ensure!(
        unsafe {
            CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) != 0
                || GetLastError() == ERROR_NOT_FOUND
        },
        UNAVAILABLE
    );
    Ok(())
}
