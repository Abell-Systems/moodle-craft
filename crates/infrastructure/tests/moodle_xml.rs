use std::path::{Path, PathBuf};

use moodle_craft_domain::{Question, QuestionBody, Variable};
use moodle_craft_infrastructure::{bank_xml, load_course};

fn manifest(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn questions() -> Vec<Question> {
    load_course(&manifest("tests/fixtures/mini/course.toml")).unwrap().questions
}

fn with_body(body: QuestionBody) -> Vec<Question> {
    let mut q = questions().remove(0);
    q.body = body;
    vec![q]
}

fn calculated(items: u32) -> Vec<Question> {
    let mut q = with_body(QuestionBody::Calculated {
        formula: "{a} * {b}".into(),
        variables: vec![
            Variable { name: "a".into(), min: 2.0, max: 5.0 },
            Variable { name: "b".into(), min: 1.0, max: 9.0 },
        ],
        decimals: 1,
        items,
        tolerance: 0.02,
    });
    q[0].prompt = "{a} por {b}".into();
    q
}

#[test]
fn should_escape_markup_in_teacher_text_when_text_has_special_characters() {
    let mut q = questions();
    q[0].prompt = "¿a < b & \"c\" > d?".into();
    q[0].answer = "x & y".into();
    let xml = bank_xml(&q[..1], "Mini");
    assert!(xml.contains("<text>¿a &amp;lt; b &amp;amp; \"c\" &amp;gt; d?</text>"), "{xml}");
    assert!(xml.contains("<text>x &amp;amp; y</text>"));
}

#[test]
fn should_create_one_category_per_unit() {
    let xml = bank_xml(&questions(), "Mini");
    let cats: Vec<&str> = xml.lines().filter(|l| l.contains("$course$")).map(str::trim).collect();
    assert_eq!(cats, ["<text>$course$/top/Mini/1.1</text>", "<text>$course$/top/Mini/1.2</text>"]);
}

#[test]
fn should_create_short_answer_with_one_answer_per_accepted_text_when_accept_is_set() {
    let xml = bank_xml(&with_body(QuestionBody::ShortAnswer { accept: vec!["*15*".into(), "*quince*".into()] }), "Mini");
    assert!(xml.contains("<question type=\"shortanswer\">"));
    assert_eq!(xml.matches("<answer fraction=\"100\">").count(), 2);
    assert!(xml.contains("<usecase>0</usecase>"));
}

#[test]
fn should_create_essay_with_answer_for_grader_when_accept_is_empty() {
    let xml = bank_xml(&questions()[..1], "Mini");
    assert!(xml.contains("<question type=\"essay\">") && xml.contains("<graderinfo format=\"html\">"));
    assert!(xml.contains("15 días naturales (convenio art. 2)"));
}

#[test]
fn should_cite_each_place_once_in_feedback_when_several_checks_share_it() {
    let mut q = questions();
    let check = q[0].checks[0].clone();
    q[0].checks = vec![check.clone(), check];
    let xml = bank_xml(&q[..1], "Mini");
    assert_eq!(xml.matches("Fuente: convention-2026, art. 2").count(), 1);
}

#[test]
fn should_create_multiple_choice_with_one_full_credit_answer() {
    let xml = bank_xml(&with_body(QuestionBody::MultipleChoice { options: vec!["uno".into(), "dos".into(), "tres".into()], correct: 2 }), "Mini");
    assert_eq!(xml.matches("<answer fraction=\"100\" format=\"html\">").count(), 1);
    assert_eq!(xml.matches("<answer fraction=\"0\" format=\"html\">").count(), 2);
}

#[test]
fn should_create_true_false_with_the_right_value_at_full_credit() {
    let xml = bank_xml(&with_body(QuestionBody::TrueFalse { correct: false }), "Mini");
    let at = xml.find("<answer fraction=\"100\">").unwrap();
    assert!(xml[at..].lines().nth(1).unwrap().contains("false"));
}

#[test]
fn should_create_numerical_with_tolerance() {
    let xml = bank_xml(&with_body(QuestionBody::Numerical { value: 4.5, tolerance: 0.05 }), "Mini");
    assert!(xml.contains("<text>4.5</text>") && xml.contains("<tolerance>0.05</tolerance>"));
}

#[test]
fn should_create_calculated_with_formula_and_one_dataset_per_variable() {
    let xml = bank_xml(&calculated(5), "Mini");
    assert!(xml.contains("<text>{a} * {b}</text>"));
    assert_eq!(xml.matches("<dataset_definition>").count(), 2);
    assert_eq!(xml.matches("<dataset_item>").count(), 10);
    assert!(xml.contains("<number_of_items>5</number_of_items>"));
}

#[test]
fn should_give_same_numbers_when_bank_is_built_twice() {
    assert_eq!(bank_xml(&calculated(5), "Mini"), bank_xml(&calculated(5), "Mini"));
}

#[test]
fn should_include_source_in_feedback() {
    assert!(bank_xml(&questions()[..1], "Mini").contains("Fuente: convention-2026, art. 2"));
}

fn masked(xml: &str) -> String {
    xml.lines()
        .map(|l| if l.trim_start().starts_with("<value>") { "<value/>" } else { l })
        .collect::<Vec<_>>()
        .join("\n")
}

fn parity(course_dir: &str, reference: &str, name: &str) {
    let course = load_course(&manifest(course_dir).join("course.toml")).unwrap();
    let ours = bank_xml(&course.questions, &course.name);
    let python = std::fs::read_to_string(manifest(reference)).unwrap();
    assert_eq!(masked(&ours), masked(&python), "{name}");
}

#[test]
fn should_match_python_bank_except_dataset_values_when_built_from_mini() {
    parity("tests/fixtures/mini", "tests/reference/python-bank-mini.xml", "mini");
}

#[test]
fn should_match_python_bank_except_dataset_values_when_built_from_atlantica() {
    parity("../../examples/atlantica-studio", "tests/reference/python-bank-atlantica.xml", "atlantica");
}
