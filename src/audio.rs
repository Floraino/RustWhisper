use crate::engine::{MAX_SAMPLES, PREVIEW_SAMPLES, RATE};
use anyhow::{Context, Result, bail, ensure};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Recorder {
    stream: Stream,
    capture: Arc<Mutex<Capture>>,
}

impl Recorder {
    pub fn start() -> Result<Self> {
        #[cfg(target_os = "macos")]
        crate::capture::authorize_microphone()?;
        let device = cpal::default_host()
            .default_input_device()
            .context("Nenhum microfone disponível.")?;
        let input = device
            .default_input_config()
            .context("Não consegui configurar o microfone padrão.")?;
        let config = input.config();
        ensure!(
            config.channels > 0 && config.sample_rate.0 > 0,
            "Configuração do microfone inválida."
        );
        match input.sample_format() {
            SampleFormat::F32 => Self::open::<f32>(&device, config),
            SampleFormat::I16 => Self::open::<i16>(&device, config),
            SampleFormat::I32 => Self::open::<i32>(&device, config),
            SampleFormat::I64 => Self::open::<i64>(&device, config),
            SampleFormat::U8 => Self::open::<u8>(&device, config),
            _ => bail!("Formato de áudio do microfone não suportado."),
        }
    }

    fn open<T: SizedSample>(device: &Device, config: StreamConfig) -> Result<Self>
    where
        f32: FromSample<T>,
    {
        let capture = Arc::new(Mutex::new(Capture::new(
            config.sample_rate.0 as usize,
            config.channels as usize,
        )));
        let samples = capture.clone();
        let errors = capture.clone();
        let stream = device
            .build_input_stream(
                &config,
                move |data: &[T], _| {
                    if let Ok(mut audio) = samples.lock() {
                        audio.push(data, Instant::now());
                    }
                },
                move |_| {
                    if let Ok(mut audio) = errors.lock() {
                        audio.fail();
                    }
                },
                None,
            )
            .context("Não consegui abrir o microfone. Confira a permissão do sistema.")?;
        // A abertura do dispositivo pode aguardar permissão antes de enviar áudio.
        if let Ok(mut audio) = capture.lock() {
            audio.started = Instant::now();
            audio.last_packet = audio.started;
        }
        stream.play().context("Não consegui iniciar o microfone.")?;
        Ok(Self { stream, capture })
    }

    pub fn level(&self) -> f32 {
        self.capture.lock().map_or(0.0, |audio| audio.level)
    }

    pub fn preview(&self) -> Vec<f32> {
        self.capture
            .lock()
            .map(|audio| audio.preview())
            .unwrap_or_default()
    }

    pub fn chunk(&self, start: usize, len: usize) -> Option<Vec<f32>> {
        self.capture.lock().ok()?.chunk(start, len)
    }

    pub fn finished(&self) -> bool {
        self.capture
            .lock()
            .map_or(true, |mut audio| audio.finished(Instant::now()))
    }

    pub fn stop(self) -> Result<Vec<f32>> {
        // O Drop do stream aguarda o último pacote. Não segure o mutex nessa espera.
        drop(self.stream);
        self.capture
            .lock()
            .map_err(|_| anyhow::anyhow!("Falha na captura do microfone."))?
            .finish()
    }
}

use crate::capture::LowPass;

struct Capture {
    filters: Vec<LowPass>,
    rate: usize,
    channels: usize,
    samples: Vec<f32>,
    ticks: usize,
    sum: f32,
    level: f32,
    failed: bool,
    started: Instant,
    last_packet: Instant,
}

impl Capture {
    fn new(rate: usize, channels: usize) -> Self {
        let started = Instant::now();
        let filters = if rate > RATE {
            vec![LowPass::new(rate, 1.847759), LowPass::new(rate, 0.765367)]
        } else {
            Vec::new()
        };
        Self {
            filters,
            rate,
            channels,
            samples: Vec::with_capacity(MAX_SAMPLES),
            ticks: 0,
            sum: 0.0,
            level: 0.0,
            failed: false,
            started,
            last_packet: started,
        }
    }

    fn push<T: Sample>(&mut self, data: &[T], now: Instant)
    where
        f32: FromSample<T>,
    {
        if self.finished(now) || data.is_empty() {
            return;
        }
        if !data.len().is_multiple_of(self.channels) {
            return self.fail();
        }
        self.last_packet = now;
        self.level = 0.0;
        for frame in data.chunks_exact(self.channels) {
            let mut sample =
                frame.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() / self.channels as f32;
            if !sample.is_finite() {
                return self.fail();
            }
            sample = sample.clamp(-1.0, 1.0);
            for filter in &mut self.filters {
                sample = filter.filter(sample);
            }
            // A divisão em frações inteiras preserva o tempo entre pacotes a 44,1 kHz.
            let mut remaining = RATE;
            while remaining > 0 {
                let weight = remaining.min(self.rate - self.ticks);
                self.sum += sample * weight as f32;
                self.ticks += weight;
                remaining -= weight;
                if self.ticks == self.rate {
                    let value = (self.sum / self.rate as f32).clamp(-1.0, 1.0);
                    self.level = self.level.max(value.abs());
                    self.samples.push(value);
                    if self.samples.len() == MAX_SAMPLES {
                        return;
                    }
                    self.sum = 0.0;
                    self.ticks = 0;
                }
            }
        }
    }

    fn fail(&mut self) {
        self.samples.clear();
        self.failed = true;
    }

    fn finished(&mut self, now: Instant) -> bool {
        if self.samples.len() == MAX_SAMPLES
            || now.duration_since(self.started).as_secs() >= (MAX_SAMPLES / RATE) as u64
        {
            return true;
        }
        if now.duration_since(self.last_packet) >= Duration::from_secs(3) {
            self.fail();
        }
        self.failed
    }

    fn preview(&self) -> Vec<f32> {
        let start = self.samples.len().saturating_sub(PREVIEW_SAMPLES);
        self.samples[start..].to_vec()
    }

    fn chunk(&self, start: usize, len: usize) -> Option<Vec<f32>> {
        if self.failed || len == 0 {
            return None;
        }
        self.samples
            .get(start..start.checked_add(len)?)
            .map(<[f32]>::to_vec)
    }

    fn finish(&mut self) -> Result<Vec<f32>> {
        self.finished(Instant::now());
        ensure!(
            !self.failed,
            "O microfone parou de responder. Confira a conexão e tente novamente."
        );
        Ok(std::mem::take(&mut self.samples))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_audio_reads_fresh_chunks_without_consuming_the_original() {
        let mut audio = Capture::new(16_000, 1);
        let now = Instant::now();
        audio.push(&[0.25_f32; 3], now);
        assert!(audio.chunk(0, 4).is_none());
        audio.push(&[-0.5_f32; 5], now);
        assert_eq!(audio.chunk(0, 4), Some(vec![0.25, 0.25, 0.25, -0.5]));
        assert_eq!(audio.chunk(4, 4), Some(vec![-0.5; 4]));
        assert!(audio.chunk(8, 4).is_none());
        assert_eq!(audio.finish().unwrap().len(), 8);
    }

    #[test]
    fn previews_only_the_latest_nine_seconds_without_changing_the_final_recording() {
        let mut audio = Capture::new(16_000, 1);
        audio.push(&[0.5f32; 160], Instant::now());
        assert_eq!(audio.preview(), [0.5; 160]);
        audio.push(&vec![-0.25f32; 144_000], Instant::now());
        assert_eq!(audio.preview(), vec![-0.25; 144_000]);
        audio.push(&[0.75f32], Instant::now());
        let full = audio.finish().unwrap();
        assert_eq!(full.len(), 144_161);
        assert_eq!(full[0], 0.5);
        assert_eq!(full[144_160], 0.75);
    }

    #[test]
    fn converts_stereo_pcm_to_mono_f32_at_whisper_rate_across_packets() {
        let mut audio = Capture::new(48_000, 2);
        let stereo = [16_384i16, 0].repeat(480);
        for packet in stereo.chunks(14) {
            audio.push(packet, Instant::now());
        }
        let samples = audio.finish().unwrap();
        assert_eq!(samples.len(), 160);
        assert!(samples.iter().all(|&s| (s - 0.25).abs() < 1e-6));
    }

    #[test]
    fn preserves_duration_and_amplitude_at_non_integer_ratios_and_low_rates() {
        for rate in [44_100, 8_000] {
            let mut audio = Capture::new(rate, 1);
            for packet in vec![-0.4f32; rate].chunks(307) {
                audio.push(packet, Instant::now());
            }
            let samples = audio.finish().unwrap();
            assert_eq!(samples.len(), 16_000);
            assert!(samples.iter().all(|&s| (s + 0.4).abs() < 1e-6));
        }
    }

    #[test]
    fn preserves_speech_and_attenuates_high_frequencies_before_downsampling() {
        let gain = |hz: f32| {
            let mut audio = Capture::new(48_000, 1);
            let tone: Vec<_> = (0..4800)
                .map(|i| (i as f32 * std::f32::consts::TAU * hz / 48_000.0).sin())
                .collect();
            audio.push(&tone, Instant::now());
            let samples = audio.finish().unwrap();
            let energy: f32 = samples[100..].iter().map(|s| s * s).sum();
            (2.0 * energy / 1500.0).sqrt()
        };
        assert!((0.9..=1.01).contains(&gain(3000.0)));
        assert!(gain(12_000.0) < 0.04);
    }

    #[test]
    fn stops_at_ten_minutes_even_if_more_packets_arrive() {
        let mut audio = Capture::new(16_000, 1);
        let packet = vec![0.5f32; 15999];
        for _ in 0..600 {
            audio.push(&packet, Instant::now());
        }
        assert!(!audio.finished(Instant::now()));
        audio.push(&packet, Instant::now());
        assert!(audio.finished(Instant::now()));
        audio.push(&packet, Instant::now());
        assert_eq!(audio.finish().unwrap().len(), 9_600_000);
    }

    #[test]
    fn meter_tracks_the_latest_packet_and_clips_to_the_engine_range() {
        let mut audio = Capture::new(16_000, 1);
        audio.push(&[-1.25f32, 0.75], Instant::now());
        assert_eq!(audio.level, 1.0);
        audio.push(&[0.0f32], Instant::now());
        assert_eq!(audio.level, 0.0);
        assert_eq!(audio.finish().unwrap(), [-1.0, 0.75, 0.0]);
    }

    #[test]
    fn device_failure_ends_the_recording_and_discards_partial_audio() {
        let mut audio = Capture::new(16_000, 1);
        audio.push(&[0.5f32; 160], Instant::now());
        audio.fail();
        assert!(audio.finished(Instant::now()));
        assert!(audio.preview().is_empty());
        assert!(
            audio
                .finish()
                .unwrap_err()
                .to_string()
                .contains("microfone")
        );
    }

    #[test]
    fn invalid_device_data_stop_the_recording() {
        for packet in [&[f32::NAN, 0.0][..], &[f32::INFINITY, 0.0], &[0.5]] {
            let mut audio = Capture::new(48_000, 2);
            audio.push(packet, Instant::now());
            assert!(audio.finished(Instant::now()));
            assert!(audio.finish().is_err());
        }
    }

    #[test]
    fn missing_device_callbacks_cannot_leave_capture_running_forever() {
        let mut audio = Capture::new(16_000, 1);
        audio.push(&[0.3f32; 160], Instant::now());
        let later = Instant::now() + Duration::from_secs(5);
        assert!(audio.finished(later));
        assert!(audio.finish().is_err());
    }

    #[test]
    fn slow_devices_also_stop_at_ten_minutes_of_wall_time() {
        let mut audio = Capture::new(16_000, 1);
        let start = Instant::now();
        for second in 0..600 {
            let now = start + Duration::from_secs(second);
            audio.push(&[0.2f32; 100], now);
            assert!(!audio.finished(now));
        }
        assert!(audio.finished(start + Duration::from_secs(600)));
        assert_eq!(audio.finish().unwrap().len(), 60_000);
    }
}
