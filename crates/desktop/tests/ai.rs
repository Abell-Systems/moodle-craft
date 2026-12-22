use std::fs;
use std::path::Path;

use moodle_craft_desktop::ai::{accept_draft, connect_snippet, discard_draft, read_draft, stamp};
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
    let snippet = connect_snippet(Path::new(r"C:\Program Files\Moodle Craft\moodle-craft-mcp.exe"), Path::new(r"C:\Users\Ana\Curso ñandú"));
    let json: serde_json::Value = serde_json::from_str(&snippet).unwrap();
    let server = &json["mcpServers"]["moodle-craft"];
    assert_eq!(server["command"], r"C:\Program Files\Moodle Craft\moodle-craft-mcp.exe");
    assert_eq!(server["args"][0], r"C:\Users\Ana\Curso ñandú");
}
