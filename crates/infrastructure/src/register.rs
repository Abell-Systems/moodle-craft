//! Documents the teacher puts in `sources/` become sources of the course by themselves: registering one changes nothing
//! for the students (showing it is a separate choice), so it needs no approval.

use std::path::Path;

use moodle_craft_application::fold;

use crate::course_toml::{load_course, parse_course};
use crate::proposals::write_atomic;

const EXTENSIONS: [&str; 8] = ["pdf", "docx", "pptx", "xlsx", "srt", "vtt", "md", "txt"];

fn slug(stem: &str) -> String {
    let plain: String = fold(stem).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let id = plain.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let id: String = id.chars().take(60).collect();
    let id = id.trim_end_matches('-');
    if id.is_empty() { "documento".into() } else { id.to_string() }
}

/// Add a `[[sources]]` entry for each readable document of `sources/` the course does not list yet; returns the new ids.
/// Does nothing when there is no readable `course.toml`.
pub fn register_new_sources(course_path: &Path, today: &str) -> Vec<String> {
    let Ok(course) = load_course(course_path) else { return Vec::new() };
    let base = course_path.parent().unwrap_or(Path::new("."));
    let Ok(entries) = std::fs::read_dir(base.join("sources")) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .filter(|e| e.path().extension().is_some_and(|x| EXTENSIONS.iter().any(|d| x.eq_ignore_ascii_case(d))))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| !course.sources.iter().any(|s| s.file == format!("sources/{name}")))
        .collect();
    names.sort();
    let mut ids: Vec<String> = course.sources.iter().map(|s| s.id.clone()).collect();
    let mut added = Vec::new();
    let mut text = std::fs::read_to_string(course_path).unwrap_or_default();
    for name in names {
        let stem = Path::new(&name).file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
        let first = slug(&stem);
        let id = (1..).map(|n| if n == 1 { first.clone() } else { format!("{first}-{n}") }).find(|c| !ids.contains(c)).unwrap_or(first);
        let q = |s: &str| toml::Value::String(s.into()).to_string();
        text += &format!("\n[[sources]]\nid = {}\nfile = {}\nversion = {}\nstatus = \"current\"\n", q(&id), q(&format!("sources/{name}")), q(today));
        ids.push(id.clone());
        added.push(id);
    }
    if added.is_empty() || parse_course(&text, base).is_err() || write_atomic(course_path, text.as_bytes()).is_err() {
        return Vec::new();
    }
    added
}
