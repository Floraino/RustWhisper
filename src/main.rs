#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod controller;
#[cfg_attr(target_os = "macos", path = "desktop_macos.rs")]
mod desktop;
mod overlay;
mod session;
use rustwhisper::settings;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let tray = std::env::args_os().skip(1).any(|arg| arg == "--tray");
    let Some(_instance) = rustwhisper::platform::instance::acquire(tray)
        .map_err(|e| eframe::Error::AppCreation(e.into()))?
    else {
        return Ok(());
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_inner_size([1192.0, 800.0])
            .with_min_inner_size([490.0, 480.0])
            .with_icon(ui::icon()),
        ..Default::default()
    };
    eframe::run_native(
        "RustWhisper",
        options,
        Box::new(|cc| Ok(Box::new(ui::Panel::new(cc, tray)))),
    )
}
