use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use moodle_craft_application::{plan_course, CoursePlan, SectionPlan};
use moodle_craft_infrastructure::{load_course, mbz_bytes};

fn files(bytes: &[u8]) -> BTreeMap<String, String> {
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

fn section(name: &str) -> SectionPlan {
    SectionPlan {
        name: name.into(),
        category: name.into(),
        pages: vec![],
        graded_items: vec![],
        exercises: None,
        quiz: None,
    }
}

fn plan(names: &[&str]) -> CoursePlan {
    CoursePlan {
        name: "Course".into(),
        short_name: "COURSE".into(),
        total_points: 100.0,
        sections: names.iter().map(|n| section(n)).collect(),
    }
}

#[test]
fn should_contain_backup_manifest_and_course_files_when_plan_is_empty() {
    let files = files(&mbz_bytes(&plan(&[])).unwrap());
    for path in ["moodle_backup.xml", "course/course.xml", "sections/section_1/section.xml", "roles.xml", "users.xml", "gradebook.xml"] {
        assert!(files.contains_key(path), "missing {path}");
    }
    assert!(files["moodle_backup.xml"].contains("<backup_version>2025100600</backup_version>"));
    assert!(files["moodle_backup.xml"].contains("<backup_release>5.1</backup_release>"));
    assert!(files["course/course.xml"].contains("<fullname>Course</fullname>"));
}

#[test]
fn should_write_one_section_per_module() {
    let course = load_course(Path::new("tests/fixtures/mini/course.toml")).unwrap();
    let files = files(&mbz_bytes(&plan_course(&course)).unwrap());
    let sections: Vec<&String> = files.keys().filter(|p| p.ends_with("/section.xml")).collect();
    assert_eq!(sections.len(), 3, "general section plus two modules");
    assert!(files["sections/section_2/section.xml"].contains("<name>Module 1</name>"));
    assert!(files["sections/section_3/section.xml"].contains("<number>2</number>"));
}

#[test]
fn should_escape_special_characters_in_names() {
    let files = files(&mbz_bytes(&plan(&["Módulo <1> & \"2\""])).unwrap());
    assert!(files["sections/section_2/section.xml"].contains("<name>Módulo &lt;1&gt; &amp; \"2\"</name>"));
    assert!(files["moodle_backup.xml"].contains("<title>Módulo &lt;1&gt; &amp; \"2\"</title>"));
}

#[test]
fn should_write_two_sections_when_modules_share_a_name() {
    let files = files(&mbz_bytes(&plan(&["Same", "Same"])).unwrap());
    assert!(files.contains_key("sections/section_2/section.xml"));
    assert!(files.contains_key("sections/section_3/section.xml"));
}

#[test]
fn should_give_identical_bytes_when_built_twice() {
    let p = plan(&["A", "B"]);
    assert_eq!(mbz_bytes(&p).unwrap(), mbz_bytes(&p).unwrap());
}
