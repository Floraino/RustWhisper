use anyhow::{Result, anyhow, ensure};
use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
use windows_sys::Win32::Security::Credentials::*;
use zeroize::{Zeroize, Zeroizing};

const UNAVAILABLE: &str = "Não foi possível acessar o cofre do Windows.";
fn wide(name: &str) -> Vec<u16> {
    name.encode_utf16().chain([0]).collect()
}

pub(crate) fn write(name: &str, key: &str) -> Result<()> {
    let mut name = wide(name);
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

pub(crate) fn read(name: &str) -> Result<Option<Zeroizing<String>>> {
    let name = wide(name);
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
            Err(anyhow!(UNAVAILABLE))
        } else {
            let bytes = std::slice::from_raw_parts_mut(data, len as usize);
            let decoded = std::str::from_utf8(bytes)
                .map(|s| Zeroizing::new(s.to_owned()))
                .map_err(|_| anyhow!(UNAVAILABLE));
            bytes.zeroize();
            decoded
        };
        CredFree(record.cast());
        key?
    };
    Ok(Some(key))
}

pub(crate) fn clear(name: &str) -> Result<()> {
    let name = wide(name);
    ensure!(
        unsafe {
            CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) != 0
                || GetLastError() == ERROR_NOT_FOUND
        },
        UNAVAILABLE
    );
    Ok(())
}
