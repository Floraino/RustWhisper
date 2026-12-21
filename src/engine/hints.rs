use anyhow::{Result, ensure};
use std::io::Write;

pub(super) fn write_audio(output: &mut impl Write, samples: &[f32], hints: &str) -> Result<()> {
    let mut count = samples.len() as u32;
    if !hints.is_empty() {
        ensure!(
            hints.len() <= 550 * 3
                && hints.encode_utf16().count() <= 550
                && hints.split(',').count() <= 100
                && !hints.contains('\0'),
            "Dicas de vocabulário inválidas."
        );
        count |= 1 << 31;
    }
    output.write_all(&count.to_le_bytes())?;
    if !hints.is_empty() {
        output.write_all(&(hints.len() as u32).to_le_bytes())?;
        output.write_all(hints.as_bytes())?;
    }
    output.write_all(bytemuck::cast_slice(samples))?;
    Ok(())
}

pub(super) fn decode(
    hints: &str,
    preview: bool,
    mut transcribe: impl FnMut(&str) -> Result<String>,
) -> Result<String> {
    let text = transcribe(hints)?;
    if !is_echo(&text, hints) {
        Ok(text)
    } else if preview {
        Ok(String::new())
    } else {
        transcribe("")
    }
}

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
        })
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn terms(text: &str) -> Vec<String> {
    text.split(',')
        .map(normalize)
        .filter(|term| !term.is_empty())
        .collect()
}

fn is_echo(text: &str, hints: &str) -> bool {
    if hints.is_empty() {
        return false;
    }
    let prompt = terms(hints);
    let spoken = terms(text);
    if spoken.is_empty() || prompt.is_empty() {
        return false;
    }
    let phrase = spoken.join(" ");
    if prompt.contains(&phrase) {
        return text.trim_end().ends_with(',');
    }
    if (prompt.len() >= 2 && spoken.ends_with(&prompt))
        || (spoken.len() >= 3 && prompt.windows(spoken.len()).any(|run| run == spoken))
    {
        return true;
    }
    // Uma frase legítima pode vir seguida de uma nova frase que recita a lista.
    if let Some((_, tail)) = text
        .trim_end_matches(['.', '!', '?'])
        .rsplit_once(['.', '!', '?'])
    {
        let tail = terms(tail);
        if tail.len() >= 2
            && (prompt.starts_with(&tail) || (tail.len() >= 5 && prompt.ends_with(&tail)))
        {
            return true;
        }
    }
    let padded = format!("{phrase} ");
    let repeats = |term: &str, minimum: usize| {
        let unit = format!("{term} ");
        padded.len() >= minimum * unit.len() && padded.trim_start_matches(&unit).is_empty()
    };
    (prompt.len() >= 2 && repeats(&prompt.join(" "), 1))
        || prompt.iter().any(|term| repeats(term, 3))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HINTS: &str = "Névoa, Sol azul, Vento, Chuva, Lua";

    #[test]
    fn reject_appended_lists_but_keep_single_terms() {
        assert!(is_echo(
            "Hoje chove, Névoa, Sol azul, Vento.",
            "Névoa, Sol azul, Vento"
        ));
        assert!(!is_echo("Hoje chove, Sol azul.", "Sol azul"));
        assert!(!is_echo("Hoje chove, Lua.", "Sol, Lua"));
    }

    #[test]
    fn reject_repeated_lists_with_or_without_commas() {
        assert!(is_echo("Lua, Sol, Lua, Sol.", "Lua, Sol"));
        assert!(is_echo("Lua Sol. Lua Sol.", "Lua, Sol"));
    }

    #[test]
    fn ignore_recitals_but_keep_ordinary_speech() {
        for text in [
            "NÉVOA sol azul vento chuva lua.",
            "Sol azul, vento, chuva.",
            "Névoa, névoa, névoa!",
            "Vento,",
            "Reunião concluída. Névoa, Sol azul.",
        ] {
            assert!(is_echo(text, HINTS), "{text}");
        }
        for text in [
            "Sol azul.",
            "Sol azul, vento.",
            "Lua, lua!",
            "A chuva veio.",
            "Lua, chuva, vento.",
        ] {
            assert!(!is_echo(text, HINTS), "{text}");
        }
        assert!(!is_echo("Névoa.", "Névoa"));
        assert!(is_echo("Névoa, Lua.", "Névoa, Lua"));
        assert!(!is_echo("Sol azul.", ""));
    }

    #[test]
    fn preview_drops_echo_and_final_retries_once_without_hints() -> Result<()> {
        for preview in [true, false] {
            let mut calls = 0;
            let text = decode(HINTS, preview, |hints| {
                calls += 1;
                assert_eq!(hints, if calls == 1 { HINTS } else { "" });
                Ok(if hints.is_empty() { "Olá" } else { HINTS }.into())
            })?;
            assert_eq!(calls, if preview { 1 } else { 2 });
            assert_eq!(text, if preview { "" } else { "Olá" });
        }
        Ok(())
    }

    #[test]
    fn frames_keep_the_original_layout_without_hints() -> Result<()> {
        let mut bytes = Vec::new();
        write_audio(&mut bytes, &[0.5], "á")?;
        write_audio(&mut bytes, &[0.5], "")?;
        assert_eq!(
            bytes,
            [
                1, 0, 0, 128, 2, 0, 0, 0, 195, 161, 0, 0, 0, 63, 1, 0, 0, 0, 0, 0, 0, 63
            ]
        );
        Ok(())
    }

    #[test]
    fn reject_invalid_hints_before_writing_anything() {
        let mut bytes = Vec::new();
        for hints in ["A\0Z".into(), "🙂".repeat(276), "a,".repeat(101)] {
            assert!(write_audio(&mut bytes, &[0.5], &hints).is_err());
        }
        assert!(bytes.is_empty());
        assert!(write_audio(&mut bytes, &[0.5], &"雲".repeat(550)).is_ok());
    }
}
