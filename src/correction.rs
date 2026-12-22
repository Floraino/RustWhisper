pub mod chat;
pub mod meeting_chat;
pub mod minutes;
pub mod notes;
mod review;

use crate::{cloud, tone::Tone};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

pub fn correct_remote(
    route: cloud::Route,
    tone: Tone,
    text: &str,
    cancelled: &AtomicBool,
) -> Result<String> {
    let answer = cloud::chat::request(route, review::messages(tone, text)?, cancelled, true)?;
    review::parse(text, &answer)
}

fn invalid_character(ch: char) -> bool {
    ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}')
}
