use eframe::egui;
use moodle_craft_desktop::ui::App;

fn main() -> eframe::Result {
    let course = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]).with_title("Moodle Craft"),
        ..Default::default()
    };
    eframe::run_native("Moodle Craft", options, Box::new(|_| Ok(Box::new(App::new(course)))))
}
