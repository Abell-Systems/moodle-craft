#![allow(dead_code)]

pub mod office;

use std::collections::BTreeMap;
use std::io::Read;

use moodle_craft_application::{CoursePlan, QuizPlan, SectionPlan};
use moodle_craft_domain::{Question, QuestionBody};

/// The files of a `.mbz` (gzip-compressed tar) by path.
pub fn files(bytes: &[u8]) -> BTreeMap<String, String> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
    archive
        .entries()
        .unwrap()
        .map(|entry| {
            let mut entry = entry.unwrap();
            let path = entry.path().unwrap().to_string_lossy().into_owned();
            let mut text = String::new();
            entry.read_to_string(&mut text).unwrap();
            (path, text)
        })
        .collect()
}

pub fn section(name: &str) -> SectionPlan {
    SectionPlan { name: name.into(), category: name.into(), pages: vec![], graded_items: vec![], exercises: None, quiz: None, materials: vec![] }
}

pub fn plan(names: &[&str]) -> CoursePlan {
    CoursePlan {
        name: "Course".into(),
        short_name: "COURSE".into(),
        total_points: 100.0,
        sections: names.iter().map(|n| section(n)).collect(),
        general_materials: vec![],
        links: vec![],
        unplaced_questions: vec![],
    }
}

pub fn question(n: u32, unit: &str, prompt: &str, body: QuestionBody) -> Question {
    Question {
        n,
        prompt: prompt.into(),
        kind: "normal".into(),
        answer: "model answer".into(),
        unit: unit.into(),
        criterion: "c".into(),
        checks: vec![],
        origin: "author".into(),
        approved_by: String::new(),
        approval_date: String::new(),
        model: String::new(),
        proposed_on: String::new(),
        input: String::new(),
        body,
    }
}

/// One module "Module 1" whose quiz holds `questions`.
pub fn plan_with_questions(questions: Vec<Question>) -> CoursePlan {
    let mut plan = plan(&["Module 1"]);
    plan.sections[0].pages = vec!["1.1 Unit 1.1".into()];
    plan.sections[0].quiz = Some(QuizPlan { name: "Cuestionario Module 1".into(), max: 0.0, time_limit_minutes: 0, hide_ai_prompt: false, draw: 0, attempts: 0, open: 0, close: 0, questions });
    plan
}
