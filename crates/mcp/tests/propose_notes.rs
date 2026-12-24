use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_mcp::tools::call;
use serde_json::{json, Value};

fn course() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    for f in ["course.toml", "sources/convention-2026.md", "sources/convention-2024.md"] {
        fs::copy(mini.join(f), dir.path().join(f)).unwrap();
    }
    let path = dir.path().join("course.toml");
    (dir, path)
}

fn notes(cite: &str) -> Value {
    json!({"id": "permisos", "model": "claude", "input": "convenio", "unit": "1.1", "title": "Permisos",
        "sections": [{"heading": "Matrimonio", "body": "Quince días.", "cites": [cite]}]})
}

#[test]
fn should_create_a_notes_proposal_when_every_cite_checks() {
    let (dir, course) = course();
    let msg = call("propose_notes", &notes("convention-2026#2#quince días naturales"), &course).unwrap();
    assert!(msg.contains("permisos") && msg.contains("pendiente"), "{msg}");
    assert!(dir.path().join("proposals/notes/permisos.toml").is_file());
}

#[test]
fn should_say_why_in_spanish_when_a_cite_is_not_in_the_source() {
    let (dir, course) = course();
    let err = call("propose_notes", &notes("convention-2026#2#algo inventado"), &course).unwrap_err();
    assert!(err.contains("no aparece"), "{err}");
    assert!(!dir.path().join("proposals").exists());
}

#[test]
fn should_refuse_an_unknown_field_when_proposing_notes() {
    let (_dir, course) = course();
    let mut args = notes("convention-2026#2#quince días naturales");
    args["approved"] = json!(true);
    assert!(call("propose_notes", &args, &course).unwrap_err().contains("approved"));
}

#[test]
fn should_keep_the_bullets_of_a_section_when_proposing_notes() {
    let (dir, course) = course();
    let mut args = notes("convention-2026#2#quince días naturales");
    args["sections"][0]["bullets"] = json!(["Quince días naturales"]);
    call("propose_notes", &args, &course).unwrap();
    let saved = std::fs::read_to_string(dir.path().join("proposals/notes/permisos.toml")).unwrap();
    assert!(saved.contains("Quince días naturales\"]") && saved.contains("bullets"), "{saved}");
}
