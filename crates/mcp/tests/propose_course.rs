use std::fs;
use std::path::PathBuf;

use moodle_craft_mcp::tools::call;
use serde_json::{Value, json};

struct Folder {
    dir: tempfile::TempDir,
    course: PathBuf,
}

fn folder() -> Folder {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    fs::write(dir.path().join("sources/tema1.md"), "**Art. 1.** La oferta crece cuando sube el precio.\n").unwrap();
    let course = dir.path().join("course.toml");
    Folder { dir, course }
}

fn skeleton() -> Value {
    json!({
        "name": "Economía", "total_points": 100, "outcomes": ["LO1"],
        "sources": [{"id": "tema1", "file": "sources/tema1.md", "version": "2026", "status": "current"}],
        "modules": [{"id": "m1", "name": "Mercados", "hours": 20, "points": 100,
            "units": [{"id": "1.1", "title": "Oferta y demanda", "outcomes": ["LO1"], "evidence_for": ["Análisis"]}]}],
        "rubrics": [{"id": "r1", "name": "Rúbrica 1", "module": "m1", "criteria": [{"name": "Análisis", "points": 100}]}]
    })
}

fn run(name: &str, args: Value, f: &Folder) -> Result<Value, String> {
    call(name, &args, &f.course).map(|t| serde_json::from_str(&t).unwrap_or(Value::String(t)))
}

#[test]
fn should_save_a_clean_draft_and_say_the_teacher_must_accept_it() {
    let f = folder();
    let v = run("propose_course_draft", skeleton(), &f).unwrap();
    assert_eq!(v["errors"], 0);
    let next = v["next"].as_str().unwrap();
    assert!(next.contains("acepte el borrador") && !next.contains("pestaña"), "{next}");
    assert!(f.dir.path().join("course.draft.toml").is_file());
    assert!(!f.course.exists());
    assert_eq!(run("get_course_draft", json!({}), &f).unwrap()["draft"]["name"], "Economía");
}

#[test]
fn should_report_points_that_do_not_add_up_so_the_ai_can_fix_them() {
    let f = folder();
    let mut s = skeleton();
    s["total_points"] = json!(90);
    let v = run("propose_course_draft", s, &f).unwrap();
    assert!(v["errors"].as_u64().unwrap() >= 1);
    assert!(v["next"].as_str().unwrap().contains("Corrige"));
}

#[test]
fn should_refuse_a_source_outside_the_sources_folder() {
    let f = folder();
    let mut s = skeleton();
    s["sources"][0]["file"] = json!("../secreto.md");
    assert!(run("propose_course_draft", s, &f).unwrap_err().contains("carpeta «sources»"));
}

#[test]
fn should_say_there_is_no_draft_when_there_is_none() {
    let f = folder();
    assert_eq!(run("get_course_draft", json!({}), &f).unwrap()["exists"], false);
}

#[test]
fn should_refuse_questions_until_the_teacher_has_accepted_a_course() {
    let f = folder();
    run("propose_course_draft", skeleton(), &f).unwrap();
    let args = json!({"id": "a", "model": "m", "input": "i", "prompt": "p", "answer": "a", "kind": "original", "unit": "1.1", "criterion": "Análisis"});
    assert!(run("propose_question", args, &f).unwrap_err().contains("aceptar primero el borrador"));
}

#[test]
fn should_not_let_any_tool_write_course_toml() {
    let f = folder();
    run("propose_course_draft", skeleton(), &f).unwrap();
    for (name, args) in [
        ("get_format_guide", json!({})), ("get_course", json!({})), ("list_source_files", json!({})), ("list_gaps", json!({})),
        ("list_proposals", json!({})), ("get_course_draft", json!({})), ("propose_course_draft", skeleton()),
        ("read_source", json!({"file": "sources/tema1.md"})), ("search_sources", json!({"text": "oferta"})),
        ("propose_question", json!({"id": "a", "model": "m", "input": "i"})), ("propose_notes", json!({"id": "a", "model": "m", "input": "i"})),
    ] {
        let _ = call(name, &args, &f.course);
        assert!(!f.course.exists(), "{name} created course.toml");
    }
}

#[test]
fn should_keep_the_unit_of_a_source_in_the_draft() {
    let f = folder();
    let mut course = skeleton();
    course["sources"][0]["unit"] = json!("1.1");
    run("propose_course_draft", course, &f).unwrap();
    let draft = moodle_craft_infrastructure::load_course(&f.dir.path().join("course.draft.toml")).unwrap();
    assert_eq!(draft.sources[0].unit.as_deref(), Some("1.1"));
    assert!(!draft.sources[0].student_visible, "only the teacher decides what the students see");
}
