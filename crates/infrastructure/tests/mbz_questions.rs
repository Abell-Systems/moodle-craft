mod common;

use std::path::Path;

use common::{files, plan_with_questions, question};
use moodle_craft_application::plan_course;
use moodle_craft_domain::QuestionBody;
use moodle_craft_infrastructure::{load_course, mbz_bytes};

fn count(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}

#[test]
fn should_write_one_page_activity_per_unit() {
    let course = load_course(Path::new("tests/fixtures/mini/course.toml")).unwrap();
    let files = files(&mbz_bytes(&plan_course(&course)).unwrap());
    let pages: Vec<&String> = files.keys().filter(|p| p.starts_with("activities/page_") && p.ends_with("/page.xml")).collect();
    assert_eq!(pages.len(), 3);
    assert!(pages.iter().any(|p| files[*p].contains("<name>1.1 Unit 1.1</name>")));
    assert!(files.keys().any(|p| p.starts_with("activities/forum_") && p.ends_with("/forum.xml")));
    assert!(files.keys().any(|p| p.starts_with("activities/qbank_") && p.ends_with("/qbank.xml")));
    assert_eq!(count(&files["moodle_backup.xml"], "<modulename>page</modulename>"), 3);
    // the section lists its activities in order
    assert!(files["sections/section_2/section.xml"].contains("<sequence>"));
    assert!(!files["sections/section_2/section.xml"].contains("<sequence></sequence>"));
}

#[test]
fn should_write_question_bank_with_one_category_per_unit() {
    let course = load_course(Path::new("tests/fixtures/mini/course.toml")).unwrap();
    let questions = &files(&mbz_bytes(&plan_course(&course)).unwrap())["questions.xml"];
    for name in ["top", "Mini course", "1.1", "1.2", "Por defecto en Banco de preguntas compartido del sistema"] {
        assert!(questions.contains(&format!("<name>{name}</name>")), "missing category {name}");
    }
    assert!(!questions.contains("<name>2.1</name>"), "a unit without questions gets no category");
    for name in ["P1", "P2", "P3"] {
        assert!(questions.contains(&format!("<name>{name}</name>")), "missing question {name}");
    }
}

#[test]
fn should_write_essay_and_short_answer_in_backup_format() {
    let plan = plan_with_questions(vec![
        question(1, "1.1", "¿Cuántos días?", QuestionBody::ShortAnswer { accept: vec!["*15*".into(), "*quince*".into()] }),
        question(2, "1.1", "Explica.", QuestionBody::Essay),
    ]);
    let questions = &files(&mbz_bytes(&plan).unwrap())["questions.xml"];
    assert!(questions.contains("<qtype>shortanswer</qtype>"));
    assert_eq!(count(questions, "<fraction>1.0000000</fraction>"), 2);
    assert!(questions.contains("<answertext>*15*</answertext>") && questions.contains("<answertext>*quince*</answertext>"));
    assert!(questions.contains("<usecase>0</usecase>"));
    assert!(questions.contains("<qtype>essay</qtype>"));
    assert!(questions.contains("<graderinfo>model answer</graderinfo>"));
    assert!(questions.contains("<responseformat>editor</responseformat>"));
}

#[test]
fn should_escape_html_characters_in_prompt() {
    let plan = plan_with_questions(vec![question(1, "1.1", "¿a < b & \"c\" > d?", QuestionBody::Essay)]);
    let questions = &files(&mbz_bytes(&plan).unwrap())["questions.xml"];
    // plain text written by a teacher: HTML-escaped first (so Moodle shows it as typed), then XML-escaped
    assert!(questions.contains("<questiontext>¿a &amp;lt; b &amp;amp; \"c\" &amp;gt; d?</questiontext>"), "{questions}");
}

#[test]
fn should_not_clash_when_two_questions_share_a_prompt() {
    let plan = plan_with_questions(vec![
        question(1, "1.1", "Same prompt", QuestionBody::Essay),
        question(2, "1.1", "Same prompt", QuestionBody::Essay),
    ]);
    let questions = &files(&mbz_bytes(&plan).unwrap())["questions.xml"];
    assert!(questions.contains("<name>P1</name>") && questions.contains("<name>P2</name>"));
    assert!(questions.contains("<question id=\"") && count(questions, "<question id=\"") == 2);
    let ids: std::collections::BTreeSet<&str> = questions.split("<question id=\"").skip(1).filter_map(|s| s.split('"').next()).collect();
    assert_eq!(ids.len(), 2, "question ids must be unique");
    let entries: std::collections::BTreeSet<&str> = questions.split("<question_bank_entry id=\"").skip(1).filter_map(|s| s.split('"').next()).collect();
    assert_eq!(entries.len(), 2, "bank entry ids must be unique");
}

#[test]
fn should_write_empty_bank_when_course_has_no_questions() {
    let plan = plan_with_questions(vec![]);
    let questions = &files(&mbz_bytes(&plan).unwrap())["questions.xml"];
    assert!(questions.contains("<name>top</name>"));
    assert!(!questions.contains("<question_bank_entry "));
}

fn bank(question: moodle_craft_domain::Question) -> String {
    files(&mbz_bytes(&plan_with_questions(vec![question])).unwrap())["questions.xml"].clone()
}

/// The `<fraction>` of the answer whose text is `text`.
fn fraction_of(xml: &str, text: &str) -> String {
    let after = xml.split(&format!("<answertext>{text}</answertext>")).nth(1).unwrap_or_else(|| panic!("no answer {text}"));
    after.split("<fraction>").nth(1).unwrap().split("</fraction>").next().unwrap().to_string()
}

fn variable(name: &str, min: f64, max: f64) -> moodle_craft_domain::Variable {
    moodle_craft_domain::Variable { name: name.into(), min, max }
}

fn calculated(variables: Vec<moodle_craft_domain::Variable>, decimals: u8, items: u32) -> moodle_craft_domain::Question {
    let body = QuestionBody::Calculated { formula: "{a} * 2".into(), variables, decimals, items, tolerance: 0.01 };
    question(17, "1.1", "{a} euros", body)
}

#[test]
fn should_write_multiple_choice_with_one_full_credit_answer() {
    let body = QuestionBody::MultipleChoice { options: vec!["10 horas".into(), "11 horas".into(), "12 horas".into()], correct: 3 };
    let xml = bank(question(1, "1.1", "¿Descanso?", body));
    assert!(xml.contains("<qtype>multichoice</qtype>"));
    assert_eq!(count(&xml, "<fraction>1.0000000</fraction>"), 1);
    assert_eq!(fraction_of(&xml, "12 horas"), "1.0000000");
    assert_eq!(fraction_of(&xml, "10 horas"), "0.0000000");
    assert!(xml.contains("<single>1</single>") && xml.contains("<shuffleanswers>1</shuffleanswers>"));
    assert!(xml.contains("<answernumbering>abc</answernumbering>"));
}

#[test]
fn should_write_true_false_with_the_right_value_at_full_credit() {
    let xml = bank(question(1, "1.1", "¿Cierto?", QuestionBody::TrueFalse { correct: false }));
    assert!(xml.contains("<qtype>truefalse</qtype>"));
    assert_eq!(fraction_of(&xml, "Verdadero"), "0.0000000");
    assert_eq!(fraction_of(&xml, "Falso"), "1.0000000");
    let true_id = xml.split("<trueanswer>").nth(1).unwrap().split('<').next().unwrap();
    let false_id = xml.split("<falseanswer>").nth(1).unwrap().split('<').next().unwrap();
    assert_ne!(true_id, false_id);
    assert!(xml.contains(&format!("<answer id=\"{true_id}\">")) && xml.contains(&format!("<answer id=\"{false_id}\">")));
}

#[test]
fn should_write_numerical_with_tolerance() {
    let xml = bank(question(1, "1.1", "¿Cuánto?", QuestionBody::Numerical { value: 19.0, tolerance: 0.5 }));
    assert!(xml.contains("<qtype>numerical</qtype>"));
    assert_eq!(fraction_of(&xml, "19"), "1.0000000");
    assert!(xml.contains("<tolerance>0.5</tolerance>"));
    assert!(xml.contains("<numerical_option id=\"") && xml.contains("<showunits>3</showunits>"));
}

#[test]
fn should_write_calculated_with_formula_and_dataset_per_variable() {
    let xml = bank(calculated(vec![variable("a", 1.0, 5.0), variable("b", 2.0, 9.5)], 1, 4));
    assert!(xml.contains("<qtype>calculated</qtype>"));
    assert!(xml.contains("<answertext>{a} * 2</answertext>"));
    assert_eq!(count(&xml, "<dataset_definition id="), 2);
    assert!(xml.contains("<name>a</name>") && xml.contains("<options>uniform:1:5:1</options>"));
    assert!(xml.contains("<options>uniform:2:9.5:1</options>"));
    assert_eq!(count(&xml, "<itemcount>4</itemcount>"), 2);
    assert_eq!(count(&xml, "<dataset_item id="), 8);
    assert!(xml.contains("<tolerance>0.01</tolerance>") && xml.contains("<tolerancetype>1</tolerancetype>"));
    let values: Vec<f64> = xml.split("<value>").skip(1).take(4).map(|s| s.split('<').next().unwrap().parse().unwrap()).collect();
    assert!(values.iter().all(|v| (1.0..=5.0).contains(v)), "{values:?}");
}

#[test]
fn should_write_calculated_when_min_equals_max_and_one_item() {
    let xml = bank(calculated(vec![variable("a", 3.0, 3.0)], 0, 1));
    assert!(xml.contains("<options>uniform:3:3:0</options>"));
    assert!(xml.contains("<itemcount>1</itemcount>"));
    assert_eq!(count(&xml, "<dataset_item id="), 1);
    assert!(xml.contains("<value>3</value>"));
}

#[test]
fn should_give_same_numbers_when_built_twice() {
    let plan = plan_with_questions(vec![calculated(vec![variable("a", 1.0, 100.0)], 2, 10)]);
    assert_eq!(mbz_bytes(&plan).unwrap(), mbz_bytes(&plan).unwrap());
}

#[test]
fn should_refuse_to_build_when_a_question_has_no_module() {
    let course = load_course(Path::new("tests/fixtures/mini/course.toml")).unwrap();
    let mut course = course;
    course.questions[1].unit = "9.9".into();
    let error = mbz_bytes(&plan_course(&course)).unwrap_err();
    assert!(error.0.contains('2') && error.0.contains("9.9"), "{}", error.0);
}
