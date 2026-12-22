use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_infrastructure::{load_proposal, write_proposal};

struct Setup {
    dir: tempfile::TempDir,
    course: PathBuf,
}

fn mini() -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    for f in ["course.toml", "sources/convention-2026.md", "sources/convention-2024.md"] {
        fs::copy(src.join(f), dir.path().join(f)).unwrap();
    }
    let course = dir.path().join("course.toml");
    Setup { dir, course }
}

fn question(extra: &str) -> toml::Table {
    format!(
        "prompt = \"¿Cuántos días de vacaciones hay?\"\nkind = \"normal\"\nanswer = \"30 días\"\nunit = \"1.1\"\ncriterion = \"Citas y fuentes\"\nchecks = [\"convention-2026#3#treinta días naturales\"]\n{extra}"
    )
    .parse()
    .unwrap()
}

fn write(s: &Setup, id: &str, q: &toml::Table) -> Result<PathBuf, String> {
    write_proposal(&s.course, id, "claude-opus-5-5", "Artículo 3", q, "2026-12-22").map_err(|e| e.0)
}

#[test]
fn should_write_a_pending_proposal_when_the_question_passes_every_check() {
    let s = mini();
    let path = write(&s, "vacaciones", &question("")).unwrap();
    let p = load_proposal(&path).unwrap();
    assert_eq!((p.status.as_str(), p.model.as_str(), p.date.as_str()), ("proposed", "claude-opus-5-5", "2026-12-22"));
    assert!(p.question.n > 0);
}

#[test]
fn should_refuse_and_write_nothing_when_the_fragment_is_not_in_the_place() {
    let s = mini();
    let mut q = question("");
    q.insert("checks".into(), toml::Value::Array(vec!["convention-2026#3#esto no está en el texto".to_string().into()]));
    let e = write(&s, "x", &q).unwrap_err();
    assert!(e.contains("verificaciones"), "{e}");
    assert!(!s.dir.path().join("proposals/x.toml").exists());
}

#[test]
fn should_refuse_when_the_unit_does_not_exist() {
    let s = mini();
    let mut q = question("");
    q.insert("unit".into(), "9.9".to_string().into());
    assert!(write(&s, "x", &q).is_err());
    assert!(!s.dir.path().join("proposals").join("x.toml").exists());
}

#[test]
fn should_refuse_an_id_that_already_exists() {
    let s = mini();
    write(&s, "a", &question("")).unwrap();
    let e = write(&s, "a", &question("")).unwrap_err();
    assert!(e.contains("Ya existe una propuesta"), "{e}");
}

#[test]
fn should_refuse_an_id_with_a_path_in_it() {
    let s = mini();
    for id in ["../x", "a/b", "A", "", "con espacio", "ñ"] {
        assert!(write(&s, id, &question("")).unwrap_err().contains("solo puede llevar"), "{id}");
    }
}

#[test]
fn should_assign_the_next_free_number_counting_pending_proposals() {
    let s = mini();
    let a = load_proposal(&write(&s, "a", &question("")).unwrap()).unwrap().question.n;
    let b = load_proposal(&write(&s, "b", &question("")).unwrap()).unwrap().question.n;
    assert_eq!(b, a + 1);
}

#[test]
fn should_require_the_model_and_the_input() {
    let s = mini();
    assert!(write_proposal(&s.course, "a", " ", "x", &question(""), "2026-12-22").is_err());
    assert!(write_proposal(&s.course, "a", "m", "", &question(""), "2026-12-22").is_err());
}

#[test]
fn should_leave_no_temporary_file_behind() {
    let s = mini();
    write(&s, "a", &question("")).unwrap();
    let names: Vec<String> = fs::read_dir(s.dir.path().join("proposals")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["a.toml"]);
}
