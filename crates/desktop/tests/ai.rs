use std::fs;
use std::path::Path;

use moodle_craft_desktop::ai::{accept_draft, connect_claude_desktop, connect_snippet, discard_draft, read_draft, stamp};
use moodle_craft_domain::Level;

const DRAFT: &str = r#"
name = "Economía"
total_points = 100
outcomes = ["LO1"]

[[sources]]
id = "tema1"
file = "sources/tema1.md"
version = "2026"
status = "current"

[[modules]]
id = "m1"
name = "Mercados"
hours = 20
points = 100

[[modules.units]]
id = "1.1"
title = "Oferta y demanda"
outcomes = ["LO1"]
evidence_for = ["Análisis"]

[[rubrics]]
id = "r1"
name = "Rúbrica 1"
module = "m1"

[[rubrics.criteria]]
name = "Análisis"
points = 100
"#;

fn folder_with_draft(text: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    fs::write(dir.path().join("sources/tema1.md"), "**Art. 1.** La oferta crece.\n").unwrap();
    fs::write(dir.path().join("course.draft.toml"), text).unwrap();
    dir
}

#[test]
fn should_summarise_the_draft_in_spanish_rows() {
    let dir = folder_with_draft(DRAFT);
    let row = read_draft(dir.path()).unwrap().unwrap();
    assert_eq!((row.name.as_str(), row.total_points.as_str(), row.errors), ("Economía", "100", 0));
    assert_eq!(row.modules[0].units, 1);
}

#[test]
fn should_show_the_errors_of_a_draft_errors_first() {
    let dir = folder_with_draft(&DRAFT.replace("total_points = 100", "total_points = 90"));
    let row = read_draft(dir.path()).unwrap().unwrap();
    assert!(row.errors >= 1);
    assert_eq!(row.issues[0].level, Level::Error);
}

#[test]
fn should_say_there_is_no_draft_when_the_folder_has_none() {
    assert!(read_draft(tempfile::tempdir().unwrap().path()).is_none());
}

#[test]
fn should_report_an_unreadable_draft_instead_of_panicking() {
    let dir = folder_with_draft("esto no es toml [");
    assert!(read_draft(dir.path()).unwrap().is_err());
}

#[test]
fn should_accept_the_draft_and_discard_another_one() {
    let dir = folder_with_draft(DRAFT);
    assert!(accept_draft(dir.path(), "").unwrap_err().contains("tu nombre"));
    accept_draft(dir.path(), "Ana").unwrap();
    assert!(dir.path().join("course.toml").is_file());
    assert!(read_draft(dir.path()).is_none());
    fs::write(dir.path().join("course.draft.toml"), DRAFT).unwrap();
    discard_draft(dir.path()).unwrap();
    assert!(read_draft(dir.path()).is_none());
}

#[test]
fn should_notice_a_proposal_written_while_the_window_is_open() {
    let dir = folder_with_draft(DRAFT);
    let before = stamp(dir.path());
    assert_eq!(before, stamp(dir.path()));
    fs::create_dir_all(dir.path().join("proposals")).unwrap();
    fs::write(dir.path().join("proposals/a.toml"), "id = \"a\"").unwrap();
    assert_ne!(before, stamp(dir.path()));
}

#[test]
fn should_not_read_a_half_written_proposal() {
    let dir = folder_with_draft(DRAFT);
    fs::create_dir_all(dir.path().join("proposals")).unwrap();
    let before = stamp(dir.path());
    fs::write(dir.path().join("proposals/a.toml.tmp"), "id = ").unwrap();
    assert_eq!(before, stamp(dir.path()));
}

#[test]
fn should_write_a_connection_snippet_a_client_can_parse_even_with_windows_paths() {
    let snippet = connect_snippet(Path::new(r"C:\Program Files\Moodle Craft\moodle-craft-mcp.exe"));
    let json: serde_json::Value = serde_json::from_str(&snippet).unwrap();
    let server = &json["mcpServers"]["moodle-craft"];
    assert_eq!(server["command"], r"C:\Program Files\Moodle Craft\moodle-craft-mcp.exe");
    assert_eq!(server["args"].as_array().unwrap().len(), 0, "the server follows the window, so no folder is baked in");
}

const PROGRAM: &str = r"C:\Program Files\Moodle Craft\moodle-craft-mcp.exe";

fn claude_folder() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Claude").join("claude_desktop_config.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    (dir, file)
}

fn read_json(file: &Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(file).unwrap()).unwrap()
}

#[test]
fn should_create_the_claude_config_when_the_folder_exists_but_the_file_does_not() {
    let (_dir, file) = claude_folder();
    let message = connect_claude_desktop(&file, Path::new(PROGRAM)).unwrap();
    assert!(message.contains("Cierra Claude"), "{message}");
    assert_eq!(read_json(&file)["mcpServers"]["moodle-craft"]["command"], PROGRAM);
}

#[test]
fn should_keep_everything_else_in_the_claude_config_and_back_it_up() {
    let (_dir, file) = claude_folder();
    let before = r#"{"theme":"dark","mcpServers":{"other":{"command":"x","args":["1"]}}}"#;
    fs::write(&file, before).unwrap();
    connect_claude_desktop(&file, Path::new(PROGRAM)).unwrap();
    let after = read_json(&file);
    assert_eq!(after["theme"], "dark");
    assert_eq!(after["mcpServers"]["other"]["args"][0], "1");
    assert_eq!(after["mcpServers"]["moodle-craft"]["command"], PROGRAM);
    assert_eq!(fs::read_to_string(file.with_extension("json.bak")).unwrap(), before);
}

#[test]
fn should_give_the_same_file_when_connecting_twice() {
    let (_dir, file) = claude_folder();
    connect_claude_desktop(&file, Path::new(PROGRAM)).unwrap();
    let once = fs::read_to_string(&file).unwrap();
    connect_claude_desktop(&file, Path::new(PROGRAM)).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), once);
}

#[test]
fn should_not_touch_a_claude_config_it_cannot_read() {
    let (_dir, file) = claude_folder();
    fs::write(&file, "{not json").unwrap();
    let err = connect_claude_desktop(&file, Path::new(PROGRAM)).unwrap_err();
    assert!(err.contains("no lo he tocado"), "{err}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "{not json");
}

#[test]
fn should_say_claude_is_not_installed_when_its_folder_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let err = connect_claude_desktop(&dir.path().join("Claude").join("claude_desktop_config.json"), Path::new(PROGRAM)).unwrap_err();
    assert!(err.contains("Claude Desktop"), "{err}");
    assert!(!dir.path().join("Claude").exists(), "must not invent Claude's folder");
}

#[test]
fn should_detect_whether_claude_desktop_already_has_moodle_craft() {
    use moodle_craft_desktop::ai::claude_connected;
    let (_dir, file) = claude_folder();
    assert!(!claude_connected(&file), "no file yet");
    fs::write(&file, r#"{"mcpServers":{"other":{"command":"x"}}}"#).unwrap();
    assert!(!claude_connected(&file));
    connect_claude_desktop(&file, Path::new(PROGRAM)).unwrap();
    assert!(claude_connected(&file));
    fs::write(&file, "{broken").unwrap();
    assert!(!claude_connected(&file));
}
