use super::Feed;
use crate::vault;
use anyhow::Result;
use zeroize::Zeroizing;

pub(super) fn target(feed: Feed) -> String {
    vault::target(format!("Calendar/{feed:?}"))
}

pub(super) fn write(feed: Feed, value: &str) -> Result<()> {
    feed.validate(value)?;
    vault::write(&target(feed), value)
}

pub(super) fn read(feed: Feed) -> Result<Option<Zeroizing<String>>> {
    let value = vault::read(&target(feed))?;
    if let Some(secret) = &value {
        feed.validate(secret)?;
    }
    Ok(value)
}

pub(super) fn clear(feed: Feed) -> Result<()> {
    vault::clear(&target(feed))
}
