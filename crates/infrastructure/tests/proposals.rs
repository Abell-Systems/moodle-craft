use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_domain::{QuestionBody, Variable};
use moodle_craft_infrastructure::{approve, load_course, load_proposal, new_question, parse_course, question_toml};

const PROPOSAL: &str = r#"id = "p1"
model = "claude-sonnet-5-5"
date = "2026-12-20"
input = "Artículo 3 del convenio"
status = "proposed"

[question]
n = 4
prompt = "¿Cuántos días de vacaciones hay?"
kind = "normal"
answer = "30 días naturales"
unit = "1.1"
criterion = "Citas y fuentes"
checks = ["convention-2026#3#treinta días naturales"]
"#;

const CHECKS: &str = "checks = [\"convention-2026#3#treinta días naturales\"]";

struct Setup {
    _dir: tempfile::TempDir,
    course: PathBuf,
    proposal: PathBuf,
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

fn setup_with(proposal: &str) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini"), &dir.path().join("course"));
    let proposal_path = dir.path().join("p1.toml");
    fs::write(&proposal_path, proposal).unwrap();
    Setup { course: dir.path().join("course/course.toml"), proposal: proposal_path, _dir: dir }
}

fn setup() -> Setup {
    setup_with(PROPOSAL)
}

fn approve_default(s: &Setup) -> Result<(), moodle_craft_domain::SpecError> {
    approve(&s.course, &s.proposal, "Ana", "2026-12-21")
}

#[test]
fn should_load_proposal_when_file_is_valid() {
    let p = load_proposal(&setup().proposal).unwrap();
    assert_eq!((p.id.as_str(), p.status.as_str(), p.question.n), ("p1", "proposed", 4));
    assert_eq!(p.question.origin, "proposal:p1");
}

#[test]
fn should_add_question_when_checks_pass() {
    let s = setup();
    approve_default(&s).unwrap();
    let q = load_course(&s.course).unwrap().questions.pop().unwrap();
    assert_eq!((q.n, q.origin.as_str()), (4, "proposal:p1"));
    assert_eq!(q.checks[0].fragment, "treinta días naturales");
}

#[test]
fn should_reject_and_leave_course_untouched_when_check_fails() {
    let s = setup_with(&PROPOSAL.replace("treinta días", "cuarenta días"));
    let before = fs::read(&s.course).unwrap();
    let err = approve_default(&s).unwrap_err();
    assert!(err.0.contains("V003"), "{err}");
    assert_eq!(fs::read(&s.course).unwrap(), before);
    assert!(fs::read_to_string(&s.proposal).unwrap().contains("status = \"proposed\""));
}

#[test]
fn should_keep_accept_and_approve_when_only_warnings_remain() {
    let s = setup_with(&PROPOSAL.replace("treinta días naturales\"]", "días\"]\naccept = [\"*30*\", \"*treinta*\"]"));
    approve_default(&s).unwrap();
    let q = load_course(&s.course).unwrap().questions.pop().unwrap();
    assert_eq!(q.body, QuestionBody::ShortAnswer { accept: vec!["*30*".into(), "*treinta*".into()] });
}

#[test]
fn should_copy_model_date_and_input_into_course_when_approving() {
    let s = setup();
    approve_default(&s).unwrap();
    let q = load_course(&s.course).unwrap().questions.pop().unwrap();
    assert_eq!(
        (q.model.as_str(), q.proposed_on.as_str(), q.input.as_str()),
        ("claude-sonnet-5-5", "2026-12-20", "Artículo 3 del convenio")
    );
}

#[test]
fn should_leave_course_byte_identical_when_proposal_cannot_be_marked_approved() {
    let s = setup();
    let before = fs::read(&s.course).unwrap();
    let writable = fs::metadata(&s.proposal).unwrap().permissions();
    let mut readonly = writable.clone();
    readonly.set_readonly(true);
    fs::set_permissions(&s.proposal, readonly).unwrap();
    let result = approve_default(&s);
    fs::set_permissions(&s.proposal, writable).unwrap();
    if result.is_ok() {
        return; // permissions are not enforced here (running as root)
    }
    assert_eq!(fs::read(&s.course).unwrap(), before);
}

#[test]
fn should_keep_type_and_options_when_approving_multiple_choice() {
    let s = setup_with(&PROPOSAL.replace(CHECKS, &format!("{CHECKS}\ntype = \"multichoice\"\noptions = [\"20\", \"30\"]\ncorrect = 2")));
    approve_default(&s).unwrap();
    let q = load_course(&s.course).unwrap().questions.pop().unwrap();
    assert_eq!(q.body, QuestionBody::MultipleChoice { options: vec!["20".into(), "30".into()], correct: 2 });
}

#[test]
fn should_keep_numerical_value_and_tolerance_when_approving() {
    let s = setup_with(&PROPOSAL.replace(CHECKS, &format!("{CHECKS}\ntype = \"numerical\"\nvalue = 30.0\ntolerance = 0.5")));
    approve_default(&s).unwrap();
    let q = load_course(&s.course).unwrap().questions.pop().unwrap();
    assert_eq!(q.body, QuestionBody::Numerical { value: 30.0, tolerance: 0.5 });
}

#[test]
fn should_keep_calculated_fields_when_approving() {
    let text = PROPOSAL.replace("¿Cuántos días de vacaciones hay?", "{a} días").replace(
        CHECKS,
        &format!("{CHECKS}\ntype = \"calculated\"\nformula = \"{{a}} * 2\"\nvariables = {{ a = [1, 5] }}\ndecimals = 0\nitems = 5\ntolerance = 0.01"),
    );
    let s = setup_with(&text);
    approve_default(&s).unwrap();
    let q = load_course(&s.course).unwrap().questions.pop().unwrap();
    assert_eq!(
        q.body,
        QuestionBody::Calculated {
            formula: "{a} * 2".into(),
            variables: vec![Variable { name: "a".into(), min: 1.0, max: 5.0 }],
            decimals: 0,
            items: 5,
            tolerance: 0.01
        }
    );
}

#[test]
fn should_record_approver_and_date_and_mark_proposal_approved() {
    let s = setup();
    approve_default(&s).unwrap();
    let q = load_course(&s.course).unwrap().questions.pop().unwrap();
    assert_eq!((q.approved_by.as_str(), q.approval_date.as_str()), ("Ana", "2026-12-21"));
    assert!(fs::read_to_string(&s.proposal).unwrap().contains("status = \"approved\""));
}

#[test]
fn should_refuse_to_approve_twice() {
    let s = setup();
    approve_default(&s).unwrap();
    assert!(approve_default(&s).is_err());
    assert_eq!(load_course(&s.course).unwrap().questions.len(), 4);
}

#[test]
fn should_reject_when_question_number_exists() {
    let s = setup_with(&PROPOSAL.replace("n = 4", "n = 1"));
    assert!(approve_default(&s).unwrap_err().0.contains("Ya existe la pregunta 1"));
}

#[test]
fn should_append_a_parsable_block_when_course_file_has_no_trailing_newline() {
    let s = setup();
    let text = fs::read_to_string(&s.course).unwrap();
    fs::write(&s.course, text.trim_end()).unwrap();
    approve_default(&s).unwrap();
    assert_eq!(load_course(&s.course).unwrap().questions.len(), 4);
}

#[test]
fn should_append_a_parsable_block_when_course_file_has_crlf_line_endings() {
    let s = setup();
    let text = fs::read_to_string(&s.course).unwrap().replace('\n', "\r\n");
    fs::write(&s.course, text).unwrap();
    approve_default(&s).unwrap();
    assert_eq!(load_course(&s.course).unwrap().questions.len(), 4);
}

#[test]
fn should_write_toml_that_loads_back_identical_when_text_has_quotes_backslashes_newlines_tabs_and_del() {
    let base = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini/course.toml")).unwrap();
    let mut q = parse_course(&base, Path::new(".")).unwrap().questions.remove(0);
    q.n = 40;
    q.prompt = "dice \"hola\" \\ y\nsigue\tcon \u{7f} y \u{1} y '''".into();
    q.answer = "línea 1\r\nlínea 2 \u{2028}".into();
    q.input = "C:\\ruta\\\"x\"".into();
    for body in [
        QuestionBody::Essay,
        QuestionBody::MultipleChoice { options: vec!["a \"b\"".into(), "c\\d".into()], correct: 1 },
        QuestionBody::TrueFalse { correct: true },
        QuestionBody::Numerical { value: 3.0, tolerance: 0.5 },
        QuestionBody::ShortAnswer { accept: vec!["*x*".into()] },
    ] {
        q.body = body;
        let text = format!("{base}{}", question_toml(&q));
        let loaded = parse_course(&text, Path::new(".")).unwrap().questions.pop().unwrap();
        assert_eq!(loaded, q);
    }
}

#[test]
fn should_create_template_that_load_proposal_can_read() {
    let s = setup();
    let out = s.proposal.parent().unwrap().join("new");
    let path = new_question(&s.course, &out, "p9", "2026-12-22").unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("# Unidades: 1.1 ("), "{text}");
    let p = load_proposal(&path).unwrap();
    assert_eq!((p.id.as_str(), p.status.as_str(), p.question.n), ("p9", "proposed", 4));
}

#[test]
fn should_refuse_to_overwrite_when_template_exists() {
    let s = setup();
    let out = s.proposal.parent().unwrap().join("new");
    new_question(&s.course, &out, "p9", "2026-12-22").unwrap();
    let err = new_question(&s.course, &out, "p9", "2026-12-22").unwrap_err();
    assert!(err.0.contains("Ya existe"), "{err}");
}

#[test]
fn should_approve_when_status_line_is_valid_toml_written_differently() {
    for line in ["status = 'proposed'", "status=\"proposed\"", "status = \"proposed\"   # pendiente"] {
        let s = setup_with(&PROPOSAL.replace("status = \"proposed\"", line));
        approve_default(&s).unwrap_or_else(|e| panic!("{line}: {e}"));
        let text = fs::read_to_string(&s.proposal).unwrap();
        assert!(text.contains("approved") && !text.contains("proposed"), "{line}: {text}");
        assert_eq!(load_proposal(&s.proposal).unwrap().status, "approved");
    }
}

#[test]
fn should_not_touch_anything_when_proposed_appears_only_inside_the_question_table() {
    let text = PROPOSAL.replace("status = \"proposed\"\n", "") + "status = \"proposed\"\n";
    let s = setup_with(&text);
    let before = fs::read(&s.course).unwrap();
    assert!(approve_default(&s).is_err());
    assert_eq!(fs::read(&s.course).unwrap(), before);
}

#[test]
fn should_leave_no_temporary_file_behind_when_approving() {
    let s = setup();
    approve_default(&s).unwrap();
    let names: Vec<String> = fs::read_dir(s.course.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.iter().filter(|n| n.contains("tmp")).count(), 0, "{names:?}");
}

#[test]
fn should_refuse_ids_that_are_not_plain_file_names_when_creating_a_template() {
    let s = setup();
    let out = s.proposal.parent().unwrap().join("new");
    for id in ["../escape", "a/b", "a\\b", "a\"b", "", ".hidden", "con espacio"] {
        let err = new_question(&s.course, &out, id, "2026-12-22").unwrap_err();
        assert!(err.0.contains("identificador"), "{id:?}: {err}");
    }
    assert!(!s.proposal.parent().unwrap().join("escape.toml").exists());
    new_question(&s.course, &out, "mi-pregunta_2", "2026-12-22").unwrap();
}

#[test]
fn should_mark_a_proposal_rejected_and_leave_the_course_untouched() {
    let s = setup();
    let before = fs::read(&s.course).unwrap();
    moodle_craft_infrastructure::reject_proposal(&s.proposal).unwrap();
    assert_eq!(load_proposal(&s.proposal).unwrap().status, "rejected");
    assert_eq!(fs::read(&s.course).unwrap(), before);
}

#[test]
fn should_refuse_to_reject_a_proposal_that_is_not_proposed() {
    let s = setup();
    approve_default(&s).unwrap();
    let error = moodle_craft_infrastructure::reject_proposal(&s.proposal).unwrap_err();
    assert!(error.0.contains("approved"), "{error}");
    assert_eq!(load_proposal(&s.proposal).unwrap().status, "approved");
}

#[test]
fn should_format_a_known_epoch_day() {
    use moodle_craft_infrastructure::date_from_days;
    assert_eq!(date_from_days(0), "1970-01-01");
    assert_eq!(date_from_days(19_782), "2024-02-29");
    assert_eq!(date_from_days(20_809), "2026-12-22");
}
