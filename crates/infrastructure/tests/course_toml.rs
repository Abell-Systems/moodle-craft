use std::path::{Path, PathBuf};

use moodle_craft_domain::{QuestionBody, SourceStatus, Variable};
use moodle_craft_infrastructure::{load_course, parse_course, parse_question};

fn mini() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini/course.toml")
}

fn mini_text() -> String {
    std::fs::read_to_string(mini()).unwrap()
}

fn load_text(text: &str) -> Result<moodle_craft_domain::Course, moodle_craft_domain::SpecError> {
    parse_course(text, Path::new("."))
}

fn question(extra: &str) -> Result<moodle_craft_domain::Question, moodle_craft_domain::SpecError> {
    let text = format!(
        "n = 1\nprompt = \"p\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"c\"\n{extra}"
    );
    parse_question(&text.parse::<toml::Table>().unwrap())
}

#[test]
fn should_load_spec_when_file_is_valid() {
    let course = load_course(&mini()).unwrap();
    assert_eq!(course.questions.len(), 3);
    assert_eq!(course.sources.len(), 2);
    assert_eq!(course.total_points, 100.0);
    assert_eq!(course.sources[1].status, SourceStatus::Deprecated);
}

#[test]
fn should_parse_checks_when_question_has_them() {
    let course = load_course(&mini()).unwrap();
    let check = &course.questions[0].checks[0];
    assert_eq!(
        (check.source.as_str(), check.place.as_str(), check.fragment.as_str()),
        ("convention-2026", "2", "quince días naturales")
    );
    assert_eq!(course.questions[0].origin, "author");
}

#[test]
fn should_read_quiz_minutes_when_module_declares_them() {
    let text = mini_text().replace("points = 60", "points = 60\nquiz_minutes = 25");
    let course = load_text(&text).unwrap();
    assert_eq!((course.modules[0].quiz_minutes, course.modules[1].quiz_minutes), (25, 0));
}

#[test]
fn should_read_the_hidden_ai_prompt_flag_when_module_sets_it() {
    let text = mini_text().replace("points = 60", "points = 60\nhide_ai_prompt = true");
    let course = load_text(&text).unwrap();
    assert_eq!((course.modules[0].hide_ai_prompt, course.modules[1].hide_ai_prompt), (true, false));
}

#[test]
fn should_reject_the_hidden_ai_prompt_flag_when_it_is_not_true_or_false() {
    let text = mini_text().replace("points = 60", "points = 60\nhide_ai_prompt = \"yes\"");
    assert!(load_text(&text).is_err());
}

#[test]
fn should_read_quiz_draw_when_module_declares_it() {
    let text = mini_text().replace("points = 60", "points = 60\nquiz_draw = 2");
    let course = load_text(&text).unwrap();
    assert_eq!((course.modules[0].quiz_draw, course.modules[1].quiz_draw), (2, 0));
}

#[test]
fn should_read_the_quiz_window_and_attempts_when_module_declares_them() {
    let text = mini_text().replace("points = 60", "points = 60\nquiz_attempts = 1\nquiz_open = 2027-01-20T09:00:00+01:00\nquiz_close = 2027-01-20T11:00:00+01:00");
    let course = load_text(&text).unwrap();
    let module = &course.modules[0];
    assert_eq!(module.quiz_attempts, 1);
    assert_eq!(module.quiz_open.unwrap().unix, 1800432000);
    assert_eq!(module.quiz_close.unwrap().local_text(), "20/01/2027 11:00");
    assert!(course.modules[1].quiz_open.is_none() && course.modules[1].quiz_attempts == 0);
}

#[test]
fn should_read_a_quiz_date_written_as_text_when_it_comes_from_a_draft() {
    let text = mini_text().replace("points = 60", "points = 60\nquiz_open = \"2027-01-20T09:00:00+01:00\"");
    assert_eq!(load_text(&text).unwrap().modules[0].quiz_open.unwrap().unix, 1800432000);
}

#[test]
fn should_reject_a_quiz_date_without_offset_or_time() {
    for bad in ["2027-01-20T09:00:00", "2027-01-20", "\"mañana\""] {
        let text = mini_text().replace("points = 60", &format!("points = 60\nquiz_open = {bad}"));
        let error = load_text(&text).unwrap_err().to_string();
        assert!(error.contains("quiz_open") && error.contains("desfase"), "{bad}: {error}");
    }
}

#[test]
fn should_read_quiz_points_when_module_declares_them() {
    let text = mini_text().replace("points = 60", "points = 60\nquiz_points = 6");
    let course = load_text(&text).unwrap();
    assert_eq!(course.modules[0].quiz_points, 6.0);
    assert_eq!(course.modules[1].quiz_points, 0.0);
}

#[test]
fn should_read_exercise_points_when_module_declares_them() {
    let text = mini_text().replace("points = 60", "points = 60\nexercise_points = 6");
    let course = load_text(&text).unwrap();
    assert_eq!(course.modules[0].exercise_points, 6.0);
    assert_eq!(course.modules[1].exercise_points, 0.0);
}

#[test]
fn should_keep_hashes_in_fragment_when_splitting_checks() {
    let text = mini_text().replace("convention-2026#2#quince días naturales", "convention-2026#2#a#b");
    assert_eq!(load_text(&text).unwrap().questions[0].checks[0].fragment, "a#b");
}

#[test]
fn should_raise_spec_error_when_key_is_missing() {
    let text = mini_text().replace("name = \"Mini course\"\n", "");
    let error = load_text(&text).unwrap_err();
    assert!(error.0.contains("name"), "{}", error.0);
}

#[test]
fn should_raise_spec_error_when_question_ids_are_duplicated() {
    let error = load_text(&mini_text().replace("n = 3", "n = 2")).unwrap_err();
    assert!(error.0.contains('2'), "{}", error.0);
}

#[test]
fn should_raise_spec_error_when_file_is_empty() {
    assert!(load_text("").is_err());
}

#[test]
fn should_raise_spec_error_when_toml_is_malformed() {
    assert!(load_text("name = = =").is_err());
}

#[test]
fn should_raise_spec_error_when_check_has_wrong_format() {
    let text = mini_text().replace("convention-2026#2#quince días naturales", "convention-2026#2");
    let error = load_text(&text).unwrap_err();
    assert!(error.0.contains("convention-2026#2"), "{}", error.0);
}

#[test]
fn should_raise_spec_error_when_file_does_not_exist() {
    assert!(load_course(Path::new("/nonexistent/course.toml")).is_err());
}

#[test]
fn should_raise_spec_error_when_source_status_is_unknown() {
    let text = mini_text().replacen("status = \"current\"", "status = \"vigente\"", 1);
    let error = load_text(&text).unwrap_err();
    assert!(error.0.contains("vigente"), "{}", error.0);
}

#[test]
fn should_load_atlantica_example_when_file_is_valid() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/atlantica-studio/course.toml");
    let course = load_course(&path).unwrap();
    assert_eq!(course.questions.len(), 17);
    assert_eq!(course.total_points, 15.0);
}

#[test]
fn should_default_to_essay_when_no_accept_and_no_type() {
    assert_eq!(question("").unwrap().body, QuestionBody::Essay);
}

#[test]
fn should_default_to_short_answer_when_accept_is_set() {
    assert_eq!(
        question("accept = [\"*x*\"]").unwrap().body,
        QuestionBody::ShortAnswer { accept: vec!["*x*".into()] }
    );
}

#[test]
fn should_parse_multiple_choice() {
    let q = question("type = \"multichoice\"\noptions = [\"a\", \"b\", \"c\"]\ncorrect = 2").unwrap();
    assert_eq!(q.body, QuestionBody::MultipleChoice { options: vec!["a".into(), "b".into(), "c".into()], correct: 2 });
}

#[test]
fn should_reject_multiple_choice_when_correct_is_out_of_range() {
    let error = question("type = \"multichoice\"\noptions = [\"a\", \"b\"]\ncorrect = 3").unwrap_err();
    assert!(error.0.contains("entre 1 y 2"), "{}", error.0);
}

#[test]
fn should_reject_multiple_choice_with_one_option() {
    assert!(question("type = \"multichoice\"\noptions = [\"a\"]\ncorrect = 1").is_err());
}

#[test]
fn should_reject_true_false_when_correct_is_not_boolean() {
    assert!(question("type = \"truefalse\"\ncorrect = 1").is_err());
}

#[test]
fn should_parse_true_false_and_numerical() {
    assert_eq!(question("type = \"truefalse\"\ncorrect = false").unwrap().body, QuestionBody::TrueFalse { correct: false });
    assert_eq!(
        question("type = \"numerical\"\nvalue = 19\ntolerance = 0.5").unwrap().body,
        QuestionBody::Numerical { value: 19.0, tolerance: 0.5 }
    );
}

#[test]
fn should_reject_numerical_without_value() {
    assert!(question("type = \"numerical\"").is_err());
}

#[test]
fn should_reject_unknown_type() {
    let error = question("type = \"matching\"").unwrap_err();
    assert!(error.0.contains("matching"), "{}", error.0);
}

#[test]
fn should_reject_short_answer_without_accept() {
    assert!(question("type = \"shortanswer\"").is_err());
}

#[test]
fn should_reject_negative_tolerance() {
    assert!(question("type = \"numerical\"\nvalue = 1\ntolerance = -1").is_err());
}

const CALC: &str = "type = \"calculated\"\nformula = \"{u} * {p}\"\nvariables = { u = [1, 5], p = [2, 9.5] }\n";

fn calc_question(prompt: &str, extra: &str) -> Result<moodle_craft_domain::Question, moodle_craft_domain::SpecError> {
    let text = format!(
        "n = 1\nprompt = \"{prompt}\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"c\"\n{CALC}{extra}"
    );
    parse_question(&text.parse::<toml::Table>().unwrap())
}

#[test]
fn should_parse_calculated_question() {
    let q = calc_question("Compras {u} unidades a {p} euros.", "").unwrap();
    assert_eq!(
        q.body,
        QuestionBody::Calculated {
            formula: "{u} * {p}".into(),
            variables: vec![
                Variable { name: "u".into(), min: 1.0, max: 5.0 },
                Variable { name: "p".into(), min: 2.0, max: 9.5 },
            ],
            decimals: 1,
            items: 10,
            tolerance: 0.0,
        }
    );
}

#[test]
fn should_reject_calculated_with_malformed_variable() {
    let text = "n = 1\nprompt = \"{u}\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"c\"\ntype = \"calculated\"\nformula = \"{u}\"\nvariables = { u = 5 }\n";
    let error = parse_question(&text.parse::<toml::Table>().unwrap()).unwrap_err();
    assert!(error.0.contains("[mínimo, máximo]"), "{}", error.0);
}

#[test]
fn should_reject_calculated_without_formula_or_variables() {
    assert!(question("type = \"calculated\"").is_err());
}

#[test]
fn should_reject_calculated_when_decimals_or_items_are_out_of_range() {
    assert!(calc_question("{u} {p}", "items = 101").is_err());
    assert!(calc_question("{u} {p}", "decimals = 7").is_err());
}

#[test]
fn should_reject_calculated_when_minimum_is_above_maximum() {
    let text = "n = 1\nprompt = \"{u}\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"c\"\ntype = \"calculated\"\nformula = \"{u}\"\nvariables = { u = [5, 1] }\n";
    assert!(parse_question(&text.parse::<toml::Table>().unwrap()).is_err());
}

#[test]
fn should_reject_calculated_with_undeclared_variable() {
    let text = "n = 1\nprompt = \"{u} {z}\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"c\"\ntype = \"calculated\"\nformula = \"{u} * {z}\"\nvariables = { u = [1, 5] }\n";
    let error = parse_question(&text.parse::<toml::Table>().unwrap()).unwrap_err();
    assert!(error.0.contains('z'), "{}", error.0);
}

#[test]
fn should_reject_calculated_when_prompt_does_not_use_a_variable() {
    let error = calc_question("Compras {u} unidades.", "").unwrap_err();
    assert!(error.0.contains('p'), "{}", error.0);
}

#[test]
fn should_reject_calculated_when_formula_can_divide_by_zero() {
    let text = "n = 1\nprompt = \"{u}\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"c\"\ntype = \"calculated\"\nformula = \"1 / ({u} - {u})\"\nvariables = { u = [1, 5] }\n";
    let error = parse_question(&text.parse::<toml::Table>().unwrap()).unwrap_err();
    assert!(error.0.contains("divide entre cero"), "{}", error.0);
}

#[test]
fn should_accept_calculated_when_min_equals_max_and_one_item() {
    let text = "n = 1\nprompt = \"{u}\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"c\"\ntype = \"calculated\"\nformula = \"{u} * 2\"\nvariables = { u = [3, 3] }\nitems = 1\n";
    assert!(parse_question(&text.parse::<toml::Table>().unwrap()).is_ok());
}

#[test]
fn should_reject_question_number_when_it_does_not_fit_in_u32() {
    let text = "n = 5000000000\nprompt = \"p\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"u\"\ncriterion = \"c\"\n";
    let err = parse_question(&text.parse::<toml::Table>().unwrap()).unwrap_err();
    assert!(err.0.contains("«n»"), "{err}");
}

#[test]
fn should_reject_hours_when_negative_or_fractional() {
    let base = mini_text();
    let first = base.lines().find(|l| l.trim_start().starts_with("hours")).unwrap().to_string();
    for bad in ["hours = -1", "hours = 1.5"] {
        let err = load_text(&base.replacen(&first, bad, 1)).unwrap_err();
        assert!(err.0.contains("hours"), "{bad}: {err}");
    }
}

#[test]
fn should_reject_decimals_and_items_when_fractional_or_huge() {
    for extra in ["decimals = 1.5", "items = 1e12", "items = 5000000000"] {
        let key = extra.split(' ').next().unwrap();
        let err = question(&format!(
            "type = \"calculated\"\nformula = \"{{a}}\"\nvariables = {{ a = [1, 2] }}\n{extra}\n"
        ))
        .unwrap_err();
        assert!(err.0.contains(key), "{extra}: {err}");
    }
}

#[test]
fn should_reject_nan_and_inf_when_used_as_a_number() {
    for extra in ["type = \"numerical\"\nvalue = nan", "type = \"numerical\"\nvalue = 1\ntolerance = inf"] {
        assert!(question(extra).is_err(), "{extra}");
    }
}

#[test]
fn should_say_in_plain_spanish_that_the_course_file_does_not_exist() {
    let dir = tempfile::tempdir().unwrap();
    let error = load_course(&dir.path().join("course.toml")).unwrap_err().0;
    assert!(error.contains("no existe"), "{error}");
    assert!(!error.contains("os error") && !error.contains("No such file"), "{error}");
}

fn in_folder(visible: Option<&str>) -> (tempfile::TempDir, moodle_craft_domain::Course) {
    let dir = tempfile::tempdir().unwrap();
    if let Some(text) = visible {
        std::fs::write(dir.path().join("student-visible.txt"), text).unwrap();
    }
    let course = parse_course(&mini_text(), dir.path()).unwrap();
    (dir, course)
}

#[test]
fn should_hide_every_source_when_there_is_no_visibility_file() {
    let (_dir, course) = in_folder(None);
    assert!(course.sources.iter().all(|s| !s.student_visible));
}

#[test]
fn should_show_only_the_sources_listed_in_student_visible_txt() {
    let (_dir, course) = in_folder(Some("sources/convention-2026.md\r\n\r\n"));
    let shown: Vec<&str> = course.sources.iter().filter(|s| s.student_visible).map(|s| s.file.as_str()).collect();
    assert_eq!(shown, ["sources/convention-2026.md"]);
}

#[test]
fn should_ignore_names_in_student_visible_txt_that_match_no_source() {
    let (_dir, course) = in_folder(Some("sources/nothing.pdf\n"));
    assert!(course.sources.iter().all(|s| !s.student_visible));
}

#[test]
fn should_read_the_optional_unit_of_a_source() {
    let text = mini_text().replacen("[[sources]]", "[[sources]]\nunit = \"1.1\"", 1);
    let course = load_text(&text).unwrap();
    assert_eq!(course.sources[0].unit.as_deref(), Some("1.1"));
    assert_eq!(course.sources[1].unit, None);
}

#[test]
fn should_list_visible_documents_that_are_not_registered_as_sources() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("sources")).unwrap();
    std::fs::write(dir.path().join("sources/slides.pdf"), "x").unwrap();
    std::fs::write(dir.path().join("student-visible.txt"), "sources/slides.pdf\nsources/gone.pdf\nsources/convention-2026.md\n").unwrap();
    let course = parse_course(&mini_text(), dir.path()).unwrap();
    assert_eq!(course.extra_materials, ["sources/slides.pdf"], "a missing file is not listed; a registered source is not extra");
}
