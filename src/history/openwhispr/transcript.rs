use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub(super) fn plain_text(raw: String) -> Result<String> {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with(['[', '{']) {
        return Ok(raw);
    }
    let segments: Vec<Value> = match serde_json::from_str(trimmed) {
        Ok(segments) => segments,
        // Gravações antigas podem começar por uma indicação como [ruído].
        Err(_)
            if trimmed
                .strip_prefix('[')
                .and_then(|s| s.split_once(']'))
                .is_some_and(|(label, _)| !label.contains(['{', '"', '['])) =>
        {
            return Ok(raw);
        }
        Err(_) => anyhow::bail!("Transcrição inválida na cópia."),
    };
    let mut lines = String::new();
    for segment in segments {
        let text = segment["text"]
            .as_str()
            .context("Fala sem texto na cópia.")?
            .trim();
        if text.is_empty() {
            continue;
        }
        if !lines.is_empty() {
            lines.push('\n');
        }
        if let Some(label) = speaker(&segment) {
            lines.push_str(&label);
            lines.push_str(": ");
        }
        lines.push_str(text);
    }
    ensure!(!lines.contains('\0'), "Transcrição inválida na cópia.");
    Ok(lines)
}

fn speaker(segment: &Value) -> Option<String> {
    if segment["speakerIsPlaceholder"] != true
        && let Some(name) = segment["speakerName"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    {
        return Some(
            if name.eq_ignore_ascii_case("you") {
                "Você"
            } else {
                name
            }
            .to_owned(),
        );
    }
    let speaker = segment["speaker"].as_str();
    if speaker == Some("you") {
        return Some("Você".into());
    }
    if let Some(index) = speaker
        .and_then(|s| s.strip_prefix("speaker_"))
        .and_then(|s| s.parse::<u16>().ok())
    {
        return Some(format!("Participante {}", u32::from(index) + 1));
    }
    match segment["source"].as_str() {
        Some("mic") => Some("Você".into()),
        Some("system") => Some("Outros".into()),
        _ => None,
    }
}
