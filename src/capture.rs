#[cfg(any(target_os = "macos", test))]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::authorize_microphone;
#[cfg(test)]
mod tests;
use crate::engine::RATE;
use anyhow::{Context, Result, bail, ensure};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, Sample, SampleFormat, SizedSample, StreamConfig};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LIMIT: usize = 5 * RATE;

fn endpoints(system: bool) -> Result<impl Iterator<Item = (String, Device)>> {
    ensure!(
        !system || cfg!(any(windows, target_os = "macos")),
        "O sistema não permite capturar a saída de áudio."
    );
    let host = cpal::default_host();
    let list = if system {
        host.output_devices()
    } else {
        host.input_devices()
    }
    .context("Não consegui listar os dispositivos de áudio.")?;
    Ok(list.filter_map(|d| {
        let name = d.name().ok()?;
        (!name.trim().is_empty()).then_some((name, d))
    }))
}

pub fn devices(system: bool) -> Result<Vec<String>> {
    let mut names: Vec<_> = endpoints(system)?.map(|(name, _)| name).collect();
    names.sort_unstable();
    names.dedup();
    Ok(names)
}

fn named<T>(list: impl Iterator<Item = (String, T)>, name: &str) -> Result<T> {
    let mut matches = list.filter(|(candidate, _)| candidate == name);
    let (_, device) = matches
        .next()
        .context("O dispositivo escolhido está indisponível.")?;
    ensure!(
        matches.next().is_none(),
        "Há dispositivos com o mesmo nome. Escolha o padrão ou renomeie um deles no sistema."
    );
    Ok(device)
}

pub struct Capture {
    running: Option<Result<Feed>>,
    device: Device,
    system: bool,
    default_output: bool,
}

impl Capture {
    pub fn open(system: bool, name: Option<&str>) -> Result<Self> {
        ensure!(
            !system || cfg!(any(windows, target_os = "macos")),
            "O sistema não permite capturar a saída de áudio."
        );
        let device = match name {
            Some(name) => named(endpoints(system)?, name)?,
            None if system => cpal::default_host()
                .default_output_device()
                .context("Nenhuma saída de áudio padrão.")?,
            None => cpal::default_host()
                .default_input_device()
                .context("Nenhum microfone padrão.")?,
        };
        let default_output = system && name.is_none();
        let feed = Feed::start(&device, system, default_output)?;
        Ok(Self {
            running: Some(Ok(feed)),
            device,
            system,
            default_output,
        })
    }

    pub fn drain(&mut self) -> Result<Vec<f32>> {
        match &self.running {
            None => Ok(Vec::new()),
            Some(Err(e)) => bail!("{e}"),
            Some(Ok(feed)) => {
                #[cfg(target_os = "macos")]
                if let Source::Tap(tap) = &feed._stream {
                    tap.check()?;
                }
                feed.buffer
                    .lock()
                    .map_err(|_| anyhow::anyhow!("Falha na captura de áudio."))?
                    .drain(Instant::now())
            }
        }
    }

    /// A próxima leitura informa falhas ao retomar a mesma fonte.
    pub fn mute(&mut self, muted: bool) -> Result<Vec<f32>> {
        // Fechar o fluxo antes de esvaziar a fila impede a perda do último pacote.
        if muted && let Some(feed) = self.running.take() {
            let Feed { _stream, buffer } = feed?;
            drop(_stream);
            return buffer
                .lock()
                .map_err(|_| anyhow::anyhow!("Falha na captura de áudio."))?
                .drain(Instant::now());
        }
        switch(&mut self.running, muted, || {
            Feed::start(&self.device, self.system, self.default_output)
        });
        Ok(Vec::new())
    }
}

// Pausar o cliente WASAPI pode preservar pacotes. Fechar a sessão também
// isola os filtros e qualquer pacote atrasado da sessão anterior.
fn switch<T>(running: &mut Option<Result<T>>, muted: bool, open: impl FnOnce() -> Result<T>) {
    if muted {
        *running = None;
    } else if running.is_none() {
        *running = Some(open());
    }
}

enum Source {
    Device {
        _stream: cpal::Stream,
    },
    #[cfg(target_os = "macos")]
    Tap(macos::Tap),
}

struct Feed {
    // O callback do Core Audio usa a fila até o fim do Drop da fonte.
    _stream: Source,
    buffer: Arc<Mutex<Buffer>>,
}

impl Feed {
    fn start(device: &Device, system: bool, _default_output: bool) -> Result<Self> {
        #[cfg(target_os = "macos")]
        if system {
            return macos::Tap::open(device, _default_output);
        } else {
            authorize_microphone()?;
        }
        let config = if system {
            device
                .default_output_config()
                .context("A saída de áudio escolhida não está disponível.")?
        } else {
            device
                .default_input_config()
                .context("O microfone escolhido não está disponível.")?
        };
        ensure!(
            config.channels() > 0 && config.sample_rate().0 > 0,
            "Configuração de áudio inválida."
        );
        let build = match config.sample_format() {
            SampleFormat::F32 => Self::listen::<f32>,
            SampleFormat::I16 => Self::listen::<i16>,
            SampleFormat::I32 => Self::listen::<i32>,
            SampleFormat::I64 => Self::listen::<i64>,
            SampleFormat::U8 => Self::listen::<u8>,
            _ => bail!("Formato de áudio não suportado."),
        };
        build(device, &config.config(), system).context(if system {
            "Não consegui capturar o áudio do computador. Confira a saída escolhida."
        } else {
            "Não consegui abrir o microfone. Confira o dispositivo e a permissão no sistema."
        })
    }

    fn listen<T: SizedSample>(device: &Device, config: &StreamConfig, system: bool) -> Result<Self>
    where
        f32: FromSample<T>,
    {
        let buffer = Arc::new(Mutex::new(Buffer::new(
            config.sample_rate.0 as usize,
            config.channels as usize,
            system,
        )));
        let samples = buffer.clone();
        let errors = buffer.clone();
        // No WASAPI, abrir a saída como entrada ativa o loopback dessa saída.
        let stream = device.build_input_stream(
            config,
            move |data: &[T], _| {
                if let Ok(mut audio) = samples.lock() {
                    audio.push(data);
                }
            },
            move |_| {
                if let Ok(mut audio) = errors.lock() {
                    audio.fail();
                }
            },
            None,
        )?;
        if let Ok(mut audio) = buffer.lock() {
            audio.last_packet = Instant::now();
        }
        stream.play()?;
        Ok(Self {
            _stream: Source::Device { _stream: stream },
            buffer,
        })
    }
}

// Dois estágios Butterworth evitam que agudos acima de 8 kHz virem ruído na faixa da fala.
pub(crate) struct LowPass {
    g: f32,
    scale: f32,
    band: f32,
    low: Option<f32>,
}

impl LowPass {
    pub(crate) fn new(rate: usize, damping: f32) -> Self {
        let g = (std::f32::consts::PI * 6800.0 / rate as f32).tan();
        Self {
            g,
            scale: 1.0 / (1.0 + g * (g + damping)),
            band: 0.0,
            low: None,
        }
    }

    pub(crate) fn filter(&mut self, sample: f32) -> f32 {
        let low = self.low.unwrap_or(sample);
        let band = (self.band + self.g * (sample - low)) * self.scale;
        let output = low + self.g * band;
        self.band = 2.0 * band - self.band;
        self.low = Some(2.0 * output - low);
        output
    }
}

struct Buffer {
    system: bool,
    rate: usize,
    channels: usize,
    samples: Vec<f32>,
    filters: Vec<LowPass>,
    ticks: usize,
    sum: f32,
    failed: bool,
    last_packet: Instant,
}

impl Buffer {
    fn new(rate: usize, channels: usize, system: bool) -> Self {
        let filters = if rate > RATE {
            vec![LowPass::new(rate, 1.847759), LowPass::new(rate, 0.765367)]
        } else {
            Vec::new()
        };
        Self {
            system,
            rate,
            channels,
            filters,
            samples: Vec::with_capacity(LIMIT),
            ticks: 0,
            sum: 0.0,
            failed: false,
            last_packet: Instant::now(),
        }
    }

    fn push<T: Sample>(&mut self, data: &[T])
    where
        f32: FromSample<T>,
    {
        if self.failed || data.is_empty() {
            return;
        }
        if !data.len().is_multiple_of(self.channels) {
            return self.fail();
        }
        self.last_packet = Instant::now();
        for frame in data.chunks_exact(self.channels) {
            let mut sample =
                frame.iter().map(|v| v.to_sample::<f32>()).sum::<f32>() / self.channels as f32;
            if !sample.is_finite() {
                return self.fail();
            }
            sample = sample.clamp(-1.0, 1.0);
            for filter in &mut self.filters {
                sample = filter.filter(sample);
            }
            // A fração que sobra no fim de um pacote pertence ao seguinte.
            let mut remaining = RATE;
            while remaining > 0 {
                let weight = remaining.min(self.rate - self.ticks);
                self.sum += sample * weight as f32;
                self.ticks += weight;
                remaining -= weight;
                if self.ticks == self.rate {
                    if self.samples.len() == LIMIT {
                        return self.fail();
                    }
                    self.samples
                        .push((self.sum / self.rate as f32).clamp(-1.0, 1.0));
                    self.ticks = 0;
                    self.sum = 0.0;
                }
            }
        }
    }

    fn fail(&mut self) {
        self.failed = true;
        self.samples.clear();
    }

    fn drain(&mut self, now: Instant) -> Result<Vec<f32>> {
        // O loopback não envia pacotes quando o computador está em silêncio.
        if !self.system && now.duration_since(self.last_packet) >= Duration::from_secs(3) {
            self.fail();
        }
        if self.failed {
            if self.system {
                bail!("A captura do áudio do computador foi interrompida.");
            }
            bail!("A captura do microfone foi interrompida.");
        }
        let result = self.samples.clone();
        self.samples.clear();
        Ok(result)
    }
}
