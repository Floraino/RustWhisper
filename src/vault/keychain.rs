use anyhow::{Result, anyhow, ensure};
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};
use zeroize::Zeroizing;

const SERVICE: &str = "app.rustwhisper.local";
const NOT_FOUND: i32 = -25300; // errSecItemNotFound
const UNAVAILABLE: &str = "Não consegui acessar as Chaves do Mac.";

pub(crate) fn write(name: &str, value: &str) -> Result<()> {
    set_generic_password(SERVICE, name, value.as_bytes()).map_err(|_| anyhow!(UNAVAILABLE))
}

pub(crate) fn read(name: &str) -> Result<Option<Zeroizing<String>>> {
    let bytes = match get_generic_password(SERVICE, name) {
        Ok(value) => Zeroizing::new(value),
        Err(e) if e.code() == NOT_FOUND => return Ok(None),
        Err(_) => anyhow::bail!(UNAVAILABLE),
    };
    ensure!((1..=2560).contains(&bytes.len()), UNAVAILABLE);
    let text = std::str::from_utf8(&bytes).map_err(|_| anyhow!(UNAVAILABLE))?;
    Ok(Some(Zeroizing::new(text.to_owned())))
}

pub(crate) fn clear(name: &str) -> Result<()> {
    match delete_generic_password(SERVICE, name) {
        Ok(()) => Ok(()),
        Err(e) if e.code() == NOT_FOUND => Ok(()),
        Err(_) => anyhow::bail!(UNAVAILABLE),
    }
}
