use super::*;
#[cfg(test)]
mod tests;
use anyhow::ensure;
use rustwhisper::diarization::{self, Turn};
use std::{
    fs,
    io::{Seek, Write},
    path::{Path, PathBuf},
};

fn directory(root: &Path) -> Result<PathBuf> {
    let path = root.join("temporary-speech");
    fs::create_dir_all(&path)?;
    ensure!(
        fs::symlink_metadata(&path)?.is_dir(),
        "Pasta de análise inválida."
    );
    Ok(path)
}

pub(in crate::controller) fn recover(root: &Path) -> Result<()> {
    let mut failed = false;
    for file in fs::read_dir(directory(root)?)? {
        let file = file?;
        if file.file_type()?.is_file()
            && let Some(id) = file
                .file_name()
                .to_str()
                .and_then(|name| name.strip_suffix(".wav"))
                .and_then(|id| id.parse::<i64>().ok())
            && file.file_name().to_str() == Some(&format!("{id}.wav"))
        {
            failed |= fs::remove_file(file.path()).is_err();
        }
    }
    ensure!(!failed, "Verifique os arquivos de áudio temporários.");
    Ok(())
}

pub(super) struct Audio {
    path: PathBuf,
    file: Option<fs::File>,
    ends: Vec<u32>,
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.file.take();
        if !self.path.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.path);
        }
    }
}

impl Audio {
    pub(super) fn create(root: &Path, id: i64) -> Result<Self> {
        let path = directory(root)?.join(format!("{id}.wav"));
        let file = fs::File::create_new(&path)?;
        let mut audio = Self {
            path,
            file: Some(file),
            ends: Vec::new(),
        };
        audio
            .file
            .as_mut()
            .unwrap()
            .write_all(&recordings::header(0))?;
        Ok(audio)
    }

    pub(super) fn append(&mut self, samples: &[f32]) -> Result<()> {
        let wav = recordings::encode(samples)?;
        let bytes = &wav[44..];
        let end = self
            .ends
            .last()
            .copied()
            .unwrap_or(0)
            .checked_add(bytes.len() as u32)
            .context("Áudio longo demais.")?;
        ensure!(end <= u32::MAX - 44, "Áudio longo demais.");
        self.file.as_mut().unwrap().write_all(bytes)?;
        self.ends.push(end);
        Ok(())
    }

    fn process(mut self, identify: impl FnOnce(&Path) -> Result<Vec<Turn>>) -> Result<Vec<String>> {
        let mut file = self.file.take().unwrap();
        file.rewind()?;
        file.write_all(&recordings::header(
            *self.ends.last().context("Sem trechos.")?,
        ))?;
        drop(file);
        let result = identify(&self.path);
        fs::remove_file(&self.path).context("Falha ao apagar o áudio temporário.")?;
        self.path.clear();
        let turns = result?;
        // O Whisper entrega uma linha por trecho. Usar a voz com mais tempo naquela linha.
        let mut start = 0.;
        let mut names = Vec::new();
        for end in &self.ends {
            let end = *end as f32 / (RATE * 2) as f32;
            let mut seconds = [0f32; 8];
            for turn in &turns {
                seconds[turn.speaker] += (end.min(turn.end) - turn.start.max(start)).max(0.);
            }
            let name = seconds
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .filter(|(_, s)| **s > 0.)
                .map(|(i, _)| format!("Pessoa {}", i + 1))
                .unwrap_or_default();
            names.push(name);
            start = end;
        }
        Ok(names)
    }
}

impl Call {
    pub(in crate::controller) fn analyze(&mut self, id: i64, results: Sender<Action>) -> bool {
        let Some(audio) = self.audio.take().filter(|a| !a.ends.is_empty()) else {
            return false;
        };
        std::thread::spawn(move || {
            static SERIAL: Mutex<()> = Mutex::new(());
            let _guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
            let labels = audio.process(|wav| diarization::identify(wav, 8));
            let _ = results.send(Action::Speakers(id, labels));
        });
        true
    }
}
