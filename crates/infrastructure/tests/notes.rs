use std::path::{Path, PathBuf};

use moodle_craft_infrastructure::{approve_notes, list_notes, load_course, reject_notes, visible_files, write_notes_proposal};

fn course() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    std::fs::create_dir_all(dir.path().join("sources")).unwrap();
    for f in ["course.toml", "sources/convention-2026.md", "sources/convention-2024.md"] {
        std::fs::copy(mini.join(f), dir.path().join(f)).unwrap();
    }
    let path = dir.path().join("course.toml");
    (dir, path)
}

fn args(cite: &str) -> toml::Table {
    format!(
        "unit = \"1.1\"\ntitle = \"Permisos\"\n[[sections]]\nheading = \"Matrimonio\"\nbody = \"Quince días.\"\ncites = [\"{cite}\"]\n"
    )
    .parse()
    .unwrap()
}

const GOOD: &str = "convention-2026#2#quince días naturales";

#[test]
fn should_write_a_pending_proposal_when_every_cite_checks() {
    let (dir, course) = course();
    let file = write_notes_proposal(&course, "permisos", "claude", "convenio", &args(GOOD), "2026-12-23").unwrap();
    assert_eq!(file, dir.path().join("proposals/notes/permisos.toml"));
    assert_eq!(list_notes(dir.path()), [file]);
}

#[test]
fn should_refuse_a_note_citing_text_that_is_not_in_the_source() {
    let (dir, course) = course();
    let err = write_notes_proposal(&course, "permisos", "claude", "convenio", &args("convention-2026#2#texto que no está"), "2026-12-23").unwrap_err();
    assert!(err.0.contains("no aparece"), "{}", err.0);
    assert!(list_notes(dir.path()).is_empty());
}

#[test]
fn should_refuse_a_note_with_a_section_without_cite() {
    let (_dir, course) = course();
    let mut a = args(GOOD);
    a["sections"].as_array_mut().unwrap()[0].as_table_mut().unwrap().insert("cites".into(), toml::Value::Array(vec![]));
    let err = write_notes_proposal(&course, "permisos", "claude", "convenio", &a, "2026-12-23").unwrap_err();
    assert!(err.0.contains("no cita"), "{}", err.0);
}

#[test]
fn should_publish_the_docx_and_register_it_visible_in_its_unit_when_approved() {
    let (dir, course) = course();
    let file = write_notes_proposal(&course, "permisos", "claude", "convenio", &args(GOOD), "2026-12-23").unwrap();
    approve_notes(&course, &file, "Lydia", "2026-12-24").unwrap();
    assert!(dir.path().join("materials/permisos.docx").is_file());
    let loaded = load_course(&course).unwrap();
    let source = loaded.sources.iter().find(|s| s.id == "permisos").unwrap();
    assert_eq!((source.file.as_str(), source.unit.as_deref(), source.student_visible), ("materials/permisos.docx", Some("1.1"), true));
    assert_eq!(visible_files(dir.path()), ["materials/permisos.docx"]);
    assert!(std::fs::read_to_string(&file).unwrap().contains("status = \"approved\""));
    // a second approval is refused
    assert!(approve_notes(&course, &file, "Lydia", "2026-12-24").is_err());
}

#[test]
fn should_not_touch_the_course_when_rejected() {
    let (dir, course) = course();
    let before = std::fs::read(&course).unwrap();
    let file = write_notes_proposal(&course, "permisos", "claude", "convenio", &args(GOOD), "2026-12-23").unwrap();
    reject_notes(&file).unwrap();
    assert_eq!(std::fs::read(&course).unwrap(), before);
    assert!(!dir.path().join("materials").exists());
    assert!(std::fs::read_to_string(&file).unwrap().contains("status = \"rejected\""));
}

fn with_bullets(bullets: &[&str]) -> toml::Table {
    let mut a = args(GOOD);
    let list = bullets.iter().map(|b| toml::Value::String(b.to_string())).collect();
    a["sections"].as_array_mut().unwrap()[0].as_table_mut().unwrap().insert("bullets".into(), toml::Value::Array(list));
    a
}

#[test]
fn should_publish_visible_slides_next_to_the_notes_when_a_section_has_bullets() {
    let (dir, course) = course();
    let file = write_notes_proposal(&course, "permisos", "claude", "convenio", &with_bullets(&["Quince días"]), "2026-12-23").unwrap();
    approve_notes(&course, &file, "Lydia", "2026-12-24").unwrap();
    assert!(dir.path().join("materials/permisos-slides.pptx").is_file());
    let loaded = load_course(&course).unwrap();
    let slides = loaded.sources.iter().find(|s| s.id == "permisos-slides").unwrap();
    assert_eq!((slides.file.as_str(), slides.unit.as_deref(), slides.student_visible), ("materials/permisos-slides.pptx", Some("1.1"), true));
    assert_eq!(visible_files(dir.path()), ["materials/permisos-slides.pptx", "materials/permisos.docx"]);
}

#[test]
fn should_publish_no_slides_when_no_section_has_bullets() {
    let (dir, course) = course();
    let file = write_notes_proposal(&course, "permisos", "claude", "convenio", &args(GOOD), "2026-12-23").unwrap();
    approve_notes(&course, &file, "Lydia", "2026-12-24").unwrap();
    assert!(!dir.path().join("materials/permisos-slides.pptx").exists());
}

#[test]
fn should_refuse_blank_too_many_or_too_long_bullets() {
    let (_dir, course) = course();
    let long = "x".repeat(161);
    for (bullets, reason) in [(vec![" "], "vacía"), (vec!["a"; 7], "6 viñetas"), (vec![long.as_str()], "160")] {
        let err = write_notes_proposal(&course, "permisos", "claude", "convenio", &with_bullets(&bullets), "2026-12-23").unwrap_err();
        assert!(err.0.contains(reason), "{reason}: {}", err.0);
    }
}
