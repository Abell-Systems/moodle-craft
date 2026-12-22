mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::{files, plan, plan_with_questions, question};
use moodle_craft_application::QuizPlan;
use moodle_craft_domain::{Question, QuestionBody};
use moodle_craft_infrastructure::mbz_bytes;

fn essay(n: u32, unit: &str) -> Question {
    question(n, unit, &format!("Question {n}"), QuestionBody::Essay)
}

fn quiz_xml(files: &BTreeMap<String, String>) -> (&String, &String) {
    files.iter().find(|(p, _)| p.starts_with("activities/quiz_") && p.ends_with("/quiz.xml")).expect("a quiz")
}

/// Bank entry id of each question name, from `questions.xml`.
fn entry_ids(questions: &str) -> BTreeMap<String, String> {
    questions
        .split("<question_bank_entry id=\"")
        .skip(1)
        .map(|chunk| {
            let id = chunk.split('"').next().unwrap().to_string();
            let name = chunk.split("<name>").nth(1).unwrap().split('<').next().unwrap().to_string();
            (name, id)
        })
        .collect()
}

fn referenced_entries(quiz: &str) -> Vec<String> {
    quiz.split("<questionbankentryid>").skip(1).map(|s| s.split('<').next().unwrap().to_string()).collect()
}

#[test]
fn should_write_review_options_that_hide_answers() {
    let files = files(&mbz_bytes(&plan_with_questions(vec![essay(1, "1.1"), essay(2, "1.1")])).unwrap());
    let (path, quiz) = quiz_xml(&files);
    for field in ["reviewattempt", "reviewcorrectness", "reviewmarks"] {
        assert!(quiz.contains(&format!("<{field}>4096</{field}>")), "{field}");
    }
    for field in ["reviewspecificfeedback", "reviewgeneralfeedback", "reviewrightanswer", "reviewoverallfeedback"] {
        assert!(quiz.contains(&format!("<{field}>0</{field}>")), "{field}");
    }
    assert!(quiz.contains("<name>Cuestionario Module 1</name>"));
    assert!(quiz.contains("<grade>0.00000</grade>") && quiz.contains("<attempts_number>0</attempts_number>"));
    assert!(quiz.contains("<preferredbehaviour>deferredfeedback</preferredbehaviour>"));
    assert!(quiz.contains("<sumgrades>2.00000</sumgrades>"));
    // the section lists the quiz, and the manifest too
    let cmid = path.split('_').nth(1).unwrap().split('/').next().unwrap();
    assert!(files["sections/section_2/section.xml"].contains(cmid));
    assert!(files["moodle_backup.xml"].contains("<modulename>quiz</modulename>"));
}

#[test]
fn should_write_one_slot_per_question_in_order() {
    // quiz order P1, P2, P3 while the bank groups by unit (P1, P3, P2)
    let plan = plan_with_questions(vec![essay(1, "1.1"), essay(2, "1.2"), essay(3, "1.1")]);
    let files = files(&mbz_bytes(&plan).unwrap());
    let entries = entry_ids(&files["questions.xml"]);
    let (_, quiz) = quiz_xml(&files);
    for slot in 1..=3 {
        assert!(quiz.contains(&format!("<slot>{slot}</slot>")));
    }
    assert_eq!(referenced_entries(quiz), [entries["P1"].clone(), entries["P2"].clone(), entries["P3"].clone()]);
}

#[test]
fn should_write_no_quiz_when_module_has_no_questions() {
    let mut plan = plan(&["Module 1"]);
    for quiz in [None, Some(QuizPlan { name: "Empty".into(), questions: vec![] })] {
        plan.sections[0].quiz = quiz;
        let files = files(&mbz_bytes(&plan).unwrap());
        assert!(!files.keys().any(|p| p.starts_with("activities/quiz_")));
        assert!(!files["moodle_backup.xml"].contains("<modulename>quiz</modulename>"));
    }
}

#[test]
fn should_keep_unique_ids_and_slot_order_with_120_questions() {
    let units = ["1.1", "1.2", "1.3", "1.4", "1.5", "1.6"];
    let questions: Vec<Question> = (1..=120).map(|n| essay(n, units[(n as usize) % 6])).collect();
    let files = files(&mbz_bytes(&plan_with_questions(questions)).unwrap());
    let entries = entry_ids(&files["questions.xml"]);
    assert_eq!(entries.len(), 120);
    assert_eq!(entries.values().collect::<BTreeSet<_>>().len(), 120, "bank entry ids are unique");
    let (_, quiz) = quiz_xml(&files);
    let expected: Vec<String> = (1..=120).map(|n| entries[&format!("P{n}")].clone()).collect();
    assert_eq!(referenced_entries(quiz), expected, "slots follow question order");
    assert!(quiz.contains("<sumgrades>120.00000</sumgrades>") && quiz.contains("<slot>120</slot>"));
    let instance_ids: BTreeSet<&str> = quiz.split("<question_instance id=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect();
    assert_eq!(instance_ids.len(), 120, "question instance ids are unique");
}
