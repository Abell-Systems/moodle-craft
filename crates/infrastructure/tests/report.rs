use std::path::{Path, PathBuf};

use moodle_craft_application::{all_issues, audit_report, coverage};
use moodle_craft_domain::{Check, Course, Issue, Level, Moment, QuestionBody, Variable};
use moodle_craft_infrastructure::{load_course, FileSources};

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini")
}

fn mini() -> Course {
    load_course(&base().join("course.toml")).unwrap()
}

fn report(course: &Course, issues: &[Issue]) -> String {
    let sources = FileSources { base: base() };
    audit_report(course, issues, &coverage(course, &sources), &sources)
}

fn only(course: &Course, mutate: impl FnOnce(&mut moodle_craft_domain::Question)) -> Course {
    let mut c = course.clone();
    c.questions.truncate(1);
    mutate(&mut c.questions[0]);
    c
}

#[test]
fn should_list_each_question_with_origin_and_checks() {
    let course = mini();
    let text = report(&course, &[]);
    for q in &course.questions {
        assert!(text.contains(&q.prompt), "{}", q.prompt);
    }
    assert!(text.contains("convention-2026#2#quince días naturales"));
    assert!(text.contains("author"));
}

#[test]
fn should_quote_full_cited_article_when_question_has_checks() {
    let text = report(&mini(), &[]);
    assert!(text.contains("> Art. 2 de convention-2026:"));
    assert!(text.contains("por matrimonio o pareja de hecho."));
}

#[test]
fn should_bold_the_cited_fragment_inside_the_article() {
    assert!(report(&mini(), &[]).contains("tiene derecho a **quince días naturales** por matrimonio"));
}

#[test]
fn should_bold_fragment_when_case_and_spacing_differ() {
    let c = only(&mini(), |q| q.checks[0].fragment = "QUINCE   días naturales".into());
    assert!(report(&c, &[]).contains("**quince días naturales**"));
}

#[test]
fn should_show_options_with_the_correct_one_in_bold_when_multiple_choice() {
    let c = only(&mini(), |q| q.body = QuestionBody::MultipleChoice { options: vec!["uno".into(), "dos".into()], correct: 2 });
    assert!(report(&c, &[]).contains("1) uno · **2) dos**"));
}

#[test]
fn should_show_formula_ranges_and_worked_example_when_calculated() {
    let c = only(&mini(), |q| {
        q.prompt = "{a} y {b}".into();
        q.body = QuestionBody::Calculated {
            formula: "{a} * {b}".into(),
            variables: vec![
                Variable { name: "a".into(), min: 2.0, max: 2.0 },
                Variable { name: "b".into(), min: 3.0, max: 3.0 },
            ],
            decimals: 0,
            items: 10,
            tolerance: 0.01,
        };
    });
    let text = report(&c, &[]);
    assert!(text.contains("Fórmula: `{a} * {b}`; variables: a entre 2 y 2, b entre 3 y 3"), "{text}");
    assert!(text.contains("Ejemplo con a = 2, b = 3: 6"), "{text}");
}

#[test]
fn should_show_numerical_value_and_tolerance() {
    let c = only(&mini(), |q| q.body = QuestionBody::Numerical { value: 4.5, tolerance: 0.05 });
    assert!(report(&c, &[]).contains("Valor correcto: 4.5 (tolerancia ±0.05)"));
}

#[test]
fn should_say_there_is_no_source_when_question_is_original() {
    let c = only(&mini(), |q| {
        q.kind = "original".into();
        q.checks.clear();
    });
    assert!(report(&c, &[]).contains("Fuente: ninguna"));
}

#[test]
fn should_count_questions_without_source_in_summary() {
    let c = only(&mini(), |q| {
        q.kind = "original".into();
        q.checks.clear();
    });
    assert!(report(&c, &[]).contains("1 sin fuente."));
}

#[test]
fn should_not_claim_no_source_when_question_has_checks() {
    assert!(!report(&mini(), &[]).contains("Fuente: ninguna"));
}

#[test]
fn should_show_expected_answer() {
    let course = mini();
    assert!(report(&course, &[]).contains(&format!("Respuesta esperada: {}", course.questions[0].answer)));
}

#[test]
fn should_show_proposer_and_approver_when_question_comes_from_proposal() {
    let c = only(&mini(), |q| {
        q.origin = "proposal:p1".into();
        q.approved_by = "Ana".into();
        q.approval_date = "2026-12-21".into();
        q.model = "claude-sonnet-5-5".into();
        q.proposed_on = "2026-12-20".into();
        q.input = "Artículo 3".into();
    });
    let text = report(&c, &[]);
    for needle in ["proposal:p1", "Ana", "2026-12-21", "claude-sonnet-5-5", "Artículo 3"] {
        assert!(text.contains(needle), "{needle}");
    }
}

#[test]
fn should_show_errors_first_and_summary_last() {
    let course = mini();
    let issues = [
        Issue::warning("W001", "aviso".into(), "course"),
        Issue::error("V003", "fallo".into(), "question:1"),
    ];
    assert_eq!(issues[0].level, Level::Warning);
    let text = report(&course, &issues);
    assert!(text.find("V003").unwrap() < text.find("W001").unwrap());
    assert!(text.find("W001").unwrap() < text.find(&course.questions[0].prompt).unwrap());
    assert!(text.trim().lines().last().unwrap().contains("1 error"));
}

#[test]
fn should_list_places_without_coverage() {
    let text = report(&mini(), &[]);
    assert!(text.contains("- convention-2026: art. 1, art. 3"));
}

#[test]
fn should_not_bold_anything_when_the_fragment_is_not_in_the_article() {
    let c = only(&mini(), |q| q.checks[0] = Check { source: "convention-2026".into(), place: "2".into(), fragment: "veinte días".into() });
    assert!(!report(&c, &[]).contains("**veinte"));
}

fn masked(text: &str) -> String {
    text.lines().filter(|l| !l.starts_with("- Ejemplo con")).collect::<Vec<_>>().join("\n")
}

#[test]
fn should_match_python_report_except_worked_example_when_built_from_mini() {
    let course = mini();
    let sources = FileSources { base: base() };
    let ours = audit_report(&course, &all_issues(&course, &sources), &coverage(&course, &sources), &sources);
    let python = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reference/python-report-mini.md")).unwrap();
    assert_eq!(masked(&ours), masked(&python));
}

#[test]
fn should_match_python_report_except_worked_example_when_built_from_atlantica() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/atlantica-studio");
    let course = load_course(&dir.join("course.toml")).unwrap();
    let sources = FileSources { base: dir };
    let ours = audit_report(&course, &all_issues(&course, &sources), &coverage(&course, &sources), &sources);
    let python = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reference/python-report-atlantica.md")).unwrap();
    assert_eq!(masked(&ours), masked(&python));
}

#[test]
fn should_show_the_automatic_share_in_the_report_only_when_a_quiz_counts() {
    let mut course = mini();
    assert!(!report(&course, &[]).contains("Corrección automática"));
    course.modules[0].quiz_points = 6.0;
    course.questions[0].body = QuestionBody::Essay;
    course.questions[1].body = QuestionBody::TrueFalse { correct: true };
    course.questions[2].body = QuestionBody::TrueFalse { correct: false };
    let text = report(&course, &[]);
    assert!(text.contains("## Corrección automática") && text.contains("2 de 3") && text.contains("12 minutos"), "{text}");
}

#[test]
fn should_say_in_the_report_when_a_quiz_hides_an_instruction_for_ai() {
    let mut course = mini();
    course.modules[0].quiz_points = 6.0;
    assert!(!report(&course, &[]).contains("texto oculto"));
    course.modules[0].hide_ai_prompt = true;
    let text = report(&course, &[]);
    assert!(text.contains("texto oculto") && text.contains("lector de pantalla"), "{text}");
}

#[test]
fn should_show_attempts_and_window_in_the_report_when_a_quiz_counts() {
    let mut course = mini();
    course.modules[0].quiz_points = 6.0;
    course.modules[0].quiz_attempts = 1;
    course.modules[0].quiz_open = Some(Moment::from_local((2027, 1, 20), (9, 0, 0), 60));
    course.modules[0].quiz_close = Some(Moment::from_local((2027, 1, 20), (11, 0, 0), 60));
    let text = report(&course, &[]);
    assert!(text.contains("1 intento") && text.contains("Abre el 20/01/2027 09:00 y cierra el 20/01/2027 11:00"), "{text}");
}
