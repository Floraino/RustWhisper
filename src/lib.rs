pub mod audio;
pub mod calendar;
pub mod capture;
pub mod chat;
pub mod cloud;
pub mod correction;
pub mod detection;
pub mod dev;
pub mod diarization;
pub mod engine;
mod float_types;
#[cfg_attr(target_os = "macos", path = "float_window_macos.rs")]
pub mod float_window;
pub mod history;
pub mod language;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod media;
pub mod memory;
pub mod models;
mod process;
pub mod recordings;
pub mod settings;
pub mod tone;
mod vault;
#[cfg(target_os = "macos")]
pub use macos as platform;
#[cfg(windows)]
pub use windows as platform;
#[cfg(windows)]
pub mod windows;
