//! Without a folder argument the server follows the course open in the Moodle Craft window.

use std::fs;
use std::io::Cursor;
use std::path::Path;

use moodle_craft_infrastructure::save_current_course;
use moodle_craft_mcp::serve_current;
use serde_json::{Value, json};

fn request(id: i64, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

fn run(config: &Path, lines: &[String]) -> Vec<Value> {
    let mut out = Vec::new();
    serve_current(Cursor::new(lines.join("\n") + "\n"), &mut out, config).unwrap();
    String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn text(v: &Value) -> String {
    v["result"]["content"][0]["text"].as_str().unwrap().to_string()
}

fn mini_course(into: &Path) -> std::path::PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    fs::create_dir_all(into.join("sources")).unwrap();
    for f in ["course.toml", "sources/convention-2026.md", "sources/convention-2024.md"] {
        fs::copy(src.join(f), into.join(f)).unwrap();
    }
    into.join("course.toml")
}

#[test]
fn should_work_on_the_course_open_in_the_window_when_no_folder_was_given() {
    let config = tempfile::tempdir().unwrap();
    let course = mini_course(&config.path().join("curso"));
    save_current_course(config.path(), &course);
    let out = run(config.path(), &[request(1, "tools/call", json!({"name": "get_course", "arguments": {}}))]);
    assert!(text(&out[0]).contains("\"exists\": true"), "{}", text(&out[0]));
}

#[test]
fn should_follow_the_window_when_another_course_is_opened_between_two_requests() {
    let config = tempfile::tempdir().unwrap();
    let first = mini_course(&config.path().join("uno"));
    let second = config.path().join("dos").join("course.toml");
    fs::create_dir_all(second.parent().unwrap()).unwrap();
    save_current_course(config.path(), &first);
    // The server is one long-lived process: the pointer changes while it runs.
    let (reader, writer) = (config.path().to_path_buf(), second.clone());
    let get = request(1, "tools/call", json!({"name": "get_course", "arguments": {}}));
    let mut out = Vec::new();
    let input = Cursor::new(format!("{get}\n"));
    serve_current(input, &mut out, &reader).unwrap();
    save_current_course(&reader, &writer);
    let input = Cursor::new(format!("{get}\n"));
    serve_current(input, &mut out, &reader).unwrap();
    let lines: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert!(text(&lines[0]).contains("\"exists\": true"));
    assert!(text(&lines[1]).contains("\"exists\": false"));
}

#[test]
fn should_tell_the_ai_to_open_a_course_in_the_window_when_none_is_open() {
    let config = tempfile::tempdir().unwrap();
    let out = run(config.path(), &[request(1, "tools/call", json!({"name": "get_course", "arguments": {}}))]);
    assert_eq!(out[0]["result"]["isError"], true);
    assert!(text(&out[0]).contains("ningún curso abierto"), "{}", text(&out[0]));
}

#[test]
fn should_still_answer_the_handshake_when_no_course_is_open() {
    let config = tempfile::tempdir().unwrap();
    let out = run(config.path(), &[request(1, "initialize", json!({"protocolVersion": "2025-06-18"})), request(2, "tools/list", json!({}))]);
    assert_eq!(out[0]["result"]["serverInfo"]["name"], "moodle-craft");
    assert!(out[1]["result"]["tools"].as_array().unwrap().len() >= 10);
}

#[test]
fn should_hand_the_skill_to_the_ai_as_instructions_when_it_connects() {
    let config = tempfile::tempdir().unwrap();
    let out = run(config.path(), &[request(1, "initialize", json!({}))]);
    let instructions = out[0]["result"]["instructions"].as_str().unwrap();
    assert!(instructions.contains("Drafting a course with Moodle Craft"), "{instructions}");
    assert!(!instructions.starts_with("---"), "the frontmatter is for skill loaders, not for the AI");
}

#[test]
fn should_leave_a_trace_for_the_window_when_claude_connects_and_calls_a_tool() {
    let config = tempfile::tempdir().unwrap();
    run(config.path(), &[request(1, "initialize", json!({"protocolVersion": "2025-06-18"}))]);
    let seen = moodle_craft_infrastructure::claude_activity(config.path());
    assert!(seen.connected.is_some() && seen.called.is_none());
    run(config.path(), &[request(2, "tools/call", json!({"name": "get_course", "arguments": {}}))]);
    assert!(moodle_craft_infrastructure::claude_activity(config.path()).called.is_some());
}
