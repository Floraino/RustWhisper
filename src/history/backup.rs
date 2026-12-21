use std::path::PathBuf;
use zeroize::Zeroizing;

mod archive;
mod rows;
#[cfg(all(test, windows))]
mod tests;
#[cfg(windows)]
mod transfer;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub dictations: u64,
    pub notes: u64,
    pub meetings: u64,
    pub chats: u64,
    pub rules: u64,
    pub recordings: u64,
    pub words: u64,
}

pub struct Preview {
    pub incoming: Counts,
    pub current: Counts,
    pub path: PathBuf,
    password: Zeroizing<String>,
    digest: [u8; 32],
    revision: (u64, i64),
}

pub enum Task {
    Create {
        path: PathBuf,
        password: Zeroizing<String>,
        audio: bool,
    },
    Preview {
        path: PathBuf,
        password: Zeroizing<String>,
    },
    Restore(Box<Preview>),
}

pub enum Outcome {
    Created(PathBuf),
    Preview(Box<Preview>),
    Restored(PathBuf),
}
