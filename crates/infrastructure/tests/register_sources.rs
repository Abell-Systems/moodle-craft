use std::path::{Path, PathBuf};

use moodle_craft_infrastructure::{load_course, register_new_sources};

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

#[test]
fn should_register_a_new_document_with_a_plain_id_and_leave_the_others_alone() {
    let (dir, course) = course();
    std::fs::write(dir.path().join("sources/Apuntes del Tema 3 (v2).pdf"), b"%PDF").unwrap();
    std::fs::write(dir.path().join("sources/notes.tmp"), b"x").unwrap();
    let added = register_new_sources(&course, "2026-12-24");
    assert_eq!(added, ["apuntes-del-tema-3-v2"]);
    let loaded = load_course(&course).unwrap();
    assert_eq!(loaded.sources.len(), 3);
    let s = loaded.sources.iter().find(|s| s.id == "apuntes-del-tema-3-v2").unwrap();
    assert_eq!((s.file.as_str(), s.version.as_str()), ("sources/Apuntes del Tema 3 (v2).pdf", "2026-12-24"));
}

#[test]
fn should_register_nothing_twice_and_keep_ids_unique() {
    let (dir, course) = course();
    std::fs::write(dir.path().join("sources/convention-2026.docx"), b"x").unwrap();
    assert_eq!(register_new_sources(&course, "2026-12-24"), ["convention-2026-2"]);
    assert!(register_new_sources(&course, "2026-12-24").is_empty());
}

#[test]
fn should_do_nothing_when_there_is_no_course_yet() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("sources")).unwrap();
    std::fs::write(dir.path().join("sources/a.pdf"), b"x").unwrap();
    assert!(register_new_sources(&dir.path().join("course.toml"), "2026-12-24").is_empty());
}
