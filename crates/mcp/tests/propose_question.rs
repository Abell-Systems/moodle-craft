use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_mcp::tools::{call, list};
use serde_json::{Value, json};

struct Course {
    dir: tempfile::TempDir,
    file: PathBuf,
}

fn mini() -> Course {
    let dir = tempfile::tempdir().unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    for f in ["course.toml", "sources/convention-2026.md", "sources/convention-2024.md"] {
        fs::copy(src.join(f), dir.path().join(f)).unwrap();
    }
    let file = dir.path().join("course.toml");
    Course { dir, file }
}

fn base(id: &str) -> Value {
    json!({"id": id, "model": "claude-opus-5-5", "input": "convenio, artículo 3", "prompt": "¿Cuántos días de vacaciones hay?",
           "answer": "30 días naturales", "kind": "normal", "unit": "1.1", "criterion": "Citas y fuentes",
           "checks": ["convention-2026#3#treinta días naturales"]})
}

fn with(mut v: Value, extra: Value) -> Value {
    v.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    v
}

fn propose(c: &Course, args: &Value) -> Result<String, String> {
    call("propose_question", args, &c.file)
}

#[test]
fn should_write_a_pending_proposal_when_the_question_passes_every_check() {
    let c = mini();
    let msg = propose(&c, &base("vacaciones")).unwrap();
    assert!(msg.contains("pendiente de revisión"), "{msg}");
    assert!(c.dir.path().join("proposals/vacaciones.toml").is_file());
}

#[test]
fn should_accept_every_question_type() {
    let c = mini();
    let cases = [
        ("essay", json!({"type": "essay"})),
        ("short", json!({"type": "shortanswer", "accept": ["*30*", "*treinta*"]})),
        ("multi", json!({"type": "multichoice", "options": ["15", "30", "45"], "correct": 2})),
        ("tf", json!({"type": "truefalse", "correct": true})),
        ("num", json!({"type": "numerical", "value": 30, "tolerance": 0.5})),
        ("calc", json!({"type": "calculated", "prompt": "Con {days} días, ¿cuántos suman?", "formula": "{days} * 2", "variables": {"days": [10, 20]}, "decimals": 0, "items": 5, "checks": [], "kind": "original"})),
    ];
    for (id, extra) in cases {
        propose(&c, &with(base(id), extra)).unwrap_or_else(|e| panic!("{id}: {e}"));
    }
    let listed: Value = serde_json::from_str(&call("list_proposals", &json!({}), &c.file).unwrap()).unwrap();
    assert_eq!(listed["proposals"].as_array().unwrap().len(), 6);
}

#[test]
fn should_refuse_and_write_nothing_when_the_fragment_is_not_in_the_place() {
    let c = mini();
    let e = propose(&c, &with(base("x"), json!({"checks": ["convention-2026#3#esto no está"]}))).unwrap_err();
    assert!(e.contains("no pasa las verificaciones"), "{e}");
    assert!(!c.dir.path().join("proposals").exists());
}

#[test]
fn should_refuse_a_field_it_does_not_know_instead_of_dropping_it() {
    let c = mini();
    let e = propose(&c, &with(base("x"), json!({"corect": 2}))).unwrap_err();
    assert!(e.contains("«corect»"), "{e}");
}

#[test]
fn should_refuse_an_id_that_already_exists_and_a_path_in_the_id() {
    let c = mini();
    propose(&c, &base("a")).unwrap();
    assert!(propose(&c, &base("a")).unwrap_err().contains("Ya existe"));
    assert!(propose(&c, &base("../a")).unwrap_err().contains("solo puede llevar"));
}

#[test]
fn should_keep_serving_after_500_proposals_in_a_row() {
    let c = mini();
    for i in 0..500 {
        propose(&c, &base(&format!("q{i}"))).unwrap();
    }
    let rows: Value = serde_json::from_str(&call("list_proposals", &json!({}), &c.file).unwrap()).unwrap();
    assert_eq!(rows["proposals"].as_array().unwrap().len(), 500);
    assert!(propose(&c, &base("q0")).is_err());
}

#[test]
fn should_have_no_tool_that_approves_builds_or_deletes() {
    let names: Vec<String> = list().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
    let mut expected = ["get_format_guide", "get_course", "list_source_files", "read_source", "search_sources", "list_gaps", "propose_question", "list_proposals", "propose_course_draft", "get_course_draft", "propose_notes"];
    expected.sort_unstable();
    let mut got = names.clone();
    got.sort_unstable();
    assert_eq!(got, expected, "tool set changed: {names:?}");
}
