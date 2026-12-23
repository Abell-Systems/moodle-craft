//! Video links (and other web pages) the teacher adds to a course: `links.txt` in the course folder,
//! one `title<TAB>address` per line. They go into the course as Moodle URL activities.

use std::path::Path;

use moodle_craft_domain::Link;

const FILE: &str = "links.txt";

pub fn read_links(course_folder: &Path) -> Vec<Link> {
    let text = std::fs::read_to_string(course_folder.join(FILE)).unwrap_or_default();
    text.lines()
        .filter_map(|line| {
            let (title, url) = line.split_once('\t')?;
            valid(url).then(|| Link { title: title.trim().to_string(), url: url.trim().to_string() })
        })
        .collect()
}

fn valid(url: &str) -> bool {
    let url = url.trim();
    (url.starts_with("https://") || url.starts_with("http://")) && url.len() < 2000 && !url.contains(char::is_whitespace) && url.split_once("://").is_some_and(|(_, rest)| !rest.is_empty())
}

fn write(course_folder: &Path, links: &[Link]) {
    if std::fs::create_dir_all(course_folder).is_ok() {
        let _ = std::fs::write(course_folder.join(FILE), links.iter().map(|l| format!("{}\t{}\n", l.title, l.url)).collect::<String>());
    }
}

/// Adds a link; the error is the Spanish sentence to show the teacher.
pub fn add_link(course_folder: &Path, title: &str, url: &str) -> Result<(), String> {
    let url = url.trim();
    if !valid(url) {
        return Err("La dirección tiene que empezar por https:// (por ejemplo, la de YouTube o la de Teams) y no llevar espacios.".into());
    }
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut links = read_links(course_folder);
    links.push(Link { title: if title.is_empty() { url.to_string() } else { title }, url: url.to_string() });
    write(course_folder, &links);
    Ok(())
}

pub fn remove_link(course_folder: &Path, url: &str) {
    let mut links = read_links(course_folder);
    links.retain(|l| l.url != url);
    write(course_folder, &links);
}
