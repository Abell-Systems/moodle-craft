use std::path::{Path, PathBuf};

use moodle_craft_application::{automatic_share, coverage, validate_quizzes, validate_points, validate_traceability, verify_questions};
use moodle_craft_domain::{Check, Course, Criterion, Issue, Level, Moment, QuestionBody};
use moodle_craft_infrastructure::{load_course, FileSources};

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini")
}

fn mini() -> Course {
    load_course(&base().join("course.toml")).unwrap()
}

fn sources() -> FileSources {
    FileSources { base: base() }
}

fn codes(issues: &[Issue]) -> Vec<&'static str> {
    issues.iter().map(|i| i.code).collect()
}

fn check(source: &str, place: &str, fragment: &str) -> Vec<Check> {
    vec![Check { source: source.into(), place: place.into(), fragment: fragment.into() }]
}

fn with_checks(mut course: Course, n: u32, checks: Vec<Check>) -> Course {
    course.questions.iter_mut().find(|q| q.n == n).unwrap().checks = checks;
    course
}

// ---- points ----

#[test]
fn should_return_no_issues_when_points_are_consistent() {
    assert_eq!(validate_points(&mini()), vec![]);
}

#[test]
fn should_report_p001_when_module_points_do_not_sum_to_total() {
    let mut course = mini();
    course.modules[1].points = 39.0;
    let issues = validate_points(&course);
    assert_eq!(codes(&issues), ["P001"]);
    assert_eq!(issues[0].level, Level::Error);
    assert_eq!(issues[0].message, "Los módulos suman 99 puntos y el curso declara 100.");
}

#[test]
fn should_report_p002_when_rubric_does_not_sum_to_module_points() {
    let mut course = mini();
    course.rubrics[0].criteria[0] = Criterion { name: course.rubrics[0].criteria[0].name.clone(), points: 11.0 };
    let issues = validate_points(&course);
    assert_eq!(codes(&issues), ["P002"]);
    assert_eq!(issues[0].reference, "rubric:r1");
}

#[test]
fn should_accept_decimals_when_difference_is_below_tolerance() {
    let mut course = mini();
    course.total_points += 0.004;
    assert_eq!(validate_points(&course), vec![]);
}

#[test]
fn should_report_p002_when_rubric_sums_full_module_points_but_module_has_exercises() {
    let mut course = mini();
    course.modules[0].exercise_points = 6.0;
    let issues = validate_points(&course);
    assert_eq!(codes(&issues), ["P002"]);
    assert!(issues[0].message.contains("54"), "{}", issues[0].message);
}

#[test]
fn should_accept_rubric_that_sums_module_points_minus_exercise_points() {
    let mut course = mini();
    course.modules[0].exercise_points = 6.0;
    for c in &mut course.rubrics[0].criteria {
        c.points = 10.8;
    }
    assert_eq!(validate_points(&course), vec![]);
}

#[test]
fn should_report_p002_when_rubric_module_does_not_exist() {
    let mut course = mini();
    course.rubrics[0].module = "m9".into();
    let issues = validate_points(&course);
    assert_eq!(codes(&issues), ["P002"]);
    assert!(issues[0].message.contains("m9"));
}

#[test]
fn should_expect_the_rubric_to_leave_out_quiz_points() {
    let mut course = mini();
    course.modules[0].quiz_points = 6.0;
    let issues = validate_points(&course);
    assert!(codes(&issues).contains(&"P002"), "{issues:?}");
    for c in &mut course.rubrics[0].criteria {
        c.points = 10.8;
    }
    assert_eq!(validate_points(&course), vec![]);
}

#[test]
fn should_report_p003_when_quiz_points_are_set_but_the_module_has_no_questions() {
    let mut course = mini();
    course.questions.clear();
    course.modules[0].quiz_points = 6.0;
    for c in &mut course.rubrics[0].criteria {
        c.points = 10.8;
    }
    let issues = validate_points(&course);
    assert_eq!(codes(&issues), ["P003"]);
}

/// The mini course with a graded quiz in module m1 and the given bodies for its three questions.
fn graded(bodies: [QuestionBody; 3]) -> Course {
    let mut course = mini();
    course.modules[0].quiz_points = 6.0;
    for (q, body) in course.questions.iter_mut().zip(bodies) {
        q.body = body;
    }
    course
}

#[test]
fn should_count_essay_questions_as_manual() {
    let course = graded([QuestionBody::Essay, QuestionBody::TrueFalse { correct: true }, QuestionBody::Essay]);
    assert_eq!(automatic_share(&course, &course.modules[0]), (1, 3));
}

#[test]
fn should_warn_q101_when_a_graded_quiz_is_mostly_manual() {
    let course = graded([QuestionBody::Essay, QuestionBody::TrueFalse { correct: true }, QuestionBody::Essay]);
    let issues = validate_quizzes(&course);
    assert_eq!(codes(&issues), ["Q101"]);
    assert_eq!(issues[0].level, Level::Warning);
    assert!(issues[0].message.contains("P1") && issues[0].message.contains("P3"), "{}", issues[0].message);
}

#[test]
fn should_not_warn_when_the_quiz_is_graded_automatically_or_does_not_count() {
    let auto = graded([QuestionBody::TrueFalse { correct: true }, QuestionBody::TrueFalse { correct: false }, QuestionBody::TrueFalse { correct: true }]);
    assert_eq!(validate_quizzes(&auto), vec![]);
    let mut practice = graded([QuestionBody::Essay, QuestionBody::Essay, QuestionBody::Essay]);
    practice.modules[0].quiz_points = 0.0;
    assert_eq!(validate_quizzes(&practice), vec![]);
}

#[test]
fn should_report_p004_when_exercises_and_quiz_exceed_the_module_points() {
    let mut course = mini();
    course.modules[1].exercise_points = 30.0;
    course.modules[1].quiz_points = 20.0;
    assert!(codes(&validate_points(&course)).contains(&"P004"));
}

// ---- traceability ----

#[test]
fn should_return_no_issues_when_everything_is_traceable() {
    assert_eq!(validate_traceability(&mini()), vec![]);
}

#[test]
fn should_report_t001_when_outcome_has_no_unit() {
    let mut course = mini();
    course.outcomes.push("LO3".into());
    let issues = validate_traceability(&course);
    assert_eq!(codes(&issues), ["T001"]);
    assert_eq!(issues[0].reference, "outcome:LO3");
}

#[test]
fn should_report_t002_when_rubric_criterion_has_no_evidence() {
    let mut course = mini();
    course.modules[0].units[1].evidence_for.clear();
    let issues = validate_traceability(&course);
    assert_eq!(codes(&issues), ["T002", "T002"]);
    assert!(issues[0].message.contains("Informe y verificación"));
}

#[test]
fn should_report_t004_when_two_criteria_share_a_name() {
    let mut course = mini();
    let name = course.rubrics[0].criteria[0].name.clone();
    course.rubrics[0].criteria[1].name = name;
    assert!(codes(&validate_traceability(&course)).contains(&"T004"));
}

#[test]
fn should_report_t003_when_question_references_missing_unit_or_criterion() {
    let mut course = mini();
    course.questions[0].unit = "9.9".into();
    course.questions[1].criterion = "No existe".into();
    let issues = validate_traceability(&course);
    assert_eq!(codes(&issues), ["T003", "T003"]);
    assert_eq!(issues.iter().map(|i| i.reference.as_str()).collect::<Vec<_>>(), ["question:1", "question:2"]);
}

// ---- sources ----

#[test]
fn should_pass_when_fragment_is_in_place() {
    assert_eq!(verify_questions(&mini(), &sources()), vec![]);
}

#[test]
fn should_report_v001_when_source_does_not_exist() {
    let course = with_checks(mini(), 1, check("nope", "2", "texto largo"));
    assert_eq!(codes(&verify_questions(&course, &sources())), ["V001"]);
}

#[test]
fn should_report_v002_when_place_does_not_exist() {
    let course = with_checks(mini(), 1, check("convention-2026", "99", "texto largo"));
    assert_eq!(codes(&verify_questions(&course, &sources())), ["V002"]);
}

#[test]
fn should_report_v003_when_fragment_is_not_in_the_place() {
    let course = with_checks(mini(), 1, check("convention-2026", "2", "veinte días"));
    let issues = verify_questions(&course, &sources());
    assert_eq!(codes(&issues), ["V003"]);
    assert_eq!(issues[0].message, "La pregunta 1: «veinte días» no aparece en el apartado 2 de convention-2026.");
}

#[test]
fn should_warn_v007_when_fragment_is_too_short() {
    let course = with_checks(mini(), 1, check("convention-2026", "2", "de"));
    let issues = verify_questions(&course, &sources());
    assert_eq!(codes(&issues), ["V007"]);
    assert_eq!(issues[0].level, Level::Warning);
}

#[test]
fn should_ignore_bold_and_line_breaks_when_comparing() {
    let course = with_checks(mini(), 1, check("convention-2026", "2", "**quince**\ndías  naturales"));
    assert_eq!(verify_questions(&course, &sources()), vec![]);
}

#[test]
fn should_report_v004_when_question_has_no_checks() {
    let course = with_checks(mini(), 1, vec![]);
    assert_eq!(codes(&verify_questions(&course, &sources())), ["V004"]);
}

#[test]
fn should_accept_question_without_checks_when_kind_is_original() {
    let mut course = with_checks(mini(), 1, vec![]);
    course.questions[0].kind = "original".into();
    assert_eq!(verify_questions(&course, &sources()), vec![]);
}

#[test]
fn should_still_verify_checks_when_original_question_has_them() {
    let mut course = with_checks(mini(), 1, check("convention-2026", "2", "veinte días"));
    course.questions[0].kind = "original".into();
    assert_eq!(codes(&verify_questions(&course, &sources())), ["V003"]);
}

#[test]
fn should_report_v005_when_absent_question_appears_in_any_source() {
    let course = with_checks(mini(), 3, check("ABSENT", "-", "VACACIONES son de"));
    assert_eq!(codes(&verify_questions(&course, &sources())), ["V005"]);
}

#[test]
fn should_search_absent_fragment_literally_not_as_regex() {
    let course = with_checks(mini(), 3, check("ABSENT", "-", "días.*naturales"));
    assert_eq!(verify_questions(&course, &sources()), vec![]);
}

#[test]
fn should_report_v006_when_normal_question_cites_a_deprecated_source() {
    let course = with_checks(mini(), 1, check("convention-2024", "2", "diez días naturales"));
    assert_eq!(codes(&verify_questions(&course, &sources())), ["V006"]);
}

#[test]
fn should_report_v009_when_deprecated_question_cites_only_current_sources() {
    let course = with_checks(mini(), 2, check("convention-2026", "2", "quince días naturales"));
    assert_eq!(codes(&verify_questions(&course, &sources())), ["V009"]);
}

#[test]
fn should_warn_v008_when_source_has_no_places() {
    let dir = tempfile::tempdir().unwrap();
    let sources_dir = dir.path().join("sources");
    std::fs::create_dir(&sources_dir).unwrap();
    std::fs::write(sources_dir.join("convention-2026.md"), "   \n").unwrap();
    std::fs::write(sources_dir.join("convention-2024.md"), "**Art. 2. X.** diez días naturales").unwrap();
    let mut course = mini();
    course.questions.clear();
    let issues = verify_questions(&course, &FileSources { base: dir.path().into() });
    assert_eq!(codes(&issues), ["V008"]);
    assert_eq!((issues[0].level, issues[0].reference.as_str()), (Level::Warning, "source:convention-2026"));
}

#[test]
fn should_list_places_without_questions_in_coverage() {
    let cov = coverage(&mini(), &sources());
    assert_eq!(
        cov,
        vec![
            ("convention-2026".to_string(), vec!["1".to_string(), "3".to_string()]),
            ("convention-2024".to_string(), vec!["1".to_string(), "3".to_string()]),
        ]
    );
}

#[test]
fn should_say_why_when_a_cited_source_exists_but_cannot_be_read() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("slides.pptx"), b"x").unwrap();
    let mut course = mini();
    course.sources[0].file = "slides.pptx".into();
    let issues = verify_questions(&course, &FileSources { base: dir.path().into() });
    let v001 = issues.iter().find(|i| i.code == "V001" && i.reference == "question:1").expect("V001");
    assert!(v001.message.contains("Motivo: No se puede leer la presentación"), "{}", v001.message);
}

#[test]
fn should_warn_q102_when_a_unit_pool_is_too_small_for_the_draw() {
    let mut course = mini();
    course.modules[0].quiz_points = 6.0;
    course.modules[0].quiz_draw = 2;
    let issues = validate_quizzes(&course);
    assert!(codes(&issues).contains(&"Q102"), "{issues:?}");
    course.modules[0].quiz_draw = 0;
    assert!(!codes(&validate_quizzes(&course)).contains(&"Q102"));
}

#[test]
fn should_report_q103_when_the_quiz_closes_before_it_opens() {
    let mut course = mini();
    course.modules[0].quiz_points = 6.0;
    course.modules[0].quiz_open = Some(Moment::from_local((2027, 1, 20), (9, 0, 0), 60));
    course.modules[0].quiz_close = Some(Moment::from_local((2027, 1, 20), (8, 0, 0), 60));
    let issues = validate_quizzes(&course);
    let found = issues.iter().find(|i| i.code == "Q103").expect("Q103");
    assert_eq!(found.level, Level::Error);
}

#[test]
fn should_warn_q104_when_the_window_is_shorter_than_the_time_limit() {
    let mut course = mini();
    course.modules[0].quiz_points = 6.0;
    course.modules[0].quiz_minutes = 60;
    course.modules[0].quiz_open = Some(Moment::from_local((2027, 1, 20), (9, 0, 0), 60));
    course.modules[0].quiz_close = Some(Moment::from_local((2027, 1, 20), (9, 30, 0), 60));
    assert!(codes(&validate_quizzes(&course)).contains(&"Q104"));
    course.modules[0].quiz_close = Some(Moment::from_local((2027, 1, 20), (11, 0, 0), 60));
    assert!(!codes(&validate_quizzes(&course)).contains(&"Q104"));
}
