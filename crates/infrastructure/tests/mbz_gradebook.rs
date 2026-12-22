mod common;

use std::path::Path;

use common::{files, plan};
use moodle_craft_application::{plan_course, CriterionPlan, Exercises, GradedItem};
use moodle_craft_infrastructure::{load_course, mbz_bytes};

fn rubric_item(name: &str, criteria: &[(&str, f64)]) -> GradedItem {
    let criteria: Vec<CriterionPlan> = criteria.iter().map(|(n, p)| CriterionPlan { name: (*n).into(), points: *p }).collect();
    GradedItem { name: name.into(), max: criteria.iter().map(|c| c.points).sum(), criteria }
}

fn grademax_of(xml: &str) -> Vec<f64> {
    xml.split("<grademax>").skip(1).map(|s| s.split('<').next().unwrap().parse().unwrap()).collect()
}

#[test]
fn should_write_one_rubric_criterion_per_plan_criterion_with_three_levels() {
    let mut plan = plan(&["Module 1"]);
    plan.sections[0].graded_items = vec![rubric_item("Rúbrica R1", &[("Colección", 12.0), ("Citas <y> fuentes", 12.0)])];
    let files = files(&mbz_bytes(&plan).unwrap());
    let grading = files.iter().find(|(p, _)| p.starts_with("activities/assign_") && p.ends_with("/grading.xml")).unwrap().1;
    assert_eq!(grading.matches("<criterion id=").count(), 2);
    assert_eq!(grading.matches("<level id=").count(), 6);
    assert!(grading.contains("<description>Citas &lt;y&gt; fuentes</description>"));
    for (level, score) in [("No cumple", "0.00000"), ("Parcial", "6.00000"), ("Cumple", "12.00000")] {
        assert!(grading.contains(&format!("<score>{score}</score>\n                  <definition>{level}</definition>")), "{level}");
    }
    assert!(grading.contains("<activemethod>rubric</activemethod>"));
    let assign = files.iter().find(|(p, _)| p.starts_with("activities/assign_") && p.ends_with("/assign.xml")).unwrap().1;
    assert!(assign.contains("<grade>24</grade>") && assign.contains("<name>Rúbrica R1</name>"));
}

#[test]
fn should_write_exercises_as_manual_grade_item() {
    let mut plan = plan(&["Module 1"]);
    plan.sections[0].exercises = Some(Exercises { name: "Ejercicios Module 1".into(), max: 6.0 });
    let gradebook = &files(&mbz_bytes(&plan).unwrap())["gradebook.xml"];
    assert!(gradebook.contains("<itemname>Ejercicios Module 1</itemname>"));
    assert!(gradebook.contains("<itemtype>manual</itemtype>"));
    assert!(gradebook.contains("<fullname>Module 1</fullname>"), "one grade category per module");
    assert!(gradebook.contains("<aggregation>13</aggregation>"), "natural aggregation");
    assert!(grademax_of(gradebook).contains(&6.0));
}

#[test]
fn should_make_course_total_equal_total_points() {
    let course = load_course(Path::new("tests/fixtures/mini/course.toml")).unwrap();
    let files = files(&mbz_bytes(&plan_course(&course)).unwrap());
    // gradebook.xml holds the course item first, then category and manual items; each assignment holds its own item
    let course_item = grademax_of(&files["gradebook.xml"])[0];
    let assigned: f64 = files
        .iter()
        .filter(|(p, _)| p.starts_with("activities/assign_") && p.ends_with("/grades.xml"))
        .flat_map(|(_, xml)| grademax_of(xml))
        .sum();
    assert_eq!(course_item, 100.0, "course item");
    assert_eq!(assigned, 100.0, "graded items add up to the course total");
}

#[test]
fn should_write_no_gradebook_items_when_course_has_no_modules() {
    let files = files(&mbz_bytes(&plan(&[])).unwrap());
    assert!(!files["gradebook.xml"].contains("<grade_item "));
    assert!(!files.keys().any(|p| p.starts_with("activities/assign_")));
}
