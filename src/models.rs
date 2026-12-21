use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    pub id: &'static str,
    pub name: &'static str,
    pub bytes: u64,
    pub(crate) file: &'static str,
    sha256: &'static str,
}

// Tamanhos e hashes LFS de huggingface.co/api/models/ggerganov/whisper.cpp?blobs=true.
const REVISION: &str = "5359861c739e955e79d9a303bcbc70fb988958b1";
pub const MODELS: [Model; 8] = [
    Model {
        id: "tiny",
        name: "Tiny",
        file: "ggml-tiny.bin",
        bytes: 77_691_713,
        sha256: "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21",
    },
    Model {
        id: "base",
        name: "Base",
        file: "ggml-base.bin",
        bytes: 147_951_465,
        sha256: "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe",
    },
    Model {
        id: "small",
        name: "Small",
        file: "ggml-small.bin",
        bytes: 487_601_967,
        sha256: "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b",
    },
    Model {
        id: "medium",
        name: "Medium",
        file: "ggml-medium.bin",
        bytes: 1_533_763_059,
        sha256: "6c14d5adee5f86394037b4e4e8b59f1673b6cee10e3cf0b11bbdbee79c156208",
    },
    Model {
        id: "large",
        name: "Large V3",
        file: "ggml-large-v3.bin",
        bytes: 3_095_033_483,
        sha256: "64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2",
    },
    Model {
        id: "large-q5",
        name: "Large V3 Q5",
        file: "ggml-large-v3-q5_0.bin",
        bytes: 1_081_140_203,
        sha256: "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1",
    },
    Model {
        id: "turbo",
        name: "Large V3 Turbo",
        file: "ggml-large-v3-turbo.bin",
        bytes: 1_624_555_275,
        sha256: "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69",
    },
    Model {
        id: "turbo-q5",
        name: "Large V3 Turbo Q5",
        file: "ggml-large-v3-turbo-q5_0.bin",
        bytes: 574_041_195,
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
    },
];
pub const DEFAULT: Model = MODELS[7];

fn directory() -> Result<PathBuf> {
    Ok(crate::engine::data_dir()?.join("models"))
}

impl Model {
    pub fn from_id(id: &str) -> Option<Self> {
        MODELS.into_iter().find(|m| m.id == id)
    }

    pub fn installed(self) -> bool {
        directory().is_ok_and(|dir| self.installed_in(&dir))
    }

    fn installed_in(self, dir: &Path) -> bool {
        fs::symlink_metadata(dir.join(self.file))
            .is_ok_and(|info| info.is_file() && info.len() == self.bytes)
    }

    pub fn remove(self, active: Model) -> Result<()> {
        self.remove_from(&directory()?, active)
    }

    fn remove_from(self, dir: &Path, active: Model) -> Result<()> {
        ensure!(
            self.file != active.file,
            "Selecione outro modelo antes de remover este."
        );
        fs::remove_file(dir.join(self.file)).context("Não consegui remover o modelo.")
    }

    pub fn download(&self, cancel: &AtomicBool, progress: impl Fn(u64)) -> Result<()> {
        self.download_into(&directory()?, cancel, progress)
    }

    fn download_into(&self, dir: &Path, cancel: &AtomicBool, progress: impl Fn(u64)) -> Result<()> {
        ensure!(!cancel.load(Ordering::Relaxed), "Download cancelado.");
        let url = format!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/{REVISION}/{}",
            self.file
        );
        let timeout = Some(Duration::from_secs(15));
        let mut response = ureq::get(url)
            .config()
            .https_only(true)
            .timeout_resolve(timeout)
            .timeout_connect(timeout)
            .timeout_send_request(timeout)
            .timeout_recv_response(timeout)
            .timeout_per_read(timeout)
            .build()
            .call()
            .map_err(|_| {
                anyhow::anyhow!(
                    "Não consegui baixar o modelo. Confira a conexão e tente novamente."
                )
            })?;
        self.install(dir, response.body_mut().as_reader(), cancel, progress)
    }

    fn install(
        &self,
        dir: &Path,
        mut reader: impl Read,
        cancel: &AtomicBool,
        progress: impl Fn(u64),
    ) -> Result<()> {
        fs::create_dir_all(dir)?;
        let path = dir.join(self.file);
        let partial = path.with_extension("bin.partial");
        // Um encerramento abrupto pode deixar um arquivo incompleto. Nunca gravar sobre um link.
        if let Err(err) = fs::remove_file(&partial)
            && err.kind() != std::io::ErrorKind::NotFound
        {
            return Err(err.into());
        }
        let mut options = fs::OpenOptions::new();
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(0);
        }
        let mut output = options.create_new(true).write(true).open(&partial)?;
        let result = (|| -> Result<()> {
            let mut hash = Sha256::new();
            let mut bytes = 0;
            let mut last = Instant::now();
            let mut buffer = [0; 64 * 1024];
            loop {
                ensure!(!cancel.load(Ordering::Relaxed), "Download cancelado.");
                let n = reader
                    .read(&mut buffer)
                    .context("Download interrompido. Tente novamente.")?;
                if n == 0 {
                    break;
                }
                bytes += n as u64;
                ensure!(bytes <= self.bytes, "Modelo maior que o esperado.");
                hash.update(&buffer[..n]);
                output
                    .write_all(&buffer[..n])
                    .context("Não consegui salvar o modelo. Confira o espaço disponível.")?;
                if bytes == self.bytes || last.elapsed() >= Duration::from_millis(100) {
                    progress(bytes);
                    last = Instant::now();
                }
            }
            ensure!(
                bytes == self.bytes && format!("{:x}", hash.finalize()) == self.sha256,
                "A verificação do modelo falhou. Baixe novamente."
            );
            output.sync_all()?;
            drop(output);
            ensure!(!cancel.load(Ordering::Relaxed), "Download cancelado.");
            fs::rename(&partial, &path).context("Não consegui instalar o modelo.")
        })();
        if result.is_err() {
            let _ = fs::remove_file(partial);
        }
        result
    }
}

#[cfg(test)]
mod tests;
