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
fn should_list_the_documents_and_wait_for_continue_before_connecting_claude() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    let loose = tempfile::tempdir().unwrap();
    assert_eq!(app.add_documents(&[a_pdf(loose.path())]), 1);
    let waiting = shown_text(&mut app);
    assert!(waiting.contains("Paso 1 de 5") && waiting.contains("tema1.pdf") && waiting.contains("Quitar") && waiting.contains("Continuar"), "{waiting}");
    app.confirm_documents();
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
    app.confirm_documents();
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
    app.confirm_documents();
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

const PROPOSAL: &str = r#"id = "ID"
model = "claude-sonnet-5-5"
date = "2026-12-20"
input = "Artículo 3 del convenio"
status = "proposed"

[question]
n = N
prompt = "¿Cuántos días de vacaciones hay (ID)?"
kind = "normal"
answer = "30 días naturales"
unit = "1.1"
criterion = "Citas y fuentes"
checks = ["convention-2026#3#treinta días naturales"]
"#;

fn course_with_proposals(ids: &[&str]) -> (tempfile::TempDir, App) {
    let dir = mini_copy();
    fs::create_dir_all(dir.path().join("proposals")).unwrap();
    for (i, id) in ids.iter().enumerate() {
        fs::write(dir.path().join(format!("proposals/{id}.toml")), PROPOSAL.replace("ID", id).replace('N', &(10 + i).to_string())).unwrap();
    }
    let app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    (dir, app)
}

#[test]
fn should_show_one_question_at_a_time_with_its_passage_and_plain_buttons() {
    let (_dir, mut app) = course_with_proposals(&["p1", "p2"]);
    app.set_reviewer("Ana");
    assert_eq!(app.step(), Step::ReviewQuestions(2));
    let shown = shown_text(&mut app);
    assert!(shown.contains("Paso 4 de 5") && shown.contains("Pregunta 1 de 2"), "{shown}");
    assert!(shown.contains("¿Cuántos días de vacaciones hay (p1)?"), "{shown}");
    assert!(shown.contains("treinta días naturales"), "the quoted passage is shown: {shown}");
    for button in ["Está bien", "Dejar para luego", "Descartar", "Pedir un cambio"] {
        assert!(shown.contains(button), "{button} missing in {shown}");
    }
}

#[test]
fn should_ask_for_the_name_before_the_first_question() {
    let (_dir, mut app) = course_with_proposals(&["p1"]);
    let shown = shown_text(&mut app);
    assert!(shown.contains("escribe tu nombre"), "{shown}");
}

#[test]
fn should_add_the_question_to_the_course_and_show_the_next_when_it_is_approved() {
    let (dir, mut app) = course_with_proposals(&["p1", "p2"]);
    app.set_reviewer("Ana");
    app.approve_current();
    assert!(fs::read_to_string(dir.path().join("course.toml")).unwrap().contains("p1"), "approved question is in the course");
    assert_eq!(app.step(), Step::ReviewQuestions(1));
    assert!(shown_text(&mut app).contains("(p2)"));
}

#[test]
fn should_move_on_to_building_when_the_last_question_is_reviewed() {
    let (_dir, mut app) = course_with_proposals(&["p1"]);
    app.set_reviewer("Ana");
    app.discard_current();
    assert_eq!(app.step(), Step::Build);
}

#[test]
fn should_show_a_left_for_later_question_last_without_losing_it() {
    let (_dir, mut app) = course_with_proposals(&["p1", "p2"]);
    app.set_reviewer("Ana");
    app.later_current();
    assert!(shown_text(&mut app).contains("(p2)"));
    assert_eq!(app.step(), Step::ReviewQuestions(2));
}

#[test]
fn should_discard_and_hand_over_a_message_for_claude_when_a_change_is_asked() {
    let (dir, mut app) = course_with_proposals(&["p1"]);
    app.set_reviewer("Ana");
    let message = app.request_change("pon 28 días").unwrap();
    assert!(message.contains("p1") && message.contains("pon 28 días"), "{message}");
    assert!(fs::read_to_string(dir.path().join("proposals/p1.toml")).unwrap().contains("rejected"));
}

#[test]
fn should_not_approve_anything_without_a_name() {
    let (dir, mut app) = course_with_proposals(&["p1"]);
    app.approve_current();
    assert!(fs::read_to_string(dir.path().join("proposals/p1.toml")).unwrap().contains("proposed"));
    assert_eq!(app.step(), Step::ReviewQuestions(1));
}

#[test]
fn should_keep_asking_for_the_name_until_it_is_confirmed_when_it_is_being_typed() {
    let (_dir, mut app) = course_with_proposals(&["p1"]);
    app.type_reviewer("M");
    let shown = shown_text(&mut app);
    assert!(shown.contains("escribe tu nombre") && shown.contains("Empezar"), "the box stays while typing: {shown}");
    app.type_reviewer("María");
    app.confirm_reviewer();
    assert!(shown_text(&mut app).contains("(p1)"));
}

#[test]
fn should_not_start_the_review_when_the_typed_name_is_empty() {
    let (_dir, mut app) = course_with_proposals(&["p1"]);
    app.type_reviewer("   ");
    app.confirm_reviewer();
    assert!(shown_text(&mut app).contains("escribe tu nombre"));
}

#[test]
fn should_remind_about_the_restart_and_the_permission_every_time_claude_is_asked() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = new_course(dir.path());
    app.add_documents(&[a_pdf(dir.path())]);
    app.confirm_documents();
    let claude = connected_claude(dir.path());
    let mut app = app.with_claude_config(Some(claude));
    assert_eq!(app.step(), Step::AskCourse);
    let shown = shown_text(&mut app);
    assert!(shown.contains("ciérralo del todo") && shown.contains("Permitir"), "{shown}");
}

#[test]
fn should_say_a_change_is_awaited_instead_of_offering_to_build_in_silence() {
    let (_dir, mut app) = course_with_proposals(&["p1"]);
    app.set_reviewer("Ana");
    app.request_change("pon 28 días").unwrap();
    assert_eq!(app.step(), Step::Build);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Has pedido un cambio de «p1»"), "{shown}");
}

#[test]
fn should_tell_the_person_what_stays_on_her_computer_on_the_home_screen() {
    let mut app = App::new(None).with_claude_config(None);
    assert!(shown_text(&mut app).contains("no envía nada a ningún sitio"));
}

#[test]
fn should_remove_a_document_the_person_added_by_mistake() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    let loose = tempfile::tempdir().unwrap();
    app.add_documents(&[a_pdf(loose.path())]);
    let file = base.path().join("Moodle Craft/Economía/sources/tema1.pdf");
    assert!(app.remove_document(&file));
    assert_eq!(app.step(), Step::Documents);
    assert!(!shown_text(&mut app).contains("Quitar"));
}

#[test]
fn should_pin_the_review_buttons_and_show_the_approve_shortcut() {
    let (_dir, mut app) = course_with_proposals(&["p1"]);
    app.set_reviewer("Ana");
    assert!(shown_text(&mut app).contains("Ctrl+Intro"));
}

fn waiting_for_claude(config: &Path) -> App {
    let dir = tempfile::tempdir().unwrap();
    let mut app = new_course(dir.path());
    app.add_documents(&[a_pdf(dir.path())]);
    app.confirm_documents();
    let claude = connected_claude(dir.path());
    std::mem::forget(dir);
    app.with_claude_config(Some(claude)).with_config_dir(config.to_path_buf())
}

#[test]
fn should_say_whether_claude_has_been_seen_while_waiting_for_it() {
    use moodle_craft_infrastructure::{note_claude, ClaudeSign};
    let config = tempfile::tempdir().unwrap();
    let mut app = waiting_for_claude(config.path());
    assert!(shown_text(&mut app).contains("Todavía no veo a Claude"));
    note_claude(config.path(), ClaudeSign::Connected);
    assert!(shown_text(&mut app).contains("Claude está conectado"));
    note_claude(config.path(), ClaudeSign::Called);
    assert!(shown_text(&mut app).contains("Claude está trabajando"));
}

#[test]
fn should_ignore_what_claude_did_before_the_app_was_opened() {
    use moodle_craft_infrastructure::{note_claude, ClaudeSign};
    let config = tempfile::tempdir().unwrap();
    let mut app = waiting_for_claude(config.path());
    note_claude(config.path(), ClaudeSign::Called);
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    fs::File::options().write(true).open(config.path().join("claude-called.txt")).unwrap().set_modified(old).unwrap();
    assert!(shown_text(&mut app).contains("Todavía no veo a Claude"));
}

#[test]
fn should_show_a_checkbox_for_each_added_document_unchecked_by_default() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Se muestra a los alumnos"), "{shown}");
    assert!(!app.is_visible("tema1.pdf"));
}

#[test]
fn should_mark_a_document_for_students_when_toggled_and_remember_it() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    app.toggle_visible("tema1.pdf");
    assert!(app.is_visible("tema1.pdf"));
    let folder = base.path().join("Moodle Craft/Economía");
    assert_eq!(moodle_craft_infrastructure::visible_files(&folder), ["sources/tema1.pdf"]);
    app.toggle_visible("tema1.pdf");
    assert!(!app.is_visible("tema1.pdf"));
}

#[test]
fn should_forget_the_mark_when_the_document_is_removed() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    app.toggle_visible("tema1.pdf");
    let file = base.path().join("Moodle Craft/Economía/sources/tema1.pdf");
    assert!(app.remove_document(&file));
    assert!(moodle_craft_infrastructure::visible_files(&base.path().join("Moodle Craft/Economía")).is_empty());
}

#[test]
fn should_tell_how_many_documents_go_to_the_students_on_the_build_step() {
    let dir = mini_copy();
    moodle_craft_infrastructure::set_visible(dir.path(), "sources/convention-2026.md", true);
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    assert_eq!(app.step(), Step::Build);
    let shown = shown_text(&mut app);
    assert!(shown.contains("1 documento para los alumnos"), "{shown}");
}

#[test]
fn should_let_the_teacher_choose_the_documents_for_the_students_on_the_build_step() {
    let dir = mini_copy();
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    assert_eq!(app.step(), Step::Build);
    assert!(shown_text(&mut app).contains("Se muestra a los alumnos"));
    app.toggle_visible("convention-2026.md");
    assert!(shown_text(&mut app).contains("1 documento para los alumnos"));
}

#[test]
fn should_add_a_video_link_and_show_it_in_the_list() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    app.add_link("Clase 1", "https://youtu.be/abc").unwrap();
    let shown = shown_text(&mut app);
    assert!(shown.contains("Enlaces de vídeo") && shown.contains("Clase 1"), "{shown}");
    assert_eq!(app.links().len(), 1);
}

#[test]
fn should_refuse_a_link_that_is_not_a_web_address_and_say_how_to_write_it() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    let error = app.add_link("x", "youtu.be/abc").unwrap_err();
    assert!(error.contains("https://"), "{error}");
    assert!(app.links().is_empty());
}

#[test]
fn should_remove_a_link() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_link("Clase 1", "https://youtu.be/abc").unwrap();
    app.remove_link("https://youtu.be/abc");
    assert!(app.links().is_empty());
}

#[test]
fn should_show_the_links_on_the_build_step_too() {
    let dir = mini_copy();
    moodle_craft_infrastructure::add_link(dir.path(), "Clase 1", "https://youtu.be/abc").unwrap();
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    assert_eq!(app.step(), Step::Build);
    assert!(shown_text(&mut app).contains("Clase 1"));
}

#[test]
fn should_mark_one_document_as_the_syllabus_when_toggled_and_unmark_the_previous() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    assert!(!app.is_syllabus("tema1.pdf"));
    app.toggle_syllabus("tema1.pdf");
    assert!(app.is_syllabus("tema1.pdf"));
    let folder = base.path().join("Moodle Craft/Economía");
    assert_eq!(moodle_craft_infrastructure::syllabus_file(&folder).as_deref(), Some("sources/tema1.pdf"));
    app.toggle_syllabus("tema1.pdf");
    assert!(!app.is_syllabus("tema1.pdf"));
}

#[test]
fn should_offer_the_syllabus_checkbox_when_documents_exist() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Es la guía docente"), "{shown}");
}

#[test]
fn should_forget_the_syllabus_mark_when_that_document_is_removed() {
    let base = tempfile::tempdir().unwrap();
    let mut app = new_course(base.path());
    app.add_documents(&[a_pdf(base.path())]);
    app.toggle_syllabus("tema1.pdf");
    assert!(app.remove_document(&base.path().join("Moodle Craft/Economía/sources/tema1.pdf")));
    assert_eq!(moodle_craft_infrastructure::syllabus_file(&base.path().join("Moodle Craft/Economía")), None);
}

fn course_with_notes() -> (tempfile::TempDir, App) {
    let dir = mini_copy();
    let notes: toml::Table = "unit = \"1.1\"\ntitle = \"Permisos y licencias\"\n[[sections]]\nheading = \"Matrimonio\"\nbody = \"Quince días de permiso.\"\ncites = [\"convention-2026#2#quince días naturales\"]\n".parse().unwrap();
    moodle_craft_infrastructure::write_notes_proposal(&dir.path().join("course.toml"), "permisos", "claude", "convenio", &notes, "2026-12-23").unwrap();
    let app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    (dir, app)
}

#[test]
fn should_show_the_waiting_notes_with_their_cited_passage() {
    let (_dir, mut app) = course_with_notes();
    app.set_reviewer("Ana");
    assert_eq!(app.step(), Step::ReviewNotes(1));
    let shown = shown_text(&mut app);
    for text in ["Permisos y licencias", "Matrimonio", "Quince días de permiso.", "quince días naturales", "Está bien"] {
        assert!(shown.contains(text), "{text} missing in {shown}");
    }
}

#[test]
fn should_name_the_unit_of_the_waiting_notes_by_its_title() {
    let (dir, _app) = course_with_notes();
    let path = dir.path().join("course.toml");
    let toml = fs::read_to_string(&path).unwrap().replace("title = \"Unit 1.1\"", "title = \"Tema 1. Permisos\"");
    fs::write(&path, toml).unwrap();
    let mut app = App::new(Some(path)).with_claude_config(None);
    app.set_reviewer("Ana");
    let shown = shown_text(&mut app);
    assert!(shown.contains("Tema 1. Permisos"), "{shown}");
    assert!(!shown.contains("Unidad 1.1"), "{shown}");
}

#[test]
fn should_publish_the_notes_to_the_students_when_approved_in_the_window() {
    let (dir, mut app) = course_with_notes();
    app.set_reviewer("Ana");
    app.approve_current_notes();
    assert!(dir.path().join("materials/permisos.docx").is_file());
    assert_eq!(moodle_craft_infrastructure::visible_files(dir.path()), ["materials/permisos.docx"]);
    assert_eq!(app.step(), Step::Build);
}

#[test]
fn should_leave_the_course_alone_when_the_notes_are_discarded() {
    let (dir, mut app) = course_with_notes();
    app.set_reviewer("Ana");
    app.discard_current_notes();
    assert!(!dir.path().join("materials").exists());
    assert_eq!(app.step(), Step::Build);
}

#[test]
fn should_register_a_document_added_to_an_open_course_without_a_new_draft() {
    let dir = mini_copy();
    let mut app = App::new(Some(dir.path().join("course.toml"))).with_claude_config(None);
    let loose = tempfile::tempdir().unwrap();
    assert_eq!(app.add_documents(&[a_pdf(loose.path())]), 1);
    app.force_poll();
    let course = fs::read_to_string(dir.path().join("course.toml")).unwrap();
    assert!(course.contains("id = \"tema1\"") && course.contains("file = \"sources/tema1.pdf\""), "{course}");
}
