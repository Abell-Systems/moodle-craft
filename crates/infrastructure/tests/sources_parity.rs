//! Python is the reference for PPTX: the same course gives the same `validate` output and the same report.
mod common;

use std::path::Path;
use std::process::Command;

use common::office::{course_with_source, make_pptx, validate_and_report};

fn python(command: &str, course: &str, extra: &[&str]) -> Option<(i32, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new("python3").args(["-m", "moodle_craft", command, course]).args(extra).current_dir(root).output().ok()?;
    Some((out.status.code()?, String::from_utf8(out.stdout).ok()?.replace("\r\n", "\n")))
}

fn deck() -> Vec<u8> {
    make_pptx(&["Introducción", "La persona trabajadora tiene derecho a quince días naturales", "Cierre\ncon dos líneas"])
}

#[test]
fn should_print_the_same_validate_output_as_python_for_a_pptx_course() {
    for place in ["s2", "s9"] {
        let dir = tempfile::tempdir().unwrap();
        let course = course_with_source(dir.path(), "deck.pptx", &deck(), place);
        let Some((code, stdout)) = python("validate", &course, &[]) else {
            eprintln!("python3 not available: parity check skipped");
            return;
        };
        let ours = moodle_craft_infrastructure::run(&["validate".into(), course.clone()], "2026-12-22");
        assert_eq!((ours.code, ours.stdout), (code, stdout), "place {place}");
    }
}

#[test]
fn should_list_the_same_slides_as_python_when_reporting_a_pptx_course() {
    let dir = tempfile::tempdir().unwrap();
    let course = course_with_source(dir.path(), "deck.pptx", &deck(), "s2");
    let py_out = dir.path().join("py-report.md");
    let Some((0, _)) = python("report", &course, &["--out", py_out.to_str().unwrap()]) else {
        eprintln!("python3 not available (or failed): parity check skipped");
        return;
    };
    let python_report = std::fs::read_to_string(py_out).unwrap();
    let (_validate, ours) = validate_and_report(dir.path(), &course);
    let relevant = |report: &str| -> Vec<String> {
        report.lines().filter(|l| l.contains("Diapositiva") || l.contains("diapositiva") || l.starts_with("- convention-2026")).map(String::from).collect()
    };
    assert!(!relevant(&ours).is_empty(), "{ours}");
    assert_eq!(relevant(&ours), relevant(&python_report));
}
