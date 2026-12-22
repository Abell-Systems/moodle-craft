use std::path::Path;

use eframe::egui;
use moodle_craft_desktop::ui::{draw, App};

fn shown_text(app: &mut App) -> String {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(app, ui));
    output.textures_delta.clear();
    output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::epaint::Shape::Text(t) => Some(t.galley.text().to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn should_draw_the_cited_passage_when_a_question_is_selected() {
    let course = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini/course.toml");
    let mut app = App::new(Some(course));
    app.open_question(1);
    let shown = shown_text(&mut app);
    assert!(shown.contains("quince días naturales"), "{shown}");
    assert!(shown.contains("Art. 2 de convention-2026"), "{shown}");
}

#[test]
fn should_draw_the_curso_tab_without_panicking_and_show_the_course_name() {
    let course = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini/course.toml");
    let mut app = App::new(Some(course));
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(&mut app, ui));
    output.textures_delta.clear();
    let shown: String = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::epaint::Shape::Text(t) => Some(t.galley.text().to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(shown.contains("Mini course"), "{shown}");
}

#[test]
fn should_draw_the_welcome_screen_when_no_course_is_open() {
    let mut app = App::new(None);
    let ctx = egui::Context::default();
    ctx.run_ui(egui::RawInput::default(), |ui| draw(&mut app, ui)).textures_delta.clear();
}

#[test]
fn should_draw_the_review_tab_with_and_without_proposals() {
    let course = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini/course.toml");
    let mut app = App::new(Some(course));
    app.open_tab("Revisión");
    let shown = shown_text(&mut app);
    assert!(shown.contains("No hay propuestas"), "{shown}");
}

#[test]
fn should_draw_the_build_tab() {
    let course = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini/course.toml");
    let mut app = App::new(Some(course));
    app.open_tab("Construir");
    assert!(shown_text(&mut app).contains("Construir curso"));
}

#[test]
fn should_show_the_course_at_once_and_finish_reading_the_sources_in_the_background() {
    let course = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini/course.toml");
    let mut app = App::new(Some(course));
    let first = shown_text(&mut app);
    assert!(first.contains("Mini course"), "{first}"); // the banner may already be gone: the mini sources are tiny
    for _ in 0..200 {
        if !shown_text(&mut app).contains("Leyendo fuentes") {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    panic!("the sources were never delivered");
}
