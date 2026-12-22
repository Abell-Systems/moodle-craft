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

use activity::Activity;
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

    // The announcements forum and the question bank sit in the general section, then a page per unit.
    let mut placed = vec![
        place("forum", "Avisos", &sections[0], &mut ids),
        place("qbank", activity::BANK_NAME, &sections[0], &mut ids),
    ];
    for (planned, section) in plan.sections.iter().zip(&sections[1..]) {
        for title in &planned.pages {
            placed.push(place("page", title, section, &mut ids));
        }
    }

    let questions: Vec<&Question> = plan.sections.iter().filter_map(|s| s.quiz.as_ref()).flat_map(|q| q.questions.iter()).collect();
    let bank_at = &placed[1];
    let bank = questions::write_questions_xml(&plan.name, bank_at.context, bank_at.activity.cmid, &questions, &mut ids)?;
    package.add("questions.xml", bank.xml);

    for p in &placed {
        match p.activity.kind {
            "forum" => activity::write_forum(&mut package, &p.activity, p.instance, p.context),
            "qbank" => activity::write_qbank(&mut package, &p.activity, p.instance, p.context, &bank.category_ids),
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
