#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use eframe::egui;
use moodle_craft_desktop::{ui::App, version_text};

fn main() -> eframe::Result {
    let first = std::env::args_os().nth(1);
    if first.as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("{}", version_text());
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]).with_title("Moodle Craft"),
        ..Default::default()
    };
    eframe::run_native("Moodle Craft", options, Box::new(|_| Ok(Box::new(App::new(first.map(Into::into))))))
}
