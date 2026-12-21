use super::*;
use std::cell::Cell;

const SAMPLE: Model = Model {
    id: "sample",
    name: "Amostra",
    file: "sample.bin",
    bytes: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
};

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rw-{name}-{}", std::process::id()))
}

#[test]
fn catalog_has_eight_distinct_models_and_preserves_the_default() {
    assert_eq!(
        MODELS.map(|m| m.id),
        [
            "tiny", "base", "small", "medium", "large", "large-q5", "turbo", "turbo-q5"
        ]
    );
    assert_eq!(DEFAULT.file, "ggml-large-v3-turbo-q5_0.bin");
    assert!(Model::from_id("../tiny").is_none());
    for (i, model) in MODELS.iter().enumerate() {
        assert_eq!(Model::from_id(model.id), Some(*model));
        assert!(!MODELS[..i].iter().any(|m| m.file == model.file));
        assert_eq!(model.sha256.len(), 64);
        assert!(model.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}

#[test]
fn failed_or_cancelled_download_preserves_previous_file() -> Result<()> {
    let dir = scratch("failed-model");
    fs::create_dir_all(&dir)?;
    let path = dir.join(SAMPLE.file);
    fs::write(&path, b"old")?;
    let cancel = AtomicBool::new(false);
    for data in [&b"ab"[..], b"abd", b"abcd"] {
        assert!(SAMPLE.install(&dir, data, &cancel, |_| {}).is_err());
        assert_eq!(fs::read(&path)?, b"old");
        assert_eq!(fs::read_dir(&dir)?.count(), 1);
    }
    assert!(
        SAMPLE
            .install(&dir, &b"abc"[..], &cancel, |_| {
                cancel.store(true, Ordering::Relaxed);
            })
            .is_err()
    );
    assert!(cancel.load(Ordering::Relaxed));
    assert_eq!(fs::read(&path)?, b"old");
    assert_eq!(fs::read_dir(&dir)?.count(), 1);
    fs::remove_file(path)?;
    fs::remove_dir(dir)?;
    Ok(())
}

#[test]
fn retry_after_interruption_installs_only_verified_file_and_protects_active() -> Result<()> {
    let dir = scratch("retry-model");
    fs::create_dir_all(&dir)?;
    let path = dir.join(SAMPLE.file);
    fs::write(dir.join("sample.bin.partial"), b"interrompido")?;
    fs::write(&path, b"ab")?;
    assert!(!SAMPLE.installed_in(&dir));
    let progress = Cell::new(0);
    SAMPLE.install(&dir, &b"abc"[..], &AtomicBool::new(false), |bytes| {
        progress.set(bytes)
    })?;
    assert_eq!(progress.get(), 3);
    assert!(SAMPLE.installed_in(&dir));
    assert!(SAMPLE.remove_from(&dir, SAMPLE).is_err());
    assert_eq!(fs::read(path)?, b"abc");
    SAMPLE.remove_from(&dir, DEFAULT)?;
    assert!(!SAMPLE.installed_in(&dir));
    fs::remove_dir(dir)?;
    Ok(())
}

#[test]
#[ignore = "Baixa o Whisper Tiny na pasta temporária"]
fn tiny_download() -> Result<()> {
    let dir = scratch("hf-tiny");
    let tiny = MODELS[0];
    let progress = Cell::new(0);
    tiny.download_into(&dir, &AtomicBool::new(false), |bytes| {
        assert!(bytes > progress.get() && bytes <= tiny.bytes);
        progress.set(bytes);
    })?;
    assert_eq!(progress.get(), tiny.bytes);
    assert!(tiny.installed_in(&dir));
    tiny.remove_from(&dir, DEFAULT)?;
    fs::remove_dir(dir)?;
    Ok(())
}
