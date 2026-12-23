//! Which documents of a course the students see: `student-visible.txt` in the course folder, one
//! file name per line (as in `course.toml`, `sources/policy.md`). A document not listed stays hidden.

use std::path::Path;

const FILE: &str = "student-visible.txt";

pub fn visible_files(course_folder: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(course_folder.join(FILE)).unwrap_or_default();
    text.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

/// Best effort, like the other small files the window keeps: failing to remember is not worth an error.
pub fn set_visible(course_folder: &Path, file: &str, visible: bool) {
    let mut files = visible_files(course_folder);
    files.retain(|f| f != file);
    if visible {
        files.push(file.to_string());
    }
    files.sort();
    if std::fs::create_dir_all(course_folder).is_ok() {
        let _ = std::fs::write(course_folder.join(FILE), files.iter().map(|f| format!("{f}\n")).collect::<String>());
    }
}
