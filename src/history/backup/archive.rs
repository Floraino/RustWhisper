use age::{Decryptor, Encryptor, scrypt};
use anyhow::{Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};
use tempfile::NamedTempFile;

// Mantém o custo previsível entre PCs e limita o uso de memória ao abrir arquivos externos.
const WORK_FACTOR: u8 = 17;

pub(super) fn write(
    path: &Path,
    password: &str,
    encode: impl FnOnce(&mut dyn Write) -> Result<()>,
    verify: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    ensure!(!path.try_exists()?, "Já existe um arquivo com esse nome.");
    let mut temp = NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    let mut key = scrypt::Recipient::new(password.into());
    key.set_work_factor(if cfg!(test) { 10 } else { WORK_FACTOR });
    let mut encrypted =
        Encryptor::with_recipients(std::iter::once(&key as _))?.wrap_output(temp.as_file_mut())?;
    encode(&mut encrypted)?;
    encrypted.finish()?.sync_all()?;
    verify(temp.path())?;
    temp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}

struct DigestReader<R>(R, Sha256);

impl<R: Read> Read for DigestReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read(buf)?;
        self.1.update(&buf[..n]);
        Ok(n)
    }
}

pub(super) fn read<T>(
    path: &Path,
    password: &str,
    decode: impl FnOnce(&mut dyn Read) -> Result<T>,
) -> Result<(T, [u8; 32])> {
    let mut file = File::open(path)?;
    ensure!(file.metadata()?.is_file(), "Arquivo inválido.");
    // O parser de cabeçalhos do age lê até achar o fim. Limitar a primeira leitura
    // evita carregar um arquivo inteiro na memória caso o cabeçalho esteja danificado.
    let mut prefix = Vec::new();
    Read::by_ref(&mut file)
        .take(4096)
        .read_to_end(&mut prefix)?;
    ensure!(
        Decryptor::new_buffered(prefix.as_slice())?.is_scrypt(),
        "Backup inválido."
    );
    let source = prefix.as_slice().chain(file);
    let mut key = scrypt::Identity::new(password.into());
    key.set_max_work_factor(WORK_FACTOR);
    let stream = Decryptor::new(source)?.decrypt(std::iter::once(&key as _))?;
    let mut reader = DigestReader(stream, Sha256::new());
    let data = decode(&mut reader)?;
    // Mesmo quando o conteúdo termina em um bloco cheio, o age precisa verificar o fim.
    ensure!(reader.read(&mut [0])? == 0, "Dados extras no backup.");
    Ok((data, reader.1.finalize().into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const PASSPHRASE: &str = "frase de teste sintética";

    fn write(
        path: &Path,
        password: &str,
        encode: impl FnOnce(&mut dyn Write) -> Result<()>,
    ) -> Result<()> {
        super::write(path, password, encode, |_| Ok(()))
    }

    fn contents(input: &mut dyn Read) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        input.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    #[test]
    fn round_trip_binds_digest_to_all_decoded_bytes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("cópia.rwb");
        let data = b"texto sintetico".repeat(10_000);
        write(&path, PASSPHRASE, |out| Ok(out.write_all(&data)?))?;
        let file = fs::read(&path)?;
        for needle in [PASSPHRASE.as_bytes(), &data[..80]] {
            assert!(!file.windows(needle.len()).any(|w| w == needle));
        }
        let (decoded, digest) = read(&path, PASSPHRASE, contents)?;
        assert_eq!(decoded, data);
        assert_eq!(digest[..], Sha256::digest(data)[..]);
        assert!(read(&path, "outra frase sintética", contents).is_err());
        Ok(())
    }

    #[test]
    fn requires_authenticated_end_and_exact_payload() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("teste.rwb");
        write(&path, PASSPHRASE, |out| Ok(out.write_all(&vec![5; 65537])?))?;
        assert!(read(&path, PASSPHRASE, |r| Ok(r.read_exact(&mut [0; 1])?)).is_err());
        let mut file = fs::read(&path)?;
        file.push(0);
        fs::write(&path, &file)?;
        assert!(read(&path, PASSPHRASE, contents).is_err());
        file.pop();
        *file.last_mut().unwrap() ^= 1;
        fs::write(&path, &file)?;
        assert!(read(&path, PASSPHRASE, contents).is_err());
        // Um bloco completo sem o último bloco ainda é uma cópia incompleta.
        file.truncate(file.len() - 17);
        fs::write(&path, &file)?;
        assert!(
            read(
                &path,
                PASSPHRASE,
                |r| Ok(r.read_exact(&mut vec![0; 65536])?)
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn failure_discards_temp_and_never_overwrites_an_existing_file() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("teste.rwb");
        assert!(
            write(&path, PASSPHRASE, |out| {
                out.write_all(b"incompleto")?;
                anyhow::bail!("falha simulada")
            })
            .is_err()
        );
        assert_eq!(fs::read_dir(dir.path())?.count(), 0);
        assert!(
            write(&path, PASSPHRASE, |out| {
                fs::write(&path, b"arquivo anterior")?;
                Ok(out.write_all(b"novo")?)
            })
            .is_err()
        );
        assert_eq!(fs::read(path)?, b"arquivo anterior");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }
}
