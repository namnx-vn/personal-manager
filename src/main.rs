#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod features;
mod platform;
mod security;
mod settings;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    app::ui::run()
}
