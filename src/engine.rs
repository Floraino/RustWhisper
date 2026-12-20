use anyhow::Context;
use anyhow::{Result, ensure};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

pub fn data_dir() -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA").context("Pasta de dados indisponível.")?;
    Ok(PathBuf::from(base).join("RustWhisper"))
}

pub struct Engine {
    child: Child,
    input: ChildStdin,
    output: ChildStdout,
}

impl Engine {
    pub fn start() -> Result<Self> {
        let root = data_dir()?;
        let runtime = root.join("b5907/Release");
        let mut command = Command::new(runtime.join("rw-engine.exe"));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        let mut child = command
            .current_dir(runtime)
            .arg(root.join("models/ggml-large-v3-turbo-q5_0.bin"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("Motor local indisponível. Execute scripts/setup.ps1.")?;
        let mut engine = Self {
            input: child.stdin.take().unwrap(),
            output: child.stdout.take().unwrap(),
            child,
        };
        engine
            .exchange(|_, output| {
                ensure!(read_u32(output)? == 1, "Falha ao iniciar o motor.");
                Ok(())
            })
            .context("Não foi possível carregar o Whisper.")?;
        Ok(engine)
    }

    // O processo nativo pode travar no driver. Encerrá-lo também desbloqueia os pipes.
    fn exchange<T: Send>(
        &mut self,
        operation: impl FnOnce(&mut ChildStdin, &mut ChildStdout) -> Result<T> + Send,
    ) -> Result<T> {
        std::thread::scope(|scope| {
            let (tx, rx) = mpsc::sync_channel(1);
            let (input, output) = (&mut self.input, &mut self.output);
            scope.spawn(move || {
                let _ = tx.send(operation(input, output));
            });
            match rx.recv_timeout(Duration::from_secs(120)) {
                Ok(value) => value,
                Err(_) => {
                    let _ = self.child.kill();
                    anyhow::bail!("O motor parou de responder.");
                }
            }
        })
    }

    pub fn transcribe(&mut self, samples: &[f32]) -> Result<String> {
        validate(samples)?;
        self.exchange(|input, output| {
            input.write_all(&(samples.len() as u32).to_le_bytes())?;
            input.write_all(bytemuck::cast_slice(samples))?;
            read_text(output)
        })
        .context("Não consegui transcrever o ditado.")
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub enum Request {
    Begin(u64),
    Finish(Vec<f32>),
    Cancel,
}

pub fn listen(commands: mpsc::Receiver<Request>, deliver: impl Fn(u64, Result<String>)) {
    run(commands, deliver, Engine::start);
}

fn run(
    commands: mpsc::Receiver<Request>,
    deliver: impl Fn(u64, Result<String>),
    start: impl Fn() -> Result<Engine>,
) {
    let mut engine = None;
    let mut recording = None;
    loop {
        let message = if recording.is_some() || engine.is_none() {
            commands.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            commands.recv_timeout(Duration::from_secs(300))
        };
        match message {
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => engine = None,
            Ok(Request::Cancel) => recording = None,
            Ok(Request::Begin(id)) => {
                if engine.is_none() {
                    match start() {
                        Ok(ready) => engine = Some(ready),
                        Err(err) => {
                            recording = None;
                            deliver(id, Err(err));
                            continue;
                        }
                    }
                }
                recording = Some(id);
            }
            Ok(Request::Finish(audio)) => {
                let (Some(id), Some(ready)) = (recording.take(), engine.as_mut()) else {
                    continue;
                };
                let result = ready.transcribe(&audio);
                if result.is_err() {
                    engine = None;
                }
                deliver(id, result);
            }
        }
    }
}

pub const RATE: usize = 16_000;
pub const MAX_SAMPLES: usize = RATE * 600;

pub fn validate(samples: &[f32]) -> Result<()> {
    ensure!(
        samples.len() <= MAX_SAMPLES,
        "O ditado ultrapassou 10 minutos."
    );
    ensure!(
        samples.iter().all(|s| s.abs() <= 1.0),
        "O áudio contém amostras inválidas."
    );
    ensure!(
        samples.iter().any(|s| s.abs() > 0.001),
        "Não detectei áudio. Confira o microfone."
    );
    Ok(())
}

fn read_u32(reader: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn read_text(mut reader: impl Read) -> Result<String> {
    let n = read_u32(&mut reader)? as usize;
    ensure!(n <= 256 * 1024, "Resposta muito extensa.");
    let mut bytes = vec![0; n];
    reader.read_exact(&mut bytes)?;
    let text = std::str::from_utf8(&bytes)?.trim();
    ensure!(!text.is_empty(), "Não foi possível identificar a fala.");
    ensure!(!text.contains('\0'), "Texto inválido.");
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_model_reports_before_finish() {
        let (tx, rx) = mpsc::channel();
        tx.send(Request::Begin(1)).unwrap();
        drop(tx);
        let error = std::cell::Cell::new(false);
        run(
            rx,
            |id, result| error.set(id == 1 && result.is_err()),
            || anyhow::bail!("Sem modelo"),
        );
        assert!(error.get());
    }

    #[test]
    fn finish_after_cancel_cannot_submit_audio() {
        let (tx, rx) = mpsc::channel();
        tx.send(Request::Cancel).unwrap();
        tx.send(Request::Finish(vec![0.2; RATE])).unwrap();
        drop(tx);
        let count = std::cell::Cell::new(0);
        run(
            rx,
            |_, _| count.set(count.get() + 1),
            || anyhow::bail!("Sem modelo"),
        );
        assert_eq!(count.get(), 0);
    }

    #[test]
    fn only_deliver_complete_valid_responses() {
        assert!(read_text(&[0, 0, 0, 0][..]).is_err());
        assert!(read_text(&[255, 255, 255, 255][..]).is_err());
        assert!(read_text(&[3, 0, 0, 0, b'a'][..]).is_err());
        assert!(read_text(&[1, 0, 0, 0, 255][..]).is_err());
        assert_eq!(
            read_text(&[3, 0, 0, 0, b' ', b'O', b'i'][..]).unwrap(),
            "Oi"
        );
    }

    #[test]
    fn refuse_silence_and_invalid_samples_before_recognition() {
        assert!(validate(&[]).is_err());
        assert!(validate(&[0.0; 16000]).is_err());
        assert!(validate(&[0.1, f32::NAN]).is_err());
        assert!(validate(&[0.1, 1.2]).is_err());
        assert!(validate(&[0.1, -0.1]).is_ok());
    }
}
