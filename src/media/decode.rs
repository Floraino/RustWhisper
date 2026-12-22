use crate::engine::RATE;
use anyhow::{Context, Result, ensure};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
    sync::{
        LazyLock,
        atomic::{AtomicBool, Ordering},
    },
};
use symphonia::core::{
    codecs::{
        audio::{AudioDecoder, AudioDecoderOptions},
        registry::CodecRegistry,
    },
    common::Limit,
    formats::{FormatOptions, FormatReader, Track, TrackType, probe::Hint},
    io::{MediaSource, MediaSourceStream},
    meta::MetadataOptions,
};

mod pause;

const CHUNK: usize = RATE * 20;
const MAX_CHUNK: usize = CHUNK + pause::SEARCH;
pub(super) const MAX_SECONDS: u64 = 2 * 60 * 60;
const LONG: &str = "Este arquivo ultrapassa o limite de duas horas.";
const CANCELLED: &str = "Transcrição de arquivo cancelada.";
const MAX_PACKET_FRAMES: u64 = 256 * 1024;

static CODECS: LazyLock<CodecRegistry> = LazyLock::new(|| {
    let mut codecs = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut codecs);
    codecs.register_audio_decoder::<symphonia_opus::OpusDecoder>();
    codecs
});

fn check_cancel(cancelled: &AtomicBool) -> Result<()> {
    ensure!(!cancelled.load(Ordering::Relaxed), CANCELLED);
    Ok(())
}

struct Input<'a> {
    file: File,
    len: u64,
    cancelled: &'a AtomicBool,
}

impl Input<'_> {
    fn check(&self) -> io::Result<()> {
        // Interrupted is retried by read_exact. Returning a different error stops the read.
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(io::Error::other(CANCELLED));
        }
        Ok(())
    }
}

impl Read for Input<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.check()?;
        let limit = buf.len().min(64 * 1024);
        self.file.read(&mut buf[..limit])
    }
}

impl Seek for Input<'_> {
    fn seek(&mut self, seek: SeekFrom) -> io::Result<u64> {
        self.check()?;
        self.file.seek(seek)
    }
}

impl MediaSource for Input<'_> {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.len)
    }
}

fn sane_rate(rate: u32) -> bool {
    (8_000..=192_000).contains(&rate)
}

fn track_decoder(format: &dyn FormatReader) -> Result<(&Track, Box<dyn AudioDecoder>)> {
    let preferred = format.default_track(TrackType::Audio);
    let tracks = preferred.into_iter().chain(
        format
            .tracks()
            .iter()
            .filter(|track| preferred.is_none_or(|t| t.id != track.id)),
    );
    let mut has_audio = false;
    for track in tracks {
        let Some(params) = track.codec_params.as_ref().and_then(|p| p.audio()) else {
            continue;
        };
        has_audio = true;
        if !params.sample_rate.is_none_or(sane_rate)
            || !params
                .channels
                .as_ref()
                .is_none_or(|c| (1..=8).contains(&c.count()))
            || !params
                .max_frames_per_packet
                .is_none_or(|n| n <= MAX_PACKET_FRAMES)
        {
            continue;
        }
        if let Ok(decoder) = CODECS.make_audio_decoder(params, &AudioDecoderOptions::default()) {
            return Ok((track, decoder));
        }
    }
    ensure!(has_audio, "O arquivo não tem uma faixa de áudio.");
    anyhow::bail!("O formato da faixa de áudio não é compatível.")
}

/// Lê apenas a faixa de áudio e entrega trechos limitados ao motor local.
pub(super) fn decode(
    path: &Path,
    cancelled: &AtomicBool,
    mut handle_chunk: impl FnMut(Vec<f32>, Option<f32>) -> Result<()>,
) -> Result<()> {
    let mut emit = |samples, progress| {
        check_cancel(cancelled)?;
        handle_chunk(samples, progress)?;
        check_cancel(cancelled)
    };
    check_cancel(cancelled)?;
    let open_error = "Não consegui abrir o arquivo de mídia.";
    ensure!(
        path.metadata()
            .map_err(|_| anyhow::anyhow!(open_error))?
            .is_file(),
        open_error
    );
    let file = File::open(path).map_err(|_| anyhow::anyhow!(open_error))?;
    let meta = file.metadata().map_err(|_| anyhow::anyhow!(open_error))?;
    ensure!(
        meta.is_file() && meta.len() != 0,
        "O arquivo de mídia está vazio ou não é regular."
    );
    let input = Input {
        file,
        len: meta.len(),
        cancelled,
    };
    let stream = MediaSourceStream::new(Box::new(input), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let metadata = MetadataOptions::default()
        .limit_visual_bytes(Limit::Maximum(0))
        .limit_tag_bytes(Limit::Maximum(0));
    let format =
        symphonia::default::get_probe().probe(&hint, stream, FormatOptions::default(), metadata);
    check_cancel(cancelled)?;
    let mut format = format
        .map_err(|_| anyhow::anyhow!("Não reconheci o formato deste arquivo de áudio ou vídeo."))?;

    let (track, mut decoder) = track_decoder(&*format)?;
    let (track_id, time_base) = (track.id, track.time_base);
    let stream_seconds = time_base
        .zip(track.duration)
        .map(|(base, duration)| base.calc_duration_saturating(duration).as_secs_f64());
    let media = format.media_info();
    let media_seconds = media
        .time_base
        .zip(media.duration)
        .map(|(base, duration)| base.calc_duration_saturating(duration).as_secs_f64());
    for seconds in stream_seconds.into_iter().chain(media_seconds) {
        ensure!(seconds <= MAX_SECONDS as f64, LONG);
    }

    let mut converter: Option<Converter> = None;
    let mut samples = Vec::new();
    loop {
        check_cancel(cancelled)?;
        let packet = format.next_packet();
        check_cancel(cancelled)?;
        let Some(packet) = packet
            .map_err(|_| anyhow::anyhow!("O arquivo está incompleto ou não pôde ser lido."))?
        else {
            break;
        };
        while !format.metadata().is_latest() {
            format.metadata().pop();
        }
        if packet.track_id != track_id {
            continue;
        }

        let decoded = decoder.decode(&packet).map_err(|_| {
            anyhow::anyhow!(
                "Não consegui ler um trecho da faixa de áudio. O arquivo pode estar danificado."
            )
        })?;
        let rate = decoded.spec().rate();
        let channels = decoded.spec().channels().count();
        ensure!(
            sane_rate(rate)
                && (1..=8).contains(&channels)
                && decoded.frames() <= MAX_PACKET_FRAMES as usize,
            "A faixa de áudio tem parâmetros incompatíveis."
        );
        if decoded.frames() == 0 {
            continue;
        }
        let converter = match &mut converter {
            Some(existing) => existing,
            None => converter.insert(Converter::new(rate, stream_seconds)?),
        };
        ensure!(
            converter.rate == rate,
            "A taxa de áudio muda durante o arquivo."
        );
        if let Some(base) = time_base {
            converter.align(
                base.calc_time_saturating(packet.pts).as_secs_f64(),
                &mut emit,
            )?;
        }
        samples.resize(decoded.frames() * channels, 0.0_f32);
        decoded.copy_to_slice_interleaved(&mut samples);
        for frame in samples.chunks_exact(channels) {
            let mut sum = 0.0;
            for &sample in frame {
                ensure!(sample.is_finite(), "A faixa contém áudio inválido.");
                sum += sample.clamp(-1.0, 1.0);
            }
            converter.push(sum / channels as f32, &mut emit)?;
        }
    }
    check_cancel(cancelled)?;
    converter
        .context("O arquivo não tem amostras de áudio.")?
        .finish(&mut emit)?;
    check_cancel(cancelled)
}

struct Converter {
    rate: u32,
    remaining: u32,
    sum: f32,
    input_frames: u64,
    expected_seconds: Option<f64>,
    output: Vec<f32>,
    sent: usize,
}

impl Converter {
    fn new(rate: u32, expected_seconds: Option<f64>) -> Result<Self> {
        ensure!(sane_rate(rate), "Taxa de áudio incompatível.");
        Ok(Self {
            rate,
            remaining: rate,
            sum: 0.0,
            input_frames: 0,
            expected_seconds: expected_seconds.filter(|&s| s > 0.0),
            output: Vec::with_capacity(MAX_CHUNK),
            sent: 0,
        })
    }

    fn align(
        &mut self,
        seconds: f64,
        emit: &mut impl FnMut(Vec<f32>, Option<f32>) -> Result<()>,
    ) -> Result<()> {
        ensure!(seconds <= MAX_SECONDS as f64, LONG);
        let frame = (seconds * f64::from(self.rate)).round() as u64;
        let gap = frame.saturating_sub(self.input_frames);
        // Preserve gaps in the media timeline while ignoring timestamp rounding and codec delay.
        if gap > u64::from(self.rate / 10) {
            for _ in 0..gap {
                self.push(0.0, emit)?;
            }
        }
        Ok(())
    }

    fn push(
        &mut self,
        sample: f32,
        emit: &mut impl FnMut(Vec<f32>, Option<f32>) -> Result<()>,
    ) -> Result<()> {
        self.input_frames += 1;
        ensure!(
            self.input_frames <= u64::from(self.rate) * MAX_SECONDS,
            LONG
        );
        // Average the overlapping input samples. Integer phase preserves continuity across packets.
        let mut width = RATE as u32;
        while width != 0 {
            let used = width.min(self.remaining);
            self.sum += sample * used as f32;
            self.remaining -= used;
            width -= used;
            if self.remaining == 0 {
                self.output.push(self.sum / self.rate as f32);
                self.remaining = self.rate;
                self.sum = 0.0;
                if self.output.len() == MAX_CHUNK {
                    self.split(emit)?;
                }
            }
        }
        Ok(())
    }

    fn split(&mut self, emit: &mut impl FnMut(Vec<f32>, Option<f32>) -> Result<()>) -> Result<()> {
        let cut = pause::near_target(&self.output);
        let rest = self.output.split_off(cut);
        let audio = std::mem::replace(&mut self.output, rest);
        self.sent += cut;
        let progress = self
            .expected_seconds
            .map(|length| (self.sent as f64 / RATE as f64 / length).min(1.0) as f32);
        emit(audio, progress)?;
        self.output.reserve(MAX_CHUNK - self.output.len());
        Ok(())
    }

    fn finish(mut self, emit: &mut impl FnMut(Vec<f32>, Option<f32>) -> Result<()>) -> Result<()> {
        if self.remaining != self.rate {
            self.output
                .push(self.sum / (self.rate - self.remaining) as f32);
        }
        // At EOF there is no more lookahead, but the original 20 s bound is still a useful fallback.
        if self.output.len() > CHUNK {
            self.split(emit)?;
        }
        if !self.output.is_empty() {
            emit(self.output, self.expected_seconds.map(|_| 1.0))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
