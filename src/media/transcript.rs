use crate::engine::NoSpeech;
use anyhow::{Result, ensure};
use std::{fmt::Write, path::Path};

#[derive(Default)]
pub(super) struct Transcript(String);

impl Transcript {
    pub(super) fn add(&mut self, seconds: u64, result: Result<String>) -> Result<()> {
        let text = match result {
            Err(err) if err.is::<NoSpeech>() => return Ok(()),
            other => other?,
        };
        let text = text.trim();
        if text.is_empty() {
            return Ok(());
        }
        ensure!(
            !text.contains('\0') && self.0.len() + text.len() + 16 <= 2 * 1024 * 1024,
            "A transcrição ficou longa demais para uma nota ou contém texto inválido."
        );
        if !self.0.is_empty() {
            self.0.push_str("\n\n");
        }
        write!(
            self.0,
            "**{:02}:{:02}:{:02}** {text}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60,
        )?;
        Ok(())
    }

    pub(super) fn finish(self) -> Result<String> {
        ensure!(!self.0.is_empty(), "Não encontrei fala neste arquivo.");
        Ok(self.0)
    }
}

pub fn title(path: &Path) -> String {
    let title: String = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(160)
        .collect();
    if title.trim().is_empty() {
        "Transcrição de arquivo".into()
    } else {
        title
    }
}

#[cfg(test)]
mod tests;
