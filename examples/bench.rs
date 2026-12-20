use anyhow::{Result, ensure};
use rustwhisper::engine::{Engine, RATE};
use std::time::Instant;

fn main() -> Result<()> {
    let input = std::env::args_os().nth(1).expect("Informe o WAV de teste");
    let mut file = hound::WavReader::open(input)?;
    let spec = file.spec();
    ensure!(
        spec.sample_rate == RATE as u32 && spec.channels == 1 && spec.bits_per_sample == 16,
        "Use WAV mono PCM16 de 16 kHz"
    );
    let samples = file
        .samples::<i16>()
        .map(|s| s.map(|x| x as f32 / 32768.0))
        .collect::<Result<Vec<_>, _>>()?;
    println!(
        "Duração do áudio {:.2} s",
        samples.len() as f64 / RATE as f64
    );
    let start = Instant::now();
    let mut engine = Engine::start()?;
    println!("Carga {} ms", start.elapsed().as_millis());
    for i in 1..=5 {
        let start = Instant::now();
        let text = engine.transcribe(&samples)?;
        println!("Execução {i} em {} ms", start.elapsed().as_millis());
        let lower = text.to_lowercase();
        ensure!(
            ["reunião", "relatório", "equipe"]
                .iter()
                .all(|word| lower.contains(word)),
            "A transcrição não preservou os termos de teste."
        );
    }
    Ok(())
}
