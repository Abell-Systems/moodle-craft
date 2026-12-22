//! Needs the local Moodle 5.1 (docker, `~/moodle-local`): run with `cargo test -p moodle-craft-infrastructure -- --ignored`.

use std::path::{Path, PathBuf};
use std::process::Command;

use moodle_craft_application::plan_course;
use moodle_craft_infrastructure::{load_course, write_mbz};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(program: &Path, args: &[&str]) -> (bool, String) {
    let output = Command::new(program).args(args).current_dir(root()).output().expect("program runs");
    (output.status.success(), String::from_utf8_lossy(&output.stdout).into_owned() + &String::from_utf8_lossy(&output.stderr))
}

fn oracle(args: &[&str]) -> (bool, String) {
    run(&root().join("scripts/moodle_oracle.sh"), args)
}

fn restore(file: &Path) -> String {
    let (ok, out) = oracle(&["restore", file.to_str().unwrap()]);
    let id = out.lines().last().unwrap_or_default().trim().to_string();
    assert!(ok && id.chars().all(|c| c.is_ascii_digit()) && !id.is_empty(), "restore failed: {out}");
    id
}

#[test]
#[ignore = "needs the local Moodle (docker)"]
fn should_restore_and_match_python_built_course_when_built_from_atlantica() {
    let course_file = root().join("examples/atlantica-studio/course.toml");
    // the reference: the Python + PHP build, which leaves its backup in moodle/build/course.mbz
    let (ok, out) = run(&root().join("moodle/build.sh"), &[course_file.to_str().unwrap()]);
    assert!(ok, "reference build failed: {out}");
    let reference = restore(&root().join("moodle/build/course.mbz"));

    let rust_file = tempfile::tempdir().unwrap().keep().join("rust.mbz");
    let course = load_course(&course_file).unwrap();
    write_mbz(&plan_course(&course), &rust_file).unwrap();
    let rust = restore(&rust_file);

    let (same, diff) = oracle(&["compare", &reference, &rust]);
    for id in [&reference, &rust] {
        oracle(&["delete", id]);
    }
    assert!(same, "the Rust-built course differs from the Python-built one:\n{diff}");
}
