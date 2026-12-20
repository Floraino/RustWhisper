#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod controller;
mod desktop;
mod overlay;
mod session;
mod settings;
mod ui;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_inner_size([840.0, 660.0])
            .with_min_inner_size([470.0, 470.0])
            .with_icon(ui::icon()),
        ..Default::default()
    };
    eframe::run_native(
        "RustWhisper",
        options,
        Box::new(|cc| Ok(Box::new(ui::Panel::new(cc)))),
    )
}
