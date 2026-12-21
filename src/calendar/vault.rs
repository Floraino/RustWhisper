use super::{Feed, INVALID};
use anyhow::{Result, anyhow, ensure};
use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, GetLastError};
use windows_sys::Win32::Security::Credentials::*;
use zeroize::{Zeroize, Zeroizing};

const UNAVAILABLE: &str = "Não foi possível acessar o cofre do Windows.";

pub(super) fn target(feed: Feed) -> String {
    #[cfg(not(test))]
    let root = "RustWhisper";
    #[cfg(test)]
    let root = {
        use std::sync::LazyLock;
        use std::time::SystemTime;
        static RUN: LazyLock<SystemTime> = LazyLock::new(SystemTime::now);
        format!("RustWhisperTest/{}/{:?}", std::process::id(), *RUN)
    };
    format!("{root}/Calendar/{feed:?}")
}

fn wide(feed: Feed) -> Vec<u16> {
    target(feed).encode_utf16().chain([0]).collect()
}

pub(super) fn write(feed: Feed, link: &str) -> Result<()> {
    feed.validate(link)?;
    let mut name = wide(feed);
    let record = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: name.as_mut_ptr(),
        CredentialBlobSize: link.len() as u32,
        CredentialBlob: link.as_ptr().cast_mut(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // CredWriteW só lê o link e o nome durante a chamada.
    ensure!(unsafe { CredWriteW(&record, 0) } != 0, UNAVAILABLE);
    Ok(())
}

pub(super) fn read(feed: Feed) -> Result<Option<Zeroizing<String>>> {
    let name = wide(feed);
    let mut record = std::ptr::null_mut();
    if unsafe { CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut record) } == 0 {
        ensure!(unsafe { GetLastError() } == ERROR_NOT_FOUND, UNAVAILABLE);
        return Ok(None);
    }
    // O bloco devolvido pelo Windows inclui o link e precisa ser liberado mesmo em caso de erro.
    let link = unsafe {
        let data = (*record).CredentialBlob;
        let len = (*record).CredentialBlobSize;
        let link = if data.is_null() || len == 0 || len > CRED_MAX_CREDENTIAL_BLOB_SIZE {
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
        link?
    };
    feed.validate(&link)?;
    Ok(Some(link))
}

pub(super) fn clear(feed: Feed) -> Result<()> {
    let name = wide(feed);
    ensure!(
        unsafe {
            CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) != 0
                || GetLastError() == ERROR_NOT_FOUND
        },
        UNAVAILABLE
    );
    Ok(())
}
