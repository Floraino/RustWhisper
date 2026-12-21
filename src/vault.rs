#[cfg_attr(windows, path = "vault/windows.rs")]
#[cfg_attr(target_os = "macos", path = "vault/keychain.rs")]
mod native;
pub(crate) use native::{clear, read, write};

pub fn target(name: impl std::fmt::Display) -> String {
    #[cfg(not(test))]
    let root = "RustWhisper";
    #[cfg(test)]
    let root = {
        use std::sync::LazyLock;
        use std::time::SystemTime;
        static RUN: LazyLock<SystemTime> = LazyLock::new(SystemTime::now);
        format!("RustWhisperTest/{}/{:?}", std::process::id(), *RUN)
    };
    format!("{root}/{name}")
}
