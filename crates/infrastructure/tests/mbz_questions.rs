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
