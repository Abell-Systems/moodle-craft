use std::path::{Path, PathBuf};

use moodle_craft_application::SourceReader;
use moodle_craft_infrastructure::FileSources;

fn mini_sources() -> FileSources {
    FileSources { base: Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini") }
}

fn temp_source(name: &str, bytes: &[u8]) -> (tempfile::TempDir, FileSources) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(name), bytes).unwrap();
    let base: PathBuf = dir.path().into();
    (dir, FileSources { base })
}

fn keys(places: &[(String, String)]) -> Vec<&str> {
    places.iter().map(|(k, _)| k.as_str()).collect()
}

#[test]
fn should_key_articles_by_number_when_loading_source() {
    let places = mini_sources().read("sources/convention-2026.md").unwrap();
    assert_eq!(keys(&places), ["1", "2", "3"]);
    assert!(places[1].1.contains("quince días naturales"));
}

#[test]
fn should_support_lettered_articles() {
    let (_d, s) = temp_source("a.md", "**Art. 12. Uno.** texto uno\n\n**Art. 12a. Dos.** texto dos\n".as_bytes());
    assert_eq!(keys(&s.read("a.md").unwrap()), ["12", "12a"]);
}

#[test]
fn should_split_pages_by_form_feed_when_no_articles() {
    let (_d, s) = temp_source("p.txt", "uno\x0cdos\x0c\x0ctres".as_bytes());
    let places = s.read("p.txt").unwrap();
    assert_eq!(keys(&places), ["p1", "p2", "p4"]);
    assert_eq!(places[2].1, "tres");
}

#[test]
fn should_find_articles_when_file_has_crlf_and_bom() {
    let text = "\u{feff}**Art. 1. Uno.** primero\r\n\r\n**Art. 2. Dos.** segundo\r\nlínea\r\n";
    let (_d, s) = temp_source("w.md", text.as_bytes());
    let places = s.read("w.md").unwrap();
    assert_eq!(keys(&places), ["1", "2"]);
    assert_eq!(places[1].1, "segundo\nlínea");
}

#[test]
fn should_fail_with_spanish_message_when_file_is_missing() {
    let err = mini_sources().read("sources/nope.md").unwrap_err();
    assert!(err.0.contains("No se puede leer la fuente"), "{err}");
}

#[test]
fn should_keep_an_article_inside_the_previous_one_when_it_does_not_start_after_a_blank_line() {
    let (_d, s) = temp_source("a.md", "**Art. 1.**a\n**Art. 2.** b\n\n**Art. 3.** c".as_bytes());
    let places = s.read("a.md").unwrap();
    assert_eq!(keys(&places), ["1", "3"]);
    assert!(places[0].1.contains("**Art. 2.** b"));
}

#[test]
fn should_keep_one_place_per_number_with_the_last_text_when_an_article_number_repeats() {
    let (_d, s) = temp_source("a.md", "**Art. 1.** primero\n\n**Art. 2.** x\n\n**Art. 1.** repetido".as_bytes());
    let places = s.read("a.md").unwrap();
    assert_eq!(keys(&places), ["1", "2"]);
    assert_eq!(places[0].1, "repetido");
}

#[test]
fn should_split_markdown_by_headings_when_no_articles_or_pages() {
    let (_d, s) = temp_source("n.md", "# Tema 3\nintro\n\n## 3.1 Ocio\nuno\n\n## 3.2 Efectos\ndos\n".as_bytes());
    let places = s.read("n.md").unwrap();
    assert_eq!(keys(&places), ["h1", "h2", "h3"]);
    assert!(places[1].1.contains("3.1 Ocio") && places[1].1.contains("uno"));
}

#[test]
fn should_keep_the_whole_text_as_one_place_when_it_has_no_structure() {
    let (_d, s) = temp_source("n.txt", "Primer párrafo.\n\nSegundo párrafo.\n".as_bytes());
    let places = s.read("n.txt").unwrap();
    assert_eq!(keys(&places), ["p1"]);
    assert!(places[0].1.contains("Segundo párrafo."));
}
