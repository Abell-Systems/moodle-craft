#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use eframe::egui;
use moodle_craft_desktop::{settings, ui, version_text};

fn main() -> eframe::Result {
    let first = std::env::args_os().nth(1);
    if first.as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("{}", version_text());
        return Ok(());
    }
    let config = settings::config_dir();
    let course = first.map(std::path::PathBuf::from).map(|p| ui::course_file(&p)).or_else(|| config.as_deref().and_then(settings::last_course));
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 700.0])
        .with_min_inner_size([640.0, 420.0])
        .with_title("Moodle Craft")
        .with_app_id("moodle-craft")
        .with_drag_and_drop(true);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../../packaging/moodle-craft.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "Moodle Craft",
        options,
        Box::new(move |cc| {
            ui::apply_style(&cc.egui_ctx);
            let app = ui::App::new(course);
            Ok(Box::new(match config {
                Some(dir) => app.with_config_dir(dir),
                None => app,
            }))
        }),
    )
}
