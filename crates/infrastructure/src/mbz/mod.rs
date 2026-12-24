//! Writes a Moodle 5.1 course backup (`.mbz`: a gzip-compressed tar of XML files).

mod activity;
mod backup_xml;
mod course;
mod files;
mod gradebook;
mod ids;
mod package;
mod questions;
mod section;
pub mod xml;

use std::fmt;
use std::path::Path;

use moodle_craft_application::CoursePlan;

use activity::{Activity, AssignGrade, QuizData, Slot};
use questions::QuizContext;
use moodle_craft_domain::Question;
use section::Section;
pub use ids::Ids;
use moodle_craft_application::MAX_MATERIAL_BYTES;
use files::StoredFile;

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
    /// Index of the plan section the quiz belongs to.
    section: usize,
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

/// The package of a course plan that has no documents to show to the students.
pub fn mbz_bytes(plan: &CoursePlan) -> Result<Vec<u8>, MbzError> {
    mbz_bytes_in(plan, Path::new("."))
}

/// A visible document: where it sits among the placed activities and its record.
fn read_material(base: &Path, file: &str) -> Result<Option<Vec<u8>>, MbzError> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let missing = || MbzError(format!("no se encuentra el documento «{name}» que debía ir en el curso"));
    // Only files inside the course folder travel in the course.
    let inside = Path::new(file).components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if !inside {
        return Err(missing());
    }
    let path = base.join(file);
    let size = std::fs::metadata(&path).map_err(|_| missing())?.len();
    if size > MAX_MATERIAL_BYTES {
        return Ok(None);
    }
    std::fs::read(&path).map(Some).map_err(|_| missing())
}

/// The package of a course plan; the documents shown to the students are read from the course folder `base`.
/// The same plan and files always give the same bytes.
pub fn mbz_bytes_in(plan: &CoursePlan, base: &Path) -> Result<Vec<u8>, MbzError> {
    if let Some((n, unit)) = plan.unplaced_questions.first() {
        return Err(MbzError(format!("la pregunta {n} apunta a la unidad «{unit}», que no está en ningún módulo")));
    }
    let mut ids = Ids::default();
    let mut package = package::Package::default();
    package.add_static_files();
    let sections = section::allocate(plan, &mut ids);
    let grades = gradebook::allocate(plan, &mut ids);

    // The announcements forum and the question bank sit in the general section; then, per module, a page per
    // unit and its quiz (if it has questions).
    let mut placed = vec![
        place("forum", "Avisos", &sections[0], &mut ids),
        place("qbank", activity::BANK_NAME, &sections[0], &mut ids),
    ];
    // Documents shown to the students: the placed activity (by index) and its file.
    let mut stored: Vec<(usize, StoredFile)> = Vec::new();
    let mut place_materials = |placed: &mut Vec<Placed>, materials: &[moodle_craft_application::MaterialPlan], section: &Section, ids: &mut Ids| -> Result<(), MbzError> {
        for m in materials {
            let Some(bytes) = read_material(base, &m.file)? else { continue };
            let at = place("resource", &m.title, section, ids);
            stored.push((placed.len(), StoredFile { id: ids.next(), context: at.context, name: m.title.clone(), bytes }));
            placed.push(at);
        }
        Ok(())
    };
    place_materials(&mut placed, &plan.general_materials, &sections[0], &mut ids)?;
    // Links to videos and web pages: the placed activity (by index) and its address.
    let mut links: Vec<(usize, &str)> = Vec::new();
    for link in &plan.links {
        links.push((placed.len(), &link.url));
        placed.push(place("url", &link.title, &sections[0], &mut ids));
    }
    let mut questions: Vec<&Question> = Vec::new();
    let mut hidden: Vec<bool> = Vec::new();
    let mut quizzes: Vec<QuizAt> = Vec::new();
    for (at, (planned, section)) in plan.sections.iter().zip(&sections[1..]).enumerate() {
        for title in &planned.pages {
            placed.push(place("page", title, section, &mut ids));
        }
        place_materials(&mut placed, &planned.materials, section, &mut ids)?;
        if let Some(quiz) = planned.quiz.as_ref().filter(|q| !q.questions.is_empty()) {
            quizzes.push(QuizAt { placed: placed.len(), section: at, name: &quiz.name, first: questions.len(), len: quiz.questions.len() });
            placed.push(place("quiz", &quiz.name, section, &mut ids));
            questions.extend(quiz.questions.iter());
            hidden.extend(quiz.questions.iter().map(|_| quiz.hide_ai_prompt));
        }
        for item in &planned.graded_items {
            placed.push(place("assign", &item.name, section, &mut ids));
        }
    }

    let bank_at = &placed[1];
    let contexts: Vec<QuizContext> =
        quizzes.iter().map(|q| QuizContext { context: placed[q.placed].context, cmid: placed[q.placed].activity.cmid, name: q.name }).collect();
    let bank = questions::write_questions_xml(&plan.name, bank_at.context, bank_at.activity.cmid, &questions, &hidden, &contexts, &mut ids);
    package.add("questions.xml", bank.xml.clone());

    for (index, p) in placed.iter().enumerate() {
        match p.activity.kind {
            "forum" => activity::write_forum(&mut package, &p.activity, p.instance, p.context),
            "qbank" => activity::write_qbank(&mut package, &p.activity, p.instance, p.context, &bank.category_ids),
            "quiz" => {
                let (n, quiz) = quizzes.iter().enumerate().find(|(_, q)| q.placed == index).expect("every quiz was planned");
                let mut category_ids = bank.category_ids[2..].to_vec();
                category_ids.extend(bank.quiz_category_ids[n]);
                let section = quiz.section;
                let grade = grades.as_ref().and_then(|g| g.sections[section].quiz.as_ref().map(|item| (item, g.sections[section].category)));
                let planned_quiz = plan.sections[section].quiz.as_ref().expect("a planned quiz");
                let slots = quiz_slots(&planned_quiz.questions, planned_quiz.draw, &bank.entry_ids[quiz.first..quiz.first + quiz.len], &bank.unit_categories);
                let (max, time_limit_minutes) = plan.sections[section].quiz.as_ref().map_or((0.0, 0), |q| (q.max, q.time_limit_minutes));
                let data = QuizData { name: quiz.name, slots: &slots, bank_context: bank_at.context, shuffle: planned_quiz.draw > 0, attempts: planned_quiz.attempts, open: planned_quiz.open, close: planned_quiz.close, category_ids, grade, max, time_limit_minutes };
                activity::write_quiz(&mut package, &p.activity, p.instance, p.context, &data, &mut ids);
            }
            "assign" => {
                let (planned, grade, category) = assign_grade(plan, grades.as_ref(), &placed, index);
                activity::write_assign(&mut package, &p.activity, p.instance, p.context, planned, &AssignGrade { item: grade, category }, &mut ids);
            }
            "url" => {
                let (_, address) = links.iter().find(|(at, _)| *at == index).expect("every url has its address");
                activity::write_url(&mut package, &p.activity, p.instance, p.context, address);
            }
            "resource" => {
                let (_, file) = stored.iter().find(|(at, _)| *at == index).expect("every resource has its file");
                activity::write_resource(&mut package, &p.activity, p.instance, p.context, file.id);
            }
            _ => activity::write_page(&mut package, &p.activity, p.instance, p.context),
        }
    }
    if !stored.is_empty() {
        let all: Vec<StoredFile> = stored.into_iter().map(|(_, f)| f).collect();
        package.add("files.xml", files::files_xml(&all));
        for f in all {
            package.add_bytes(&f.blob_path(), f.bytes);
        }
    }
    let listed: Vec<Activity> = placed.into_iter().map(|p| p.activity).collect();
    section::write_sections(&sections, &listed, &mut package);
    gradebook::write_gradebook(plan, grades.as_ref(), &mut package);
    course::write_course(plan, &mut package);
    backup_xml::write_manifest(plan, &sections, &listed, &mut package);
    package.finish()
}

pub fn write_mbz(plan: &CoursePlan, out: &Path) -> Result<(), MbzError> {
    write_mbz_in(plan, Path::new("."), out)
}

/// Like `write_mbz`, with the documents shown to the students read from the course folder `base`.
pub fn write_mbz_in(plan: &CoursePlan, base: &Path, out: &Path) -> Result<(), MbzError> {
    let bytes = mbz_bytes_in(plan, base)?;
    std::fs::write(out, bytes).map_err(|e| MbzError(format!("{}: {e}", out.display())))
}

/// The graded item, grade item and grade category of the assignment placed at `index`: the n-th assignment of its section.
fn assign_grade<'a>(plan: &'a CoursePlan, grades: Option<&'a gradebook::Gradebook>, placed: &[Placed], index: usize) -> (&'a moodle_craft_application::GradedItem, &'a gradebook::Item, u32) {
    let activity = &placed[index].activity;
    let before = placed[..index].iter().filter(|p| p.activity.kind == "assign" && p.activity.section_id == activity.section_id).count();
    let section = activity.section_number - 1;
    let grades = grades.expect("an assignment implies a gradebook");
    (&plan.sections[section].graded_items[before], &grades.sections[section].assigns[before], grades.sections[section].category)
}

/// Every question as a fixed slot, or (`draw` > 0) `draw` random slots from the pool of each unit, capped at the pool size.
fn quiz_slots(questions: &[Question], draw: u32, entries: &[u32], categories: &std::collections::BTreeMap<String, u32>) -> Vec<Slot> {
    if draw == 0 {
        return entries.iter().map(|e| Slot::Fixed(*e)).collect();
    }
    let mut pools: Vec<(&str, u32)> = Vec::new();
    for q in questions {
        match pools.iter_mut().find(|p| p.0 == q.unit) {
            Some(p) => p.1 += 1,
            None => pools.push((&q.unit, 1)),
        }
    }
    pools.iter().flat_map(|(unit, n)| (0..draw.min(*n)).map(|_| Slot::Random(categories[*unit]))).collect()
}
