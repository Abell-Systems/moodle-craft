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

fn luminance(c: egui::Color32) -> f32 {
    let f = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
}

fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[test]
fn should_use_readable_sizes_and_contrast_in_both_themes() {
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let ctx = egui::Context::default();
        moodle_craft_desktop::ui::apply_style(&ctx);
        let style = ctx.style_of(theme);
        assert!(style.text_styles[&egui::TextStyle::Body].size >= 15.0);
        assert!(style.text_styles[&egui::TextStyle::Heading].size >= 22.0);
        let ratio = contrast(style.visuals.widgets.noninteractive.fg_stroke.color, style.visuals.panel_fill);
        assert!(ratio >= 7.0, "{theme:?}: contrast {ratio}");
    }
}

#[test]
fn should_resolve_a_dropped_folder_to_its_course_file() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(moodle_craft_desktop::ui::course_file(dir.path()), dir.path().join("course.toml"));
    let file = dir.path().join("other.toml");
    assert_eq!(moodle_craft_desktop::ui::course_file(&file), file);
}

#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("not needed".into())
    }
}

#[test]
fn should_open_the_course_dropped_on_the_window() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    let mut app = App::new(None);
    let ctx = egui::Context::default();
    let input = egui::RawInput { dropped_files: vec![std::sync::Arc::new(Dropped(folder))], ..Default::default() };
    ctx.run_ui(input, |ui| draw(&mut app, ui)).textures_delta.clear();
    assert!(shown_text(&mut app).contains("Mini course"));
}

#[test]
fn should_remember_the_last_course_and_forget_it_when_it_is_gone() {
    use moodle_craft_desktop::settings::{last_course, save_last_course};
    let config = tempfile::tempdir().unwrap();
    let course = tempfile::tempdir().unwrap();
    let file = course.path().join("curso ñandú.toml");
    std::fs::write(&file, "x").unwrap();
    assert_eq!(last_course(config.path()), None);
    save_last_course(config.path(), &file);
    assert_eq!(last_course(config.path()), Some(file.clone()));
    std::fs::remove_file(&file).unwrap();
    assert_eq!(last_course(config.path()), None);
}

#[test]
fn should_remember_the_course_that_was_opened_in_the_window() {
    let config = tempfile::tempdir().unwrap();
    let course = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini/course.toml");
    let _app = App::new(Some(course.clone())).with_config_dir(config.path().to_path_buf());
    assert_eq!(moodle_craft_desktop::settings::last_course(config.path()), Some(course));
}

#[test]
fn should_not_show_the_report_as_raw_markdown_after_building() {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    for entry in walk(&mini) {
        let target = dir.path().join(entry.strip_prefix(&mini).unwrap());
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(&entry, target).unwrap();
    }
    let mut app = App::new(Some(dir.path().join("course.toml")));
    app.open_tab("Construir");
    app.build_course();
    let shown = shown_text(&mut app);
    assert!(shown.contains("Curso construido") && shown.contains("Abrir informe"), "{shown}");
    assert!(!shown.contains("# Informe") && !shown.contains("**"), "{shown}");
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { files.extend(walk(&path)) } else { files.push(path) }
    }
    files
}

fn empty_folder_with_sources() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("sources")).unwrap();
    dir
}

#[test]
fn should_open_an_empty_folder_and_ask_for_documents_first() {
    let dir = empty_folder_with_sources();
    let mut app = App::new(Some(dir.path().join("course.toml")));
    assert!(app.waiting_for_course());
    assert_eq!(app.error_text(), None);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Paso 1 de 5") && shown.contains("Tus documentos"), "{shown}");
}

#[test]
fn should_open_a_folder_that_only_has_a_draft_and_show_it() {
    let dir = empty_folder_with_sources();
    std::fs::write(
        dir.path().join("course.draft.toml"),
        "name = \"Economía\"\ntotal_points = 100\noutcomes = []\nsources = []\nmodules = []\nrubrics = []\n",
    )
    .unwrap();
    let mut app = App::new(Some(dir.path().join("course.toml")));
    let shown = shown_text(&mut app);
    assert!(shown.contains("Estructura del curso") && shown.contains("Economía"), "{shown}");
    assert!(shown.contains("Aceptar la estructura"), "{shown}");
}

#[test]
fn should_still_say_the_file_does_not_exist_when_the_folder_does_not_either() {
    let app = App::new(Some(std::path::PathBuf::from("/no/such/folder/course.toml")));
    assert!(!app.waiting_for_course());
    assert!(app.error_text().unwrap().contains("el archivo no existe"), "{:?}", app.error_text());
}

#[test]
fn should_draw_the_review_tab_with_a_draft_above_the_proposals() {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    for entry in walk(&mini) {
        let target = dir.path().join(entry.strip_prefix(&mini).unwrap());
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(&entry, target).unwrap();
    }
    std::fs::write(dir.path().join("course.draft.toml"), "name = \"Otro\"\ntotal_points = 50\noutcomes = []\nsources = []\nmodules = []\nrubrics = []\n").unwrap();
    let mut app = App::new(Some(dir.path().join("course.toml")));
    app.open_tab("Revisión");
    let shown = shown_text(&mut app);
    assert!(shown.contains("Estructura del curso") && shown.contains("Otro"), "{shown}");
    assert!(shown.contains("No hay propuestas"), "{shown}");
}

#[test]
fn should_open_the_course_by_itself_when_it_appears_in_a_folder_that_was_waiting() {
    let dir = empty_folder_with_sources();
    let mut app = App::new(Some(dir.path().join("course.toml")));
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    std::fs::copy(mini.join("course.toml"), dir.path().join("course.toml")).unwrap();
    std::fs::copy(mini.join("sources/convention-2026.md"), dir.path().join("sources/convention-2026.md")).unwrap();
    std::fs::copy(mini.join("sources/convention-2024.md"), dir.path().join("sources/convention-2024.md")).unwrap();
    app.force_poll();
    let shown = shown_text(&mut app);
    assert!(shown.contains("Mini course"), "{shown}");
    assert!(!app.waiting_for_course());
}
