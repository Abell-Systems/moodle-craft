use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_desktop::model::{Level, Session};

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn mini_in(folder: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    copy_dir(&mini, &dir.path().join(folder));
    let course = dir.path().join(folder).join("course.toml");
    (dir, course)
}

#[test]
fn should_open_the_mini_course_and_summarise_its_modules() {
    let (_dir, course) = mini_in("course");
    let session = Session::open(&course, true).unwrap();
    let summary = session.summary();
    assert_eq!(summary.name, "Mini course");
    assert_eq!(summary.total_points, "100");
    assert_eq!(summary.modules.len(), 2);
    assert_eq!(summary.modules[0].name, "Module 1");
    assert_eq!(summary.modules[0].points, "60");
    assert_eq!(summary.modules[0].hours, "20");
    assert_eq!(summary.modules[0].units, 2);
    assert_eq!((summary.errors, summary.warnings), (0, 0));
}

#[test]
fn should_list_errors_first_in_the_issue_rows() {
    let (_dir, course) = mini_in("course");
    let text = fs::read_to_string(&course).unwrap().replace("total_points = 100", "total_points = 90");
    fs::write(&course, text).unwrap();
    let session = Session::open(&course, false).unwrap();
    let rows = session.issues();
    assert!(!rows.is_empty());
    assert_eq!(rows[0].level, Level::Error);
    let first_warning = rows.iter().position(|r| r.level == Level::Warning).unwrap_or(rows.len());
    assert!(rows[first_warning..].iter().all(|r| r.level == Level::Warning));
    assert_eq!(session.summary().errors, rows.iter().filter(|r| r.level == Level::Error).count());
}

#[test]
fn should_say_in_spanish_why_a_missing_course_cannot_be_opened() {
    let dir = tempfile::tempdir().unwrap();
    let error = Session::open(&dir.path().join("course.toml"), true).err().unwrap();
    assert!(error.starts_with("No se puede abrir el curso: "), "{error}");
}

#[test]
fn should_open_a_course_in_a_folder_with_spaces_and_accents() {
    let (_dir, course) = mini_in("curso ñandú");
    let session = Session::open(&course, true).unwrap();
    assert_eq!(session.summary().errors, 0);
}
