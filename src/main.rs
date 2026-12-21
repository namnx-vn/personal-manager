#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod features;
mod platform;
mod security;
mod settings;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 760.0])
            .with_min_inner_size([860.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Personal Manager",
        options,
        Box::new(|cc| {
            app::ui::set_theme(&cc.egui_ctx);
            Ok(Box::new(app::create_app()))
        }),
    )
}
