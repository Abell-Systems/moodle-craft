//! What the Moodle course contains, derived from the course model: one section per module.

use moodle_craft_domain::{Course, Link, Module, Question, QuestionBody, Rubric, Source};

#[derive(Debug, Clone, PartialEq)]
pub struct CriterionPlan {
    pub name: String,
    pub points: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GradedItem {
    pub name: String,
    pub max: f64,
    pub criteria: Vec<CriterionPlan>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Exercises {
    pub name: String,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuizPlan {
    pub name: String,
    /// Points the quiz grades by itself; 0 is a practice quiz that does not count.
    pub max: f64,
    /// Minutes the students get; 0 means no limit (a practice quiz).
    pub time_limit_minutes: u32,
    /// Hide an instruction for AI assistants in each question (graded quizzes only).
    pub hide_ai_prompt: bool,
    /// Questions drawn at random from each unit's pool; 0 asks every question.
    pub draw: u32,
    /// Attempts allowed; 0 is unlimited (a practice quiz).
    pub attempts: u32,
    /// Unix seconds the quiz opens and closes; 0 is never.
    pub open: i64,
    pub close: i64,
    pub questions: Vec<Question>,
}

/// A document the teacher chose to show to the students.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialPlan {
    /// The file name without folders (`policy.md`).
    pub title: String,
    /// The path as in `course.toml` (`sources/policy.md`).
    pub file: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SectionPlan {
    pub name: String,
    /// Grade category: the module name.
    pub category: String,
    /// One page per unit.
    pub pages: Vec<String>,
    pub graded_items: Vec<GradedItem>,
    pub exercises: Option<Exercises>,
    pub quiz: Option<QuizPlan>,
    /// Documents shown to the students in this module.
    pub materials: Vec<MaterialPlan>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoursePlan {
    pub name: String,
    pub short_name: String,
    pub total_points: f64,
    pub sections: Vec<SectionPlan>,
    /// Visible documents that belong to no module (no unit, or a unit that is in none).
    pub general_materials: Vec<MaterialPlan>,
    /// Links to videos and web pages, in the general section.
    pub links: Vec<Link>,
    /// Questions (number, unit) whose unit is in no module: they would be left out of the course.
    pub unplaced_questions: Vec<(u32, String)>,
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn graded_items(module: &Module, rubrics: &[&Rubric]) -> Vec<GradedItem> {
    if !rubrics.is_empty() {
        return rubrics
            .iter()
            .map(|r| {
                let criteria: Vec<CriterionPlan> =
                    r.criteria.iter().map(|c| CriterionPlan { name: c.name.clone(), points: c.points }).collect();
                GradedItem { name: format!("Rúbrica {}", r.name), max: round3(criteria.iter().map(|c| c.points).sum()), criteria }
            })
            .collect();
    }
    // A module without a rubric gets one single-criterion deliverable so the points still add up.
    let remaining = round3(module.points - module.exercise_points - module.quiz_points);
    if remaining == 0.0 {
        return Vec::new();
    }
    vec![GradedItem {
        name: format!("Entregable {}", module.name),
        max: remaining,
        criteria: vec![CriterionPlan { name: "Entregable".into(), points: remaining }],
    }]
}

/// Graded quizzes are timed: the module's minutes, or the sum of what each question needs (short enough that looking things up does not pay).
pub(crate) fn quiz_minutes(module: &Module, questions: &[Question]) -> u32 {
    if module.quiz_points <= 0.0 {
        return 0;
    }
    if module.quiz_minutes > 0 {
        return module.quiz_minutes;
    }
    let minutes = |q: &Question| match q.body {
        QuestionBody::Essay => 10.0,
        QuestionBody::Calculated { .. } => 3.0,
        QuestionBody::Numerical { .. } => 2.0,
        _ => 1.0,
    };
    if module.quiz_draw == 0 {
        return questions.iter().map(|q| minutes(q) as u32).sum();
    }
    // A random quiz asks `quiz_draw` questions of each unit pool: the pool's average time per question, times the slots.
    let mut pools: Vec<(&str, f64, u32)> = Vec::new();
    for q in questions {
        match pools.iter_mut().find(|p| p.0 == q.unit) {
            Some(p) => (p.1, p.2) = (p.1 + minutes(q), p.2 + 1),
            None => pools.push((&q.unit, minutes(q), 1)),
        }
    }
    pools.iter().map(|(_, total, n)| (total / *n as f64 * module.quiz_draw.min(*n) as f64).ceil() as u32).sum()
}

fn section(course: &Course, module: &Module) -> SectionPlan {
    let rubrics: Vec<&Rubric> = course.rubrics.iter().filter(|r| r.module == module.id).collect();
    let questions: Vec<Question> =
        course.questions.iter().filter(|q| module.units.iter().any(|u| u.id == q.unit)).cloned().collect();
    SectionPlan {
        name: module.name.clone(),
        category: module.name.clone(),
        pages: module.units.iter().map(|u| format!("{} {}", u.id, u.title)).collect(),
        graded_items: graded_items(module, &rubrics),
        exercises: (module.exercise_points != 0.0)
            .then(|| Exercises { name: format!("Ejercicios {}", module.name), max: module.exercise_points }),
        quiz: (!questions.is_empty()).then(|| QuizPlan {
            name: format!("Cuestionario {}", module.name),
            max: module.quiz_points,
            time_limit_minutes: quiz_minutes(module, &questions),
            hide_ai_prompt: module.hide_ai_prompt && module.quiz_points > 0.0,
            draw: if module.quiz_points > 0.0 { module.quiz_draw } else { 0 },
            attempts: if module.quiz_points <= 0.0 { 0 } else if module.quiz_attempts > 0 { module.quiz_attempts } else { 2 },
            open: module.quiz_open.filter(|_| module.quiz_points > 0.0).map_or(0, |m| m.unix),
            close: module.quiz_close.filter(|_| module.quiz_points > 0.0).map_or(0, |m| m.unix),
            questions,
        }),
        materials: course.sources.iter().filter(|s| s.student_visible && s.unit.as_ref().is_some_and(|u| module.units.iter().any(|x| &x.id == u))).map(material).collect(),
    }
}

fn material(source: &Source) -> MaterialPlan {
    material_of(&source.file)
}

fn material_of(file: &str) -> MaterialPlan {
    MaterialPlan { title: file.rsplit(['/', '\\']).next().unwrap_or(file).to_string(), file: file.to_string() }
}

pub fn plan_course(course: &Course) -> CoursePlan {
    CoursePlan {
        name: course.name.clone(),
        short_name: "COURSE".into(),
        total_points: course.total_points,
        sections: course.modules.iter().map(|m| section(course, m)).collect(),
        links: course.links.clone(),
        general_materials: course
            .sources
            .iter()
            .filter(|s| s.student_visible && !s.unit.as_ref().is_some_and(|u| course.modules.iter().any(|m| m.units.iter().any(|x| &x.id == u))))
            .map(material)
            .chain(course.extra_materials.iter().map(|f| material_of(f)))
            .collect(),
        unplaced_questions: course
            .questions
            .iter()
            .filter(|q| !course.modules.iter().any(|m| m.units.iter().any(|u| u.id == q.unit)))
            .map(|q| (q.n, q.unit.clone()))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use moodle_craft_domain::{Criterion, QuestionBody, Unit};

    fn unit(id: &str) -> Unit {
        Unit { id: id.into(), title: format!("Unit {id}"), outcomes: vec![], evidence_for: vec![] }
    }

    fn module(id: &str, name: &str, points: f64, units: &[&str]) -> Module {
        Module {
            id: id.into(),
            name: name.into(),
            hours: 10,
            points,
            exercise_points: 0.0,
            quiz_points: 0.0,
            quiz_minutes: 0,
            hide_ai_prompt: false,
            quiz_draw: 0,
            quiz_attempts: 0,
            quiz_open: None,
            quiz_close: None,
            units: units.iter().map(|u| unit(u)).collect(),
        }
    }

    fn question(n: u32, unit: &str) -> Question {
        Question {
            n,
            prompt: format!("p{n}"),
            kind: "normal".into(),
            answer: "a".into(),
            unit: unit.into(),
            criterion: "c".into(),
            checks: vec![],
            origin: "author".into(),
            approved_by: String::new(),
            approval_date: String::new(),
            model: String::new(),
            proposed_on: String::new(),
            input: String::new(),
            body: QuestionBody::Essay,
        }
    }

    fn course() -> Course {
        let criteria = ["Colección y preparación", "Búsqueda y uso", "Citas y fuentes", "Informe y verificación", "Mantenimiento y limitaciones"]
            .iter()
            .map(|n| Criterion { name: (*n).into(), points: 12.0 })
            .collect();
        Course {
            name: "Mini course".into(),
            total_points: 100.0,
            outcomes: vec![],
            sources: vec![],
            modules: vec![module("m1", "Module 1", 60.0, &["1.1", "1.2"]), module("m2", "Module 2", 40.0, &["2.1"])],
            rubrics: vec![Rubric { id: "r1".into(), name: "Rubric 1".into(), module: "m1".into(), criteria }],
            questions: vec![question(1, "1.1"), question(2, "1.1"), question(3, "1.2")],
            extra_materials: vec![],
            links: vec![],
        }
    }

    fn graded_total(section: &SectionPlan) -> f64 {
        section.exercises.as_ref().map_or(0.0, |e| e.max) + section.graded_items.iter().map(|i| i.max).sum::<f64>()
    }

    #[test]
    fn should_sum_to_100_points_in_plan() {
        let plan = plan_course(&course());
        assert_eq!(plan.total_points, 100.0);
        assert!((plan.sections.iter().map(graded_total).sum::<f64>() - 100.0).abs() < 1e-9);
    }

    #[test]
    fn should_create_one_section_per_module() {
        let plan = plan_course(&course());
        let names: Vec<&str> = plan.sections.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Module 1", "Module 2"]);
        assert_eq!(plan.sections[0].pages, ["1.1 Unit 1.1", "1.2 Unit 1.2"]);
    }

    #[test]
    fn should_create_one_rubric_per_deliverable_with_spec_points() {
        let plan = plan_course(&course());
        let item = &plan.sections[0].graded_items[0];
        assert_eq!(item.name, "Rúbrica Rubric 1");
        assert_eq!(item.max, 60.0);
        assert_eq!(item.criteria.len(), 5);
        assert_eq!((item.criteria[0].name.as_str(), item.criteria[0].points), ("Colección y preparación", 12.0));
    }

    #[test]
    fn should_give_module_without_rubric_one_deliverable_with_its_points() {
        let plan = plan_course(&course());
        let item = &plan.sections[1].graded_items[0];
        assert_eq!((item.name.as_str(), item.max), ("Entregable Module 2", 40.0));
    }

    #[test]
    fn should_keep_exercise_points_apart_from_rubric_points() {
        let mut c = course();
        c.modules[0].exercise_points = 6.0;
        for criterion in &mut c.rubrics[0].criteria {
            criterion.points = 10.8;
        }
        let section = &plan_course(&c).sections[0];
        assert_eq!(section.exercises.as_ref().unwrap().max, 6.0);
        assert!((graded_total(section) - 60.0).abs() < 1e-9);
    }

    #[test]
    fn should_create_one_quiz_per_module_with_its_questions() {
        let plan = plan_course(&course());
        let quiz = plan.sections[0].quiz.as_ref().unwrap();
        assert_eq!(quiz.name, "Cuestionario Module 1");
        assert_eq!(quiz.questions.iter().map(|q| q.n).collect::<Vec<_>>(), [1, 2, 3]);
        assert!(plan.sections[1].quiz.is_none());
    }

    #[test]
    fn should_plan_the_quiz_with_its_points_and_shrink_the_deliverable() {
        let mut c = course();
        c.modules[0].quiz_points = 6.0;
        c.rubrics.clear();
        let plan = plan_course(&c);
        assert_eq!(plan.sections[0].quiz.as_ref().unwrap().max, 6.0);
        assert!((graded_total(&plan.sections[0]) - (c.modules[0].points - 6.0)).abs() < 1e-9);
    }

    #[test]
    fn should_give_a_graded_quiz_a_time_limit_from_its_questions_when_the_module_sets_none() {
        let mut c = course();
        c.modules[0].quiz_points = 6.0;
        // Three essays at 10 minutes each.
        assert_eq!(plan_course(&c).sections[0].quiz.as_ref().unwrap().time_limit_minutes, 30);
    }

    #[test]
    fn should_use_the_minutes_the_module_sets_for_its_quiz() {
        let mut c = course();
        c.modules[0].quiz_points = 6.0;
        c.modules[0].quiz_minutes = 20;
        assert_eq!(plan_course(&c).sections[0].quiz.as_ref().unwrap().time_limit_minutes, 20);
    }

    #[test]
    fn should_plan_the_hidden_prompt_only_for_a_graded_quiz() {
        let mut c = course();
        c.modules[0].hide_ai_prompt = true;
        assert!(!plan_course(&c).sections[0].quiz.as_ref().unwrap().hide_ai_prompt, "a practice quiz needs none");
        c.modules[0].quiz_points = 6.0;
        assert!(plan_course(&c).sections[0].quiz.as_ref().unwrap().hide_ai_prompt);
    }

    #[test]
    fn should_plan_random_slots_only_for_a_graded_quiz() {
        let mut c = course();
        c.modules[0].quiz_draw = 2;
        assert_eq!(plan_course(&c).sections[0].quiz.as_ref().unwrap().draw, 0, "a practice quiz keeps every question");
        c.modules[0].quiz_points = 6.0;
        assert_eq!(plan_course(&c).sections[0].quiz.as_ref().unwrap().draw, 2);
    }

    #[test]
    fn should_time_a_random_quiz_by_the_questions_it_draws_not_the_whole_pool() {
        let mut c = course();
        c.modules[0].quiz_points = 6.0;
        c.modules[0].quiz_draw = 1;
        // Three essays of 10 minutes each in unit 1.1 (and none elsewhere): one slot per unit with questions.
        let units: Vec<_> = c.questions.iter().map(|q| q.unit.clone()).collect();
        let with_questions = units.iter().collect::<std::collections::BTreeSet<_>>().len() as u32;
        assert_eq!(plan_course(&c).sections[0].quiz.as_ref().unwrap().time_limit_minutes, 10 * with_questions);
    }

    #[test]
    fn should_plan_attempts_and_window_only_for_a_graded_quiz() {
        let mut c = course();
        c.modules[0].quiz_attempts = 1;
        c.modules[0].quiz_open = Some(moodle_craft_domain::Moment { unix: 100, offset_minutes: 0 });
        let practice = plan_course(&c).sections[0].quiz.clone().unwrap();
        assert_eq!((practice.attempts, practice.open, practice.close), (0, 0, 0));
        c.modules[0].quiz_points = 6.0;
        let graded = plan_course(&c).sections[0].quiz.clone().unwrap();
        assert_eq!((graded.attempts, graded.open, graded.close), (1, 100, 0));
        c.modules[0].quiz_attempts = 0;
        assert_eq!(plan_course(&c).sections[0].quiz.as_ref().unwrap().attempts, 2, "two attempts unless told otherwise");
    }

    #[test]
    fn should_not_limit_the_time_of_a_practice_quiz() {
        assert_eq!(plan_course(&course()).sections[0].quiz.as_ref().unwrap().time_limit_minutes, 0);
    }

    #[test]
    fn should_omit_quiz_when_module_has_no_questions() {
        let mut c = course();
        c.questions.clear();
        assert!(plan_course(&c).sections.iter().all(|s| s.quiz.is_none()));
    }

    #[test]
    fn should_list_questions_whose_unit_is_in_no_module() {
        let mut c = course();
        c.questions.push(question(9, "9.9"));
        assert_eq!(plan_course(&c).unplaced_questions, [(9, "9.9".to_string())]);
        assert!(plan_course(&course()).unplaced_questions.is_empty());
    }

    #[test]
    fn should_give_empty_plan_when_course_has_no_modules() {
        let mut c = course();
        c.modules.clear();
        assert!(plan_course(&c).sections.is_empty());
    }
}

#[cfg(test)]
mod material_tests {
    use super::*;
    use moodle_craft_domain::{SourceStatus, Unit};

    fn source(file: &str, visible: bool, unit: Option<&str>) -> Source {
        Source { id: file.into(), file: file.into(), version: "1".into(), status: SourceStatus::Current, student_visible: visible, unit: unit.map(String::from) }
    }

    fn course(sources: Vec<Source>) -> Course {
        let unit = Unit { id: "1.1".into(), title: "U".into(), outcomes: vec![], evidence_for: vec![] };
        let module = Module { id: "m1".into(), name: "M1".into(), hours: 1, points: 100.0, exercise_points: 0.0, quiz_points: 0.0, quiz_minutes: 0, hide_ai_prompt: false, quiz_draw: 0, quiz_attempts: 0, quiz_open: None, quiz_close: None, units: vec![unit] };
        Course { name: "C".into(), total_points: 100.0, outcomes: vec![], sources, modules: vec![module], rubrics: vec![], questions: vec![], extra_materials: vec![], links: vec![] }
    }

    #[test]
    fn should_put_a_visible_source_in_the_section_of_its_unit() {
        let plan = plan_course(&course(vec![source("sources/slides.pdf", true, Some("1.1"))]));
        assert_eq!(plan.sections[0].materials, [MaterialPlan { title: "slides.pdf".into(), file: "sources/slides.pdf".into() }]);
        assert!(plan.general_materials.is_empty());
    }

    #[test]
    fn should_put_a_visible_source_without_unit_in_the_general_materials() {
        let plan = plan_course(&course(vec![source("sources/a.pdf", true, None)]));
        assert_eq!(plan.general_materials.len(), 1);
        assert!(plan.sections[0].materials.is_empty());
    }

    #[test]
    fn should_leave_hidden_sources_out_of_the_plan() {
        let plan = plan_course(&course(vec![source("sources/a.pdf", false, Some("1.1"))]));
        assert!(plan.sections[0].materials.is_empty() && plan.general_materials.is_empty());
    }

    #[test]
    fn should_send_a_visible_source_to_the_general_materials_when_its_unit_is_in_no_module() {
        let plan = plan_course(&course(vec![source("sources/a.pdf", true, Some("9.9"))]));
        assert_eq!(plan.general_materials.len(), 1);
    }

    #[test]
    fn should_warn_when_the_unit_of_a_visible_source_is_in_no_module() {
        let issues = crate::validate_materials(&course(vec![source("sources/a.pdf", true, Some("9.9")), source("sources/b.pdf", true, Some("1.1")), source("sources/c.pdf", false, Some("9.9"))]));
        assert_eq!(issues.len(), 1);
        assert_eq!((issues[0].code, issues[0].reference.as_str()), ("MATERIAL_UNIT_UNKNOWN", "source:sources/a.pdf"));
    }

    #[test]
    fn should_warn_when_a_deprecated_source_is_shown_to_the_students() {
        let mut old = source("sources/old.pdf", true, None);
        old.status = SourceStatus::Deprecated;
        let issues = crate::validate_materials(&course(vec![old, source("sources/ok.pdf", true, None)]));
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].code, "MATERIAL_DEPRECATED");
    }
}
