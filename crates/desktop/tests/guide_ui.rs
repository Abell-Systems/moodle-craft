use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui;
use moodle_craft_desktop::guide::Step;
use moodle_craft_desktop::ui::{draw, Action, App};

fn shown_text(app: &mut App) -> String {
    let ctx = egui::Context::default();
    ctx.run_ui(egui::RawInput::default(), |ui| draw(app, ui)).textures_delta.clear();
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

fn mini_copy() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    for f in ["course.toml", "sources/convention-2026.md", "sources/convention-2024.md"] {
        fs::copy(mini.join(f), dir.path().join(f)).unwrap();
    }
    dir
}

fn new_course(base: &Path) -> App {
    let mut app = App::new(None).with_documents_base(base.to_path_buf()).with_claude_config(None);
    app.create_course("Economía").unwrap();
    app
}

fn a_pdf(dir: &Path) -> PathBuf {
    let f = dir.join("tema1.pdf");
    fs::write(&f, "x").unwrap();
    f
}

fn connected_claude(dir: &Path) -> PathBuf {
    let file = dir.join("Claude").join("claude_desktop_config.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, r#"{"mcpServers":{"moodle-craft":{"command":"x","args":[]}}}"#).unwrap();
    file
}

#[test]
fn should_start_with_one_clear_choice_and_no_technical_words_when_nothing_is_open() {
    let shown = shown_text(&mut App::new(None));
    assert!(shown.contains("Crear un curso a partir de mis documentos"), "{shown}");
    assert!(shown.contains("Abrir un curso que ya tengo"), "{shown}");
    assert!(!shown.contains("course.toml") && !shown.contains("sources"), "{shown}");
}

#[test]
fn should_create_the_course_and_ask_for_documents_first() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    assert!(base.path().join("Moodle Craft/Economía/sources").is_dir());
    assert_eq!(app.step(), Step::Documents);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Paso 1 de 5") && shown.contains("Tus documentos"), "{shown}");
    assert!(shown.contains("Elegir documentos"), "{shown}");
}

#[test]
fn should_move_to_connecting_claude_by_itself_when_documents_arrive() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    let loose = tempfile::tempdir().unwrap();
    assert_eq!(app.add_documents(&[a_pdf(loose.path())]), 1);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Paso 2 de 5") && shown.contains("Conectar con Claude"), "{shown}");
    assert!(shown.contains("Documentos añadidos: 1"), "{shown}");
}

#[test]
fn should_give_the_phrase_to_say_once_claude_is_connected() {
    let base = tempfile::tempdir().unwrap();
    let claude = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path()).with_claude_config(Some(connected_claude(claude.path())));
    app.add_documents(&[a_pdf(base.path())]);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Paso 3 de 5") && shown.contains("Pídele a Claude el curso"), "{shown}");
    assert!(shown.contains("Prepara el curso con los documentos"), "{shown}");
    assert!(shown.contains("Copiar la frase"), "{shown}");
}

#[test]
fn should_let_the_person_go_on_when_she_uses_another_ai_program() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    app.perform(&egui::Context::default(), Action::SkipConnect);
    assert_eq!(app.step(), Step::AskCourse);
}

#[test]
fn should_show_the_structure_to_review_when_claude_leaves_one() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    let folder = base.path().join("Moodle Craft/Economía");
    fs::write(folder.join("course.draft.toml"), "name = \"Economía\"\ntotal_points = 100\noutcomes = []\nsources = []\nmodules = []\nrubrics = []\n").unwrap();
    app.force_poll();
    let shown = shown_text(&mut app);
    assert!(shown.contains("Paso 3 de 5") && shown.contains("Revisa la estructura del curso"), "{shown}");
    assert!(shown.contains("Aceptar"), "{shown}");
}

#[test]
fn should_go_straight_to_building_when_an_existing_course_is_opened_and_say_which_course() {
    let dir = mini_copy();
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    assert_eq!(app.step(), Step::Build);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Mini course") && shown.contains("Crear el archivo para Moodle"), "{shown}");
}

#[test]
fn should_say_the_course_is_ready_and_how_to_upload_it_after_building() {
    let dir = mini_copy();
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    app.build_course();
    assert_eq!(app.step(), Step::Done);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Tu curso está listo") && shown.contains("Restaurar"), "{shown}");
    assert!(shown.contains("course.mbz"), "{shown}");
}

#[test]
fn should_hide_the_tabs_in_the_guide_and_offer_a_way_back_from_the_detailed_view() {
    let dir = mini_copy();
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    let guide = shown_text(&mut app);
    assert!(!guide.contains("Fuentes") && !guide.contains("Preguntas"), "{guide}");
    app.perform(&egui::Context::default(), Action::OpenTab("Preguntas"));
    let detail = shown_text(&mut app);
    assert!(detail.contains("Fuentes") && detail.contains("Volver a la guía"), "{detail}");
    app.perform(&egui::Context::default(), Action::ShowGuide);
    assert!(shown_text(&mut app).contains("Paso 5 de 5"));
}

#[test]
fn should_go_back_to_the_start_when_asked() {
    let dir = mini_copy();
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    app.perform(&egui::Context::default(), Action::Home);
    assert!(shown_text(&mut app).contains("Crear un curso a partir de mis documentos"));
}

#[test]
fn should_refuse_an_empty_course_name_without_creating_anything() {
    let base = tempfile::tempdir().unwrap();
    let mut app = App::new(None).with_documents_base(base.path().to_path_buf());
    assert!(app.create_course("  ").is_err());
    assert!(!base.path().join("Moodle Craft").exists());
}
