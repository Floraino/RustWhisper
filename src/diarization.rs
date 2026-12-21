use anyhow::{Context, Result, ensure};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy)]
pub struct Turn {
    pub start: f32,
    pub end: f32,
    pub speaker: usize,
}

// OpenWhispr 34ff0ff, diarizationPolicy.js. Em reuniões longas a mesma voz varia mais.
fn threshold(duration: f32) -> f32 {
    0.6 + 0.1 * ((duration - 900.) / 2700.).clamp(0., 1.)
}

fn parse_turns(output: &str, duration: f32, max_speakers: usize) -> Result<Vec<Turn>> {
    const INVALID: &str = "Resposta inválida da separação de vozes.";
    let mut lines = output.lines();
    ensure!(lines.any(|line| line == "Started"), INVALID);
    let mut turns = Vec::new();
    let mut totals = BTreeMap::<usize, f32>::new();
    for line in lines {
        let mut fields = line.split_ascii_whitespace();
        let start: f32 = fields.next().context(INVALID)?.parse()?;
        ensure!(fields.next() == Some("--"), INVALID);
        let end: f32 = fields.next().context(INVALID)?.parse()?;
        let speaker = fields
            .next()
            .and_then(|id| id.strip_prefix("speaker_"))
            .context(INVALID)?
            .parse()?;
        // O último quadro do modelo pode avançar alguns milissegundos.
        ensure!(
            fields.next().is_none()
                && 0. <= start
                && start < duration
                && start < end
                && end <= duration + 0.2,
            INVALID
        );
        let end = end.min(duration);
        *totals.entry(speaker).or_default() += end - start;
        turns.push(Turn {
            start,
            end,
            speaker,
        });
    }
    // Menos de um segundo de fala costuma ser ruído. Não atribuir o excedente a outra pessoa.
    let mut active: Vec<_> = totals
        .into_iter()
        .filter(|(_, seconds)| *seconds >= 1.)
        .collect();
    active.sort_by(|a, b| b.1.total_cmp(&a.1));
    active.truncate(max_speakers);
    turns.retain_mut(|turn| {
        let Some(id) = active.iter().position(|(id, _)| *id == turn.speaker) else {
            return false;
        };
        turn.speaker = id;
        true
    });
    Ok(turns)
}
use crate::{engine, recordings};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

#[cfg(windows)]
const BINARY: &str = "sherpa-onnx-offline-speaker-diarization.exe";
#[cfg(target_os = "macos")]
const BINARY: &str = "sherpa-onnx-offline-speaker-diarization";
const EMBEDDING: &str = "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx";
const OFFLINE: &str = "Separação de vozes indisponível. Confira a instalação dos modelos de voz.";
const FILES: &[(&str, u64, &str)] = &[
    #[cfg(target_os = "macos")]
    (
        BINARY,
        405_440,
        "e1170a93308867d8e343ac22a00b46b1d8e786c763c32a17caff07cf934ff66f",
    ),
    #[cfg(target_os = "macos")]
    (
        "libonnxruntime.dylib",
        28_775_120,
        "3567d114f7299d559993e536d605a6f46d7bc9d2542004accc80ee9bf5457f0b",
    ),
    #[cfg(windows)]
    (
        BINARY,
        343_040,
        "968fb3e33e293d36d23329f475bdef934925b97ac09f897d3bdc97085e506cf3",
    ),
    #[cfg(windows)]
    (
        "onnxruntime.dll",
        17_136_128,
        "422d776ab0e3218260f7f628fcb84606aaa5c21116f720c8619a6da5e0b2e0f9",
    ),
    #[cfg(windows)]
    (
        "onnxruntime_providers_shared.dll",
        10_752,
        "0190137dee4933261c065c5d030c3568a68c7aa43cad942b4726a07011738bc2",
    ),
    (
        "model.onnx",
        5_992_913,
        "220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079",
    ),
    (
        EMBEDDING,
        28_281_165,
        "53cab20ba8f2eb2f6e2d89ecc18e88ef3222169b61b4419cbc13666744a4574b",
    ),
];

pub fn available() -> bool {
    cfg!(any(
        all(windows, target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64")
    )) && engine::data_dir().is_ok_and(|root| {
        let dir = root.join("speakers");
        dir.is_absolute()
            && FILES.iter().all(|(name, size, _)| {
                fs::symlink_metadata(dir.join(name))
                    .is_ok_and(|info| info.is_file() && info.len() == *size)
            })
    })
}

fn wav_duration(wav: &Path) -> Result<f32> {
    const INVALID: &str = "Áudio da reunião inválido ou incompleto.";
    let info = fs::symlink_metadata(wav)?;
    let len = info.len();
    ensure!(
        info.is_file() && len.is_multiple_of(2) && (46..=u64::from(u32::MAX)).contains(&len),
        INVALID
    );
    let bytes = len as u32 - 44;
    let mut header = [0; 44];
    fs::File::open(wav)?.read_exact(&mut header)?;
    ensure!(header == recordings::header(bytes), INVALID);
    Ok(bytes as f32 / (2 * engine::RATE) as f32)
}

pub fn identify(wav: &Path, max_speakers: usize) -> Result<Vec<Turn>> {
    ensure!((1..=8).contains(&max_speakers), "Limite de vozes inválido.");
    let seconds = wav_duration(wav)?;
    ensure!(available(), OFFLINE);
    let dir = engine::data_dir()?.join("speakers");
    for &(name, _, expected) in FILES {
        let mut hash = Sha256::new();
        std::io::copy(&mut fs::File::open(dir.join(name))?, &mut hash)?;
        ensure!(format!("{:x}", hash.finalize()) == expected, OFFLINE);
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 4));
    let mut command = Command::new(dir.join(BINARY));
    command
        .current_dir(dir)
        .arg("--segmentation.pyannote-model=model.onnx")
        .arg(format!("--segmentation.num-threads={threads}"))
        .arg(format!("--embedding.model={EMBEDDING}"))
        .arg(format!("--embedding.num-threads={threads}"))
        .arg("--clustering.num-clusters=-1")
        .arg(format!(
            "--clustering.cluster-threshold={}",
            threshold(seconds)
        ))
        .args(["--min-duration-on=0.2", "--min-duration-off=0.5"])
        .arg(std::path::absolute(wav)?);
    let timeout = Duration::from_secs_f32((seconds / 2.).clamp(120., 3600.));
    parse_turns(&run(command, timeout)?, seconds, max_speakers)
}

fn run(mut command: Command, timeout: Duration) -> Result<String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::{
            BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW,
        };
        command.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
    }
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context(OFFLINE)?;
    #[cfg(windows)]
    let (mut child, _job) = crate::correction::windows::attach(child).context(OFFLINE)?;
    #[cfg(target_os = "macos")]
    let mut child = child;
    let deadline = std::time::Instant::now() + timeout;
    let output = child.stdout.take().context(OFFLINE)?;
    std::thread::scope(|scope| {
        let (send, recv) = std::sync::mpsc::sync_channel(1);
        scope.spawn(move || {
            let _ = send.send(read_output(output));
        });
        // Um processo que fecha stdout e continua vivo também tem limite.
        let result = (|| {
            let text = recv
                .recv_timeout(timeout)
                .context("A separação de vozes excedeu o tempo limite.")??;
            while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
                if let Some(status) = child.try_wait()? {
                    ensure!(status.success(), OFFLINE);
                    return Ok(text);
                }
                std::thread::sleep(left.min(Duration::from_millis(25)));
            }
            anyhow::bail!("A separação de vozes excedeu o tempo limite.")
        })();
        #[cfg(windows)]
        drop(_job);
        if result.is_err() {
            let _ = child.kill();
            let _ = child.wait();
        }
        result
    })
}

fn read_output(reader: impl Read) -> Result<String> {
    const LIMIT: u64 = 4 * 1024 * 1024;
    let mut output = String::new();
    let len = reader.take(LIMIT + 1).read_to_string(&mut output)?;
    ensure!(len <= LIMIT as usize, OFFLINE);
    Ok(output)
}
