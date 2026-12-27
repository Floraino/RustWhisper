pub mod chat;
pub mod meeting_chat;
pub mod minutes;
pub mod notes;
mod review;

use crate::{cloud, tone::Tone};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

/// Números, datas, links e negações continuam os mesmos, em qualquer ordem.
pub(crate) fn keeps_facts(before: &str, after: &str) -> bool {
    review::same_facts(before, after)
}

pub fn correct_remote(
    route: cloud::Route,
    tone: Tone,
    text: &str,
    cancelled: &AtomicBool,
) -> Result<String> {
    let answer = cloud::chat::request(
        route,
        review::messages(tone, text)?,
        cancelled,
        cloud::chat::Purpose::Automatic,
    )?;
    review::parse(text, &answer)
}

fn invalid_character(ch: char) -> bool {
    ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}')
}
