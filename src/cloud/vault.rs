use super::Provider;
use crate::vault;
use anyhow::Result;
use anyhow::ensure;
use zeroize::Zeroizing;
const INVALID: &str = "Chave inválida. Confira a chave do serviço escolhido.";

fn validate(key: &str) -> Result<()> {
    ensure!(
        (1..=2560).contains(&key.len())
            && key
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-._~+/=".contains(&c)),
        INVALID
    );
    Ok(())
}

pub(super) fn target(provider: Provider) -> String {
    vault::target(provider.name())
}

pub(super) fn write(provider: Provider, value: &str) -> Result<()> {
    validate(value)?;
    vault::write(&target(provider), value)
}

pub(super) fn read(provider: Provider) -> Result<Option<Zeroizing<String>>> {
    let value = vault::read(&target(provider))?;
    if let Some(secret) = &value {
        validate(secret)?;
    }
    Ok(value)
}

pub(super) fn clear(provider: Provider) -> Result<()> {
    vault::clear(&target(provider))
}
