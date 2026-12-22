use super::{MAX_BYTES, MAX_SECONDS};
use anyhow::{Context, Result, ensure};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, sync_channel},
    },
    time::{Duration, Instant},
};

#[cfg(test)]
mod tests;

const FORMAT: &str = "bestaudio[protocol=https][ext=m4a]/bestaudio[protocol=https][ext=webm]";
const WAIT: Duration = Duration::from_millis(100);
const UNAVAILABLE: &str = "Não consegui baixar um áudio público deste vídeo do YouTube.";
const CANCELLED: &str = "Transcrição cancelada.";
const EXCESS: &str = "O download ultrapassa 500 MB.";

struct Metadata {
    title: String,
    extension: &'static str,
    bytes: Option<u64>,
}

pub(super) fn download(
    id: &str,
    dir: &Path,
    cancelled: &AtomicBool,
    progress: &mut dyn FnMut(Option<f32>),
) -> Result<(PathBuf, String)> {
    ensure!(!cancelled.load(Ordering::Acquire), CANCELLED);
    let name = if cfg!(windows) {
        "yt-dlp.exe"
    } else {
        "yt-dlp_macos"
    };
    let executable = crate::engine::data_dir()?.join("youtube-tools").join(name);
    ensure!(
        executable.is_file(),
        "O auxiliar de download do YouTube ainda não está instalado."
    );
    let url = video_url(id)?;
    let mut probe = command(&executable, dir, id, FORMAT)?;
    probe.args([
        "--skip-download",
        "--print",
        "%(.{id,availability,live_status,duration,title,ext,filesize})j",
    ]);
    probe.arg("--").arg(&url);
    let mut json = Vec::new();
    run(
        &mut probe,
        cancelled,
        Duration::from_secs(60),
        8192,
        |chunk, _| {
            json.extend_from_slice(chunk);
            Ok(())
        },
    )?;
    let details = read_metadata(&json, id)?;

    let format = format!("bestaudio[protocol=https][ext={}]", details.extension);
    let mut fetch = command(&executable, dir, id, &format)?;
    fetch
        .args(["--downloader", "native", "-o", "-", "--"])
        .arg(url);
    let path = dir.join(format!("youtube.{}", details.extension));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)
        .context("Não consegui abrir o arquivo temporário do YouTube.")?;
    let mut percent = 0;
    let written = run(
        &mut fetch,
        cancelled,
        Duration::from_secs(1800),
        MAX_BYTES,
        |chunk, total| {
            file.write_all(chunk)
                .context("Não consegui gravar o áudio temporário.")?;
            if let Some(size) = details.bytes {
                let next = (total * 100 / size).min(99);
                if next > percent {
                    percent = next;
                    progress(Some(next as f32 / 100.));
                }
            }
            Ok(())
        },
    )?;
    ensure!(
        written > 0 && details.bytes.is_none_or(|size| size == written),
        UNAVAILABLE
    );
    progress(Some(1.0));
    Ok((path, details.title))
}

fn video_url(id: &str) -> Result<String> {
    ensure!(
        id.len() == 11
            && id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'),
        "Link de vídeo do YouTube inválido."
    );
    Ok(format!("https://www.youtube.com/watch?v={id}"))
}

fn command(executable: &Path, dir: &Path, id: &str, format: &str) -> Result<Command> {
    video_url(id)?;
    let mut command = Command::new(executable);
    command.current_dir(dir).env_clear();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
        command.env("TMP", dir).env("TEMP", dir);
    }
    #[cfg(target_os = "macos")]
    command.env("TMPDIR", dir);
    // Conferimos as restrições nas duas chamadas para cobrir mudanças entre a consulta e o download.
    let filter = format!(
        "id={id} & availability=public & live_status=not_live & duration>0 & duration<={MAX_SECONDS}"
    );
    command.args([
        "--ignore-config",
        "--no-plugin-dirs",
        "--no-remote-components",
        "--no-js-runtimes",
        "--no-cache-dir",
        "--no-cookies",
        "--no-cookies-from-browser",
        "--no-playlist",
        "--no-wait-for-video",
        "--quiet",
        "--no-progress",
        "--proxy",
        "",
        "--socket-timeout",
        "10",
        "--retries",
        "0",
        "--extractor-retries",
        "0",
        "--use-extractors",
        "youtube",
        "--format",
        format,
        "--match-filters",
        &filter,
    ]);
    command.arg("--max-filesize").arg(MAX_BYTES.to_string());
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    Ok(command)
}

fn read_metadata(bytes: &[u8], id: &str) -> Result<Metadata> {
    let item: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| anyhow::anyhow!(UNAVAILABLE))?;
    ensure!(
        item["id"].as_str() == Some(id)
            && item["availability"].as_str() == Some("public")
            && item["live_status"].as_str() == Some("not_live"),
        "Cole o link de um único vídeo público fora de transmissão ao vivo."
    );
    ensure!(
        item["duration"]
            .as_f64()
            .is_some_and(|n| n.is_finite() && n > 0.0 && n <= MAX_SECONDS as f64),
        "O vídeo precisa ter duração de até duas horas."
    );
    let bytes = item["filesize"].as_u64().filter(|&size| size > 0);
    ensure!(bytes.is_none_or(|size| size <= MAX_BYTES), EXCESS);
    let extension = match item["ext"].as_str() {
        Some("m4a") => "m4a",
        Some("webm") => "webm",
        _ => anyhow::bail!(UNAVAILABLE),
    };
    let title: String = item["title"]
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(160)
        .collect();
    let title = title.trim();
    let title = if title.is_empty() {
        "Transcrição do YouTube"
    } else {
        title
    };
    Ok(Metadata {
        title: title.to_owned(),
        extension,
        bytes,
    })
}

struct DownloadProcess {
    child: Child,
    #[cfg(windows)]
    job: Option<std::os::windows::io::OwnedHandle>,
}

impl DownloadProcess {
    fn start(cmd: &mut Command) -> Result<Self> {
        #[cfg(windows)]
        {
            let child = cmd
                .spawn()
                .context("Não consegui abrir o auxiliar do YouTube.")?;
            let (child, job) = crate::correction::windows::attach(child)
                .map_err(|_| anyhow::anyhow!("Não consegui iniciar o auxiliar do YouTube."))?;
            Ok(Self {
                child,
                job: Some(job),
            })
        }
        #[cfg(target_os = "macos")]
        {
            let child = crate::correction::macos::spawn(cmd)
                .map_err(|_| anyhow::anyhow!("Não consegui iniciar o auxiliar do YouTube."))?;
            Ok(Self { child })
        }
    }

    fn finish(&mut self, cancelled: &AtomicBool, deadline: Instant) -> Result<()> {
        loop {
            check_running(cancelled, deadline)?;
            #[cfg(windows)]
            let running = self.child.try_wait().context(UNAVAILABLE)?.is_none();
            #[cfg(target_os = "macos")]
            let running =
                crate::correction::macos::running(self.child.id()).context(UNAVAILABLE)?;
            if !running {
                #[cfg(target_os = "macos")]
                crate::correction::macos::terminate(self.child.id());
                ensure!(
                    self.child.wait().context(UNAVAILABLE)?.success(),
                    UNAVAILABLE
                );
                return Ok(());
            }
            std::thread::sleep(WAIT);
        }
    }
}

impl Drop for DownloadProcess {
    fn drop(&mut self) {
        #[cfg(windows)]
        drop(self.job.take());
        #[cfg(target_os = "macos")]
        crate::correction::macos::terminate(self.child.id());
        let _ = self.child.wait();
    }
}

fn check_running(cancelled: &AtomicBool, deadline: Instant) -> Result<()> {
    ensure!(!cancelled.load(Ordering::Acquire), CANCELLED);
    ensure!(
        Instant::now() < deadline,
        "O download do YouTube excedeu o tempo de espera."
    );
    Ok(())
}

fn collect(
    stream: &Receiver<std::io::Result<Vec<u8>>>,
    limit: u64,
    cancelled: &AtomicBool,
    deadline: Instant,
    mut consume: impl FnMut(&[u8], u64) -> Result<()>,
) -> Result<u64> {
    let mut total = 0;
    loop {
        check_running(cancelled, deadline)?;
        match stream.recv_timeout(WAIT) {
            Ok(Ok(chunk)) => {
                total += chunk.len() as u64;
                ensure!(
                    total <= limit,
                    if limit == MAX_BYTES {
                        EXCESS
                    } else {
                        UNAVAILABLE
                    }
                );
                consume(&chunk, total)?;
            }
            Ok(Err(_)) => anyhow::bail!(UNAVAILABLE),
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return Ok(total),
        }
    }
}

fn run(
    command: &mut Command,
    cancelled: &AtomicBool,
    timeout: Duration,
    limit: u64,
    consume: impl FnMut(&[u8], u64) -> Result<()>,
) -> Result<u64> {
    let deadline = Instant::now() + timeout;
    check_running(cancelled, deadline)?;
    let mut child = DownloadProcess::start(command)?;
    let mut stdout = child.child.stdout.take().context(UNAVAILABLE)?;
    let (send, stream) = sync_channel(2);
    let reader = std::thread::Builder::new()
        .spawn(move || {
            let mut buffer = [0; 32 * 1024];
            loop {
                let result = stdout.read(&mut buffer);
                if matches!(result, Ok(0)) {
                    break;
                }
                let failed = result.is_err();
                if send.send(result.map(|n| buffer[..n].to_vec())).is_err() || failed {
                    break;
                }
            }
        })
        .context(UNAVAILABLE)?;
    let result = collect(&stream, limit, cancelled, deadline, consume);
    drop(stream);
    let status = if result.is_ok() {
        child.finish(cancelled, deadline)
    } else {
        Ok(())
    };
    drop(child);
    reader.join().map_err(|_| anyhow::anyhow!(UNAVAILABLE))?;
    status?;
    result
}
