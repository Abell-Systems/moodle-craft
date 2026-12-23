//! Which document is the official syllabus (guía docente): `syllabus.txt` in the course folder holds
//! its name (as in `course.toml`, `sources/guide.pdf`). A course has at most one.

use std::path::Path;

const FILE: &str = "syllabus.txt";

pub fn syllabus_file(course_folder: &Path) -> Option<String> {
    let text = std::fs::read_to_string(course_folder.join(FILE)).ok()?;
    text.lines().map(str::trim).find(|l| !l.is_empty()).map(String::from)
}

/// Best effort, like the other small files the window keeps. `None` forgets the mark.
pub fn set_syllabus(course_folder: &Path, file: Option<&str>) {
    match file {
        Some(f) if std::fs::create_dir_all(course_folder).is_ok() => {
            let _ = std::fs::write(course_folder.join(FILE), format!("{f}\n"));
        }
        Some(_) => {}
        None => {
            let _ = std::fs::remove_file(course_folder.join(FILE));
        }
    }
}
