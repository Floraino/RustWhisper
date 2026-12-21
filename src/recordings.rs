use crate::engine::{MAX_SAMPLES, RATE};
use anyhow::{Context, Result, bail, ensure};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const HEADER: usize = 44;

// Aceitamos apenas o WAV gerado aqui, sem metadados nem blocos adicionais.
pub fn header(bytes: u32) -> [u8; HEADER] {
    let mut wav = [0; HEADER];
    wav[..4].copy_from_slice(b"RIFF");
    wav[4..8].copy_from_slice(&(36 + bytes).to_le_bytes());
    wav[8..16].copy_from_slice(b"WAVEfmt ");
    wav[16..20].copy_from_slice(&16u32.to_le_bytes());
    wav[20..22].copy_from_slice(&1u16.to_le_bytes());
    wav[22..24].copy_from_slice(&1u16.to_le_bytes());
    wav[24..28].copy_from_slice(&(RATE as u32).to_le_bytes());
    wav[28..32].copy_from_slice(&(2 * RATE as u32).to_le_bytes());
    wav[32..34].copy_from_slice(&2u16.to_le_bytes());
    wav[34..36].copy_from_slice(&16u16.to_le_bytes());
    wav[36..40].copy_from_slice(b"data");
    wav[40..].copy_from_slice(&bytes.to_le_bytes());
    wav
}

pub fn encode(samples: &[f32]) -> Result<Vec<u8>> {
    ensure!(
        (1..=MAX_SAMPLES).contains(&samples.len()),
        "O áudio está vazio ou ultrapassou 10 minutos."
    );
    let bytes = 2 * samples.len();
    let mut wav = Vec::with_capacity(HEADER + bytes);
    wav.extend_from_slice(&header(bytes as u32));
    for &sample in samples {
        ensure!(sample.abs() <= 1.0, "O áudio contém amostras inválidas.");
        let pcm = (sample * 32768.0).round() as i16;
        wav.extend_from_slice(&pcm.to_le_bytes());
    }
    Ok(wav)
}

pub fn validate(wav: &[u8]) -> Result<()> {
    let bytes = wav.len().saturating_sub(HEADER);
    ensure!(
        (2..=2 * MAX_SAMPLES).contains(&bytes)
            && bytes.is_multiple_of(2)
            && wav.starts_with(&header(bytes as u32)),
        "Gravação inválida ou incompleta."
    );
    Ok(())
}

fn sample(bytes: &[u8; 2]) -> f32 {
    i16::from_le_bytes(*bytes) as f32 / 32768.0
}

pub fn decode(wav: &[u8]) -> Result<Vec<f32>> {
    validate(wav)?;
    Ok(wav[HEADER..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(sample)
        .collect())
}

fn render<T: SizedSample + FromSample<f32>>(
    wav: &[u8],
    ticks: &mut u64,
    config: &StreamConfig,
    out: &mut [T],
) -> bool {
    let samples = wav[HEADER..].as_chunks::<2>().0;
    let rate = u64::from(config.sample_rate.0);
    let end = samples.len() as u64 * rate;
    let has_audio = *ticks < end;
    for frame in out.chunks_mut(usize::from(config.channels)) {
        if *ticks >= end {
            frame.fill(T::EQUILIBRIUM);
            continue;
        }
        // A fração inteira evita acumular erro entre pacotes a 44,1 kHz.
        let index = (*ticks / rate) as usize;
        let fraction = (*ticks % rate) as f32 / rate as f32;
        let current = sample(&samples[index]);
        let next = samples.get(index + 1).map_or(current, sample);
        frame.fill(T::from_sample(current + fraction * (next - current)));
        *ticks += RATE as u64;
    }
    has_audio
}

#[derive(Default)]
pub struct Player {
    stream: Option<Stream>,
    finished: Arc<AtomicBool>,
}

impl Player {
    pub fn play(&mut self, wav: Vec<u8>) -> Result<()> {
        self.stop();
        validate(&wav)?;
        let device = cpal::default_host()
            .default_output_device()
            .context("Nenhuma saída de som disponível.")?;
        let output = device
            .default_output_config()
            .context("Não consegui configurar a saída de som.")?;
        let config = output.config();
        ensure!(
            config.channels > 0 && config.sample_rate.0 > 0,
            "Configuração de som inválida."
        );
        match output.sample_format() {
            SampleFormat::F32 => self.open::<f32>(&device, config, wav),
            SampleFormat::I16 => self.open::<i16>(&device, config, wav),
            SampleFormat::I32 => self.open::<i32>(&device, config, wav),
            SampleFormat::I64 => self.open::<i64>(&device, config, wav),
            SampleFormat::U8 => self.open::<u8>(&device, config, wav),
            _ => bail!("Formato da saída de som não suportado."),
        }
    }

    fn open<T: SizedSample + FromSample<f32>>(
        &mut self,
        device: &Device,
        config: StreamConfig,
        wav: Vec<u8>,
    ) -> Result<()> {
        let mut ticks = 0;
        let mut end = None;
        self.finished.store(false, Ordering::Relaxed);
        let finished = self.finished.clone();
        let failed = self.finished.clone();
        let stream = device
            .build_output_stream(
                &config.clone(),
                move |out: &mut [T], info| {
                    if !render(&wav, &mut ticks, &config, out) {
                        // Aguarde o último pacote chegar ao dispositivo antes de fechar a saída.
                        let now = info.timestamp();
                        if now.callback >= *end.get_or_insert(now.playback) {
                            finished.store(true, Ordering::Relaxed);
                        }
                    }
                },
                move |_| failed.store(true, Ordering::Relaxed),
                None,
            )
            .context("Não consegui abrir a saída de som.")?;
        stream
            .play()
            .context("Não consegui reproduzir a gravação.")?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn playing(&self) -> bool {
        self.stream.is_some() && !self.finished.load(Ordering::Relaxed)
    }

    pub fn stop(&mut self) {
        self.stream = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_mono_pcm_at_whisper_rate() -> Result<()> {
        let samples = [-1.0, -0.25, 0.0, 0.31, 0.75, 1.0];
        let wav = encode(&samples)?;
        let mut reader = hound::WavReader::new(&wav[..])?;
        assert_eq!(reader.spec().channels, 1);
        assert_eq!(reader.spec().sample_rate, 16_000);
        assert_eq!(reader.spec().bits_per_sample, 16);
        assert_eq!(reader.spec().sample_format, hound::SampleFormat::Int);
        assert_eq!(
            reader.samples::<i16>().collect::<hound::Result<Vec<_>>>()?,
            [-32768, -8192, 0, 10158, 24576, 32767]
        );
        let decoded = decode(&wav)?;
        assert_eq!(decoded.len(), samples.len());
        for (actual, sample) in decoded.iter().zip(samples) {
            assert!((actual - sample).abs() <= 1.0 / 32768.0);
        }
        Ok(())
    }

    #[test]
    fn rejects_empty_and_invalid_input() {
        assert!(encode(&[]).is_err());
        for value in [f32::NAN, f32::INFINITY, -1.01, 1.01] {
            assert!(encode(&[0.5, value]).is_err());
        }
    }

    #[test]
    fn accepts_ten_minutes_but_no_more() -> Result<()> {
        let samples = vec![0.5; 16_000 * 600 + 1];
        assert!(encode(&samples).is_err());
        let mut wav = encode(&samples[1..])?;
        validate(&wav)?;
        wav.extend_from_slice(&[0, 0]);
        wav[4..8].copy_from_slice(&19_200_038u32.to_le_bytes());
        wav[40..44].copy_from_slice(&19_200_002u32.to_le_bytes());
        assert!(validate(&wav).is_err());
        Ok(())
    }

    #[test]
    fn rejects_modified_headers_truncation_and_extra_data() -> Result<()> {
        let mut wav = encode(&[0.5, -0.25])?;
        for byte in 0..44 {
            wav[byte] ^= 1;
            assert!(validate(&wav).is_err(), "byte {byte}");
            wav[byte] ^= 1;
        }
        for end in 0..wav.len() {
            assert!(decode(&wav[..end]).is_err());
        }
        wav.extend_from_slice(&[0, 0]);
        assert!(decode(&wav).is_err());
        Ok(())
    }

    #[test]
    fn invalid_input_never_starts_playback() {
        let mut player = Player::default();
        assert!(!player.playing());
        assert!(player.play(b"RIFF".to_vec()).is_err());
        player.stop();
        assert!(!player.playing());
    }

    #[test]
    fn playback_interpolates_across_packets_and_silences_the_tail() -> Result<()> {
        let wav = encode(&[-0.5, 0.5])?;
        let config = StreamConfig {
            channels: 2,
            sample_rate: cpal::SampleRate(32_000),
            buffer_size: cpal::BufferSize::Default,
        };
        let mut ticks = 0;
        let mut output = [1i16; 6];
        assert!(render(&wav, &mut ticks, &config, &mut output));
        assert_eq!(output, [-16384, -16384, 0, 0, 16384, 16384]);
        assert!(render(&wav, &mut ticks, &config, &mut output));
        assert_eq!(output, [16384, 16384, 0, 0, 0, 0]);
        assert!(!render(&wav, &mut ticks, &config, &mut output));
        assert_eq!(output, [0; 6]);
        Ok(())
    }

    #[test]
    fn playback_preserves_duration_at_44100_hz() -> Result<()> {
        let wav = encode(&vec![0.5; RATE])?;
        let config = StreamConfig {
            channels: 1,
            sample_rate: cpal::SampleRate(44_100),
            buffer_size: cpal::BufferSize::Default,
        };
        let mut ticks = 0;
        let mut output = vec![0.0f32; 44_101];
        for packet in output.chunks_mut(317) {
            assert!(render(&wav, &mut ticks, &config, packet));
        }
        assert!(output[..44_100].iter().all(|&s| s == 0.5));
        assert_eq!(output[44_100], 0.0);
        Ok(())
    }
}
