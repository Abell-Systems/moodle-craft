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

fn add_source(course: &Path, id: &str, file: &str, bytes: &[u8]) {
    let folder = course.parent().unwrap();
    fs::write(folder.join(file), bytes).unwrap();
    let mut text = fs::read_to_string(course).unwrap();
    text.push_str(&format!("\n[[sources]]\nid = \"{id}\"\nfile = \"{file}\"\nversion = \"1\"\nstatus = \"current\"\n"));
    fs::write(course, text).unwrap();
}

#[test]
fn should_list_the_places_of_each_source_with_their_labels() {
    let (_dir, course) = mini_in("course");
    let session = Session::open(&course, true).unwrap();
    let rows = session.sources();
    let current = rows.iter().find(|r| r.id == "convention-2026").unwrap();
    assert_eq!(current.status, "vigente");
    let places = current.outcome.as_ref().unwrap();
    let labels: Vec<&str> = places.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["Art. 1", "Art. 2", "Art. 3"]);
    assert!(places[1].preview.contains("quince días naturales"));
    assert_eq!(rows.iter().find(|r| r.id == "convention-2024").unwrap().status, "derogada");
}

#[test]
fn should_cut_long_previews_at_120_characters() {
    let (_dir, course) = mini_in("course");
    let long = format!("**Art. 1.** {}", "ñ".repeat(300));
    add_source(&course, "long", "sources/long.md", long.as_bytes());
    let rows = Session::open(&course, false).unwrap().sources();
    let preview = &rows.iter().find(|r| r.id == "long").unwrap().outcome.as_ref().unwrap()[0].preview;
    assert_eq!(preview.chars().count(), 121); // 120 characters and the ellipsis
    assert!(preview.ends_with('…'));
}

#[test]
fn should_carry_the_extraction_note_of_a_pdf_source() {
    let (_dir, course) = mini_in("course");
    add_source(&course, "guide", "sources/guide.pdf", b"%PDF-1.4 not really");
    let rows = Session::open(&course, false).unwrap().sources();
    let guide = rows.iter().find(|r| r.id == "guide").unwrap();
    assert!(guide.note.as_deref().unwrap().contains("texto extraído de un PDF"));
    assert!(rows.iter().find(|r| r.id == "convention-2026").unwrap().note.is_none());
}

#[test]
fn should_report_an_unreadable_source_as_its_reason_not_a_crash() {
    let (_dir, course) = mini_in("course");
    add_source(&course, "broken", "sources/x.pdf", b"this is not a pdf");
    let rows = Session::open(&course, false).unwrap().sources();
    let reason = rows.iter().find(|r| r.id == "broken").unwrap().outcome.as_ref().err().unwrap();
    assert!(reason.contains("PDF"), "{reason}");
}

#[test]
fn should_deliver_sources_through_the_background_channel() {
    let (_dir, course) = mini_in("course");
    let session = Session::open(&course, false).unwrap();
    let receiver = session.sources_in_background();
    let rows = receiver.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
    assert_eq!(rows.len(), 2);
}
