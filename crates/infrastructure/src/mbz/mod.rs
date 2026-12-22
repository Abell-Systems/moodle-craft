//! Writes a Moodle 5.1 course backup (`.mbz`: a gzip-compressed tar of XML files).

mod activity;
mod backup_xml;
mod course;
mod ids;
mod package;
mod questions;
mod section;
pub mod xml;

use std::fmt;
use std::path::Path;

use moodle_craft_application::CoursePlan;

use activity::{Activity, QuizData};
use questions::QuizContext;
use moodle_craft_domain::Question;
use section::Section;
pub use ids::Ids;

#[derive(Debug)]
pub struct MbzError(pub String);

impl fmt::Display for MbzError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No se pudo escribir el paquete de Moodle: {}.", self.0)
    }
}

impl std::error::Error for MbzError {}

/// An activity with the ids Moodle needs for it.
struct Placed {
    activity: Activity,
    instance: u32,
    context: u32,
}

/// Where a quiz sits among the placed activities and which questions it uses.
struct QuizAt<'a> {
    placed: usize,
    name: &'a str,
    first: usize,
    len: usize,
}

fn place(kind: &'static str, title: &str, section: &Section, ids: &mut Ids) -> Placed {
    Placed {
        activity: Activity { cmid: ids.next(), kind, title: title.to_string(), section_id: section.id, section_number: section.number },
        instance: ids.next(),
        context: ids.next(),
    }
}

/// The package of a course plan. The same plan always gives the same bytes.
pub fn mbz_bytes(plan: &CoursePlan) -> Result<Vec<u8>, MbzError> {
    let mut ids = Ids::default();
    let mut package = package::Package::default();
    package.add_static_files();
    let sections = section::allocate(plan, &mut ids);

    // The announcements forum and the question bank sit in the general section; then, per module, a page per
    // unit and its quiz (if it has questions).
    let mut placed = vec![
        place("forum", "Avisos", &sections[0], &mut ids),
        place("qbank", activity::BANK_NAME, &sections[0], &mut ids),
    ];
    let mut questions: Vec<&Question> = Vec::new();
    let mut quizzes: Vec<QuizAt> = Vec::new();
    for (planned, section) in plan.sections.iter().zip(&sections[1..]) {
        for title in &planned.pages {
            placed.push(place("page", title, section, &mut ids));
        }
        if let Some(quiz) = planned.quiz.as_ref().filter(|q| !q.questions.is_empty()) {
            quizzes.push(QuizAt { placed: placed.len(), name: &quiz.name, first: questions.len(), len: quiz.questions.len() });
            placed.push(place("quiz", &quiz.name, section, &mut ids));
            questions.extend(quiz.questions.iter());
        }
    }

    let bank_at = &placed[1];
    let contexts: Vec<QuizContext> =
        quizzes.iter().map(|q| QuizContext { context: placed[q.placed].context, cmid: placed[q.placed].activity.cmid, name: q.name }).collect();
    let bank = questions::write_questions_xml(&plan.name, bank_at.context, bank_at.activity.cmid, &questions, &contexts, &mut ids);
    package.add("questions.xml", bank.xml.clone());

    for (index, p) in placed.iter().enumerate() {
        match p.activity.kind {
            "forum" => activity::write_forum(&mut package, &p.activity, p.instance, p.context),
            "qbank" => activity::write_qbank(&mut package, &p.activity, p.instance, p.context, &bank.category_ids),
            "quiz" => {
                let (n, quiz) = quizzes.iter().enumerate().find(|(_, q)| q.placed == index).expect("every quiz was planned");
                let mut category_ids = bank.category_ids[2..].to_vec();
                category_ids.extend(bank.quiz_category_ids[n]);
                let data = QuizData { name: quiz.name, entry_ids: &bank.entry_ids[quiz.first..quiz.first + quiz.len], category_ids };
                activity::write_quiz(&mut package, &p.activity, p.instance, p.context, &data, &mut ids);
            }
            _ => activity::write_page(&mut package, &p.activity, p.instance, p.context),
        }
    }
    let listed: Vec<Activity> = placed.into_iter().map(|p| p.activity).collect();
    section::write_sections(&sections, &listed, &mut package);
    course::write_course(plan, &mut package);
    backup_xml::write_manifest(plan, &sections, &listed, &mut package);
    package.finish()
}

pub fn write_mbz(plan: &CoursePlan, out: &Path) -> Result<(), MbzError> {
    let bytes = mbz_bytes(plan)?;
    std::fs::write(out, bytes).map_err(|e| MbzError(format!("{}: {e}", out.display())))
}
