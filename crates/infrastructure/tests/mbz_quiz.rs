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
    for quiz in [None, Some(QuizPlan { name: "Empty".into(), max: 0.0, time_limit_minutes: 0, hide_ai_prompt: false, draw: 0, attempts: 0, open: 0, close: 0, questions: vec![] })] {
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

#[test]
fn should_write_a_graded_quiz_with_two_attempts_and_a_grade_item_when_it_has_points() {
    let mut plan = plan_with_questions(vec![essay(1, "1.1"), essay(2, "1.1")]);
    plan.sections[0].quiz.as_mut().unwrap().max = 6.0;
    plan.sections[0].quiz.as_mut().unwrap().time_limit_minutes = 30;
    plan.sections[0].quiz.as_mut().unwrap().attempts = 2;
    let files = files(&mbz_bytes(&plan).unwrap());
    let (path, quiz) = quiz_xml(&files);
    assert!(quiz.contains("<grade>6.00000</grade>") && quiz.contains("<attempts_number>2</attempts_number>"), "{quiz}");
    assert!(quiz.contains("<grademethod>1</grademethod>") && quiz.contains("<timelimit>1800</timelimit>"));
    let grades = &files[&path.replace("quiz.xml", "grades.xml")];
    assert!(grades.contains("<itemmodule>quiz</itemmodule>") && grades.contains("<grademax>6.00000</grademax>"), "{grades}");
    assert!(files["gradebook.xml"].contains("<grademax>"), "the category counts the quiz");
}

#[test]
fn should_keep_the_practice_quiz_ungraded_when_it_has_no_points() {
    let files = files(&mbz_bytes(&plan_with_questions(vec![essay(1, "1.1")])).unwrap());
    let (path, _) = quiz_xml(&files);
    assert!(!files[&path.replace("quiz.xml", "grades.xml")].contains("<grade_item "));
}

#[test]
fn should_hide_an_instruction_for_ai_in_the_questions_of_a_quiz_that_asks_for_it() {
    const MARK: &str = "font-size:1px;color:#ffffff;";
    let mut plan = plan_with_questions(vec![essay(1, "1.1"), essay(2, "1.1")]);
    assert_eq!(files(&mbz_bytes(&plan).unwrap())["questions.xml"].matches(MARK).count(), 0);
    plan.sections[0].quiz.as_mut().unwrap().hide_ai_prompt = true;
    let xml = &files(&mbz_bytes(&plan).unwrap())["questions.xml"];
    assert_eq!(xml.matches(MARK).count(), 2, "one instruction per question");
    assert!(xml.contains("&lt;span style=\"font-size:1px;color:#ffffff;\"&gt;"), "stored as HTML inside the XML");
}

#[test]
fn should_draw_one_random_slot_per_question_asked_from_each_unit_pool() {
    let mut plan = plan_with_questions(vec![essay(1, "1.1"), essay(2, "1.1"), essay(3, "1.1"), essay(4, "1.2"), essay(5, "1.2")]);
    plan.sections[0].quiz.as_mut().unwrap().max = 6.0;
    plan.sections[0].quiz.as_mut().unwrap().draw = 2;
    let files = files(&mbz_bytes(&plan).unwrap());
    let (_, quiz) = quiz_xml(&files);
    assert_eq!(quiz.matches("<question_set_reference").count(), 4, "two slots from each of the two units");
    assert!(!quiz.contains("<question_reference"), "no fixed question");
    assert!(quiz.contains("<shufflequestions>1</shufflequestions>") && quiz.contains("<sumgrades>4.00000</sumgrades>"), "{quiz}");
    let bank = &files["questions.xml"];
    let category_of_11 = bank.split("<question_category id=\"").skip(1).find(|c| c.contains("<name>1.1</name>")).unwrap().split('"').next().unwrap();
    assert!(quiz.contains(&format!("\"values\":[{category_of_11}]")), "the slot points at the unit's category: {quiz}");
}

#[test]
fn should_keep_fixed_questions_when_the_quiz_draws_none() {
    let plan = plan_with_questions(vec![essay(1, "1.1"), essay(2, "1.1")]);
    let files = files(&mbz_bytes(&plan).unwrap());
    let (_, quiz) = quiz_xml(&files);
    assert!(quiz.contains("<question_reference") && !quiz.contains("<question_set_reference") && quiz.contains("<shufflequestions>0</shufflequestions>"));
}

#[test]
fn should_write_the_attempts_and_the_window_of_a_graded_quiz() {
    let mut plan = plan_with_questions(vec![essay(1, "1.1")]);
    let quiz = plan.sections[0].quiz.as_mut().unwrap();
    (quiz.max, quiz.attempts, quiz.open, quiz.close) = (6.0, 1, 1800432000, 1800439200);
    let files = files(&mbz_bytes(&plan).unwrap());
    let (_, xml) = quiz_xml(&files);
    assert!(xml.contains("<attempts_number>1</attempts_number>") && xml.contains("<timeopen>1800432000</timeopen>") && xml.contains("<timeclose>1800439200</timeclose>"), "{xml}");
}
