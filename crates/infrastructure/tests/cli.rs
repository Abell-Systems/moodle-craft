use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use moodle_craft_infrastructure::{load_course, load_proposal, run};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

struct Course {
    dir: tempfile::TempDir,
    course: PathBuf,
}

fn mini() -> Course {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&root().join("crates/infrastructure/tests/fixtures/mini"), &dir.path().join("course"));
    let course = dir.path().join("course/course.toml");
    Course { dir, course }
}

fn craft(args: &[&str]) -> moodle_craft_infrastructure::Outcome {
    run(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>(), "2026-12-22")
}

fn p(path: &Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn should_exit_0_when_all_checks_pass() {
    let c = mini();
    let out = craft(&["validate", p(&c.course)]);
    assert_eq!((out.code, out.stdout.as_str()), (0, "0 error(es), 0 aviso(s).\n"));
}

#[test]
fn should_exit_1_and_list_codes_when_there_are_errors() {
    let c = mini();
    let text = fs::read_to_string(&c.course).unwrap().replace("quince días naturales", "veinte días");
    fs::write(&c.course, text).unwrap();
    let out = craft(&["validate", p(&c.course)]);
    assert_eq!(out.code, 1);
    assert!(out.stdout.contains("ERROR V003 (question:1): "), "{}", out.stdout);
    assert!(out.stdout.ends_with("1 error(es), 0 aviso(s).\n"));
}

#[test]
fn should_exit_1_with_error_line_when_course_is_unreadable() {
    let c = mini();
    let out = craft(&["validate", p(&c.dir.path().join("nope.toml"))]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.starts_with("ERROR: ") && out.stderr.contains("nope.toml"), "{}", out.stderr);
}

#[test]
fn should_exit_2_when_usage_is_wrong() {
    let c = mini();
    assert_eq!(craft(&["bogus"]).code, 2);
    assert_eq!(craft(&[]).code, 2);
    assert_eq!(craft(&["bank", p(&c.course)]).code, 2); // no --out
    assert_eq!(craft(&["validate", p(&c.course), "--out", "x"]).code, 2);
    assert_eq!(craft(&["approve", p(&c.course), "--by", "L"]).code, 2); // no proposal
}

#[test]
fn should_write_bank_report_and_package_files_when_asked() {
    let c = mini();
    let dir = c.dir.path();
    for (command, name, starts) in [("bank", "bank.xml", "<?xml"), ("report", "report.md", "# Informe de auditoría")] {
        let out = dir.join(name);
        assert_eq!(craft(&[command, p(&c.course), "--out", p(&out)]).code, 0, "{command}");
        assert!(fs::read_to_string(&out).unwrap().starts_with(starts), "{command}");
    }
    let mbz = dir.join("course.mbz");
    assert_eq!(craft(&["mbz", p(&c.course), "--out", p(&mbz)]).code, 0);
    assert_eq!(&fs::read(&mbz).unwrap()[..2], &[0x1f, 0x8b]); // gzip
}

#[test]
fn should_create_a_template_that_load_proposal_can_read_and_then_refuse_to_overwrite_it() {
    let c = mini();
    let out = c.dir.path().join("proposals");
    let args = ["new-question", p(&c.course), "--id", "p1", "--out", p(&out)];
    let first = craft(&args);
    assert_eq!(first.code, 0, "{}", first.stderr);
    assert!(first.stdout.starts_with("Plantilla creada en "));
    assert_eq!(load_proposal(&out.join("p1.toml")).unwrap().id, "p1");
    assert_eq!(craft(&args).code, 1);
}

#[test]
fn should_approve_a_proposal_and_say_so() {
    let c = mini();
    let proposal = c.dir.path().join("p1.toml");
    fs::write(
        &proposal,
        "id = \"p1\"\nmodel = \"m\"\ndate = \"2026-12-20\"\ninput = \"i\"\nstatus = \"proposed\"\n\n[question]\nn = 4\nprompt = \"p\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"Citas y fuentes\"\nchecks = [\"convention-2026#3#treinta días naturales\"]\n",
    )
    .unwrap();
    let out = craft(&["approve", p(&c.course), p(&proposal), "--by", "Ana"]);
    assert_eq!((out.code, out.stdout.as_str()), (0, "Pregunta añadida al curso.\n"), "{}", out.stderr);
    let q = load_course(&c.course).unwrap().questions.pop().unwrap();
    assert_eq!((q.approved_by.as_str(), q.approval_date.as_str()), ("Ana", "2026-12-22")); // the default date
}

fn python_validate(course: &Path) -> Option<(i32, String)> {
    let out = Command::new("python3").args(["-m", "moodle_craft", "validate"]).arg(course).current_dir(root()).output().ok()?;
    Some((out.status.code()?, String::from_utf8(out.stdout).ok()?.replace("\r\n", "\n")))
}

#[test]
fn should_print_same_validate_output_as_python_when_run_on_mini_atlantica_and_a_broken_course() {
    let c = mini();
    let broken = mini();
    let text = fs::read_to_string(&broken.course).unwrap().replace("quince días naturales", "veinte días");
    fs::write(&broken.course, text).unwrap();
    let atlantica = root().join("examples/atlantica-studio/course.toml");
    for course in [&c.course, &broken.course, &atlantica] {
        let Some((code, stdout)) = python_validate(course) else {
            eprintln!("python3 not available: parity check skipped");
            return;
        };
        let ours = craft(&["validate", p(course)]);
        assert_eq!((ours.code, ours.stdout), (code, stdout), "{}", course.display());
    }
}
