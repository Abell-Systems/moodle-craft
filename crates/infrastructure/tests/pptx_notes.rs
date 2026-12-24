use std::io::Read;

use moodle_craft_domain::{Check, Notes, NotesSection};
use moodle_craft_infrastructure::{notes_pptx, FileSources};

fn section(heading: &str, bullets: &[&str]) -> NotesSection {
    NotesSection {
        heading: heading.into(),
        body: "Primer párrafo.\n\nSegundo <párrafo>.".into(),
        bullets: bullets.iter().map(|b| b.to_string()).collect(),
        cites: vec![Check { source: "convention-2026".into(), place: "2".into(), fragment: "quince días".into() }],
    }
}

fn notes(sections: Vec<NotesSection>) -> Notes {
    Notes { id: "n".into(), model: "m".into(), date: "2026-12-23".into(), input: "i".into(), status: "proposed".into(), unit: "1.1".into(), title: "Permisos & licencias".into(), sections }
}

#[test]
fn should_write_a_title_slide_and_one_slide_per_section_with_bullets() {
    let n = notes(vec![section("Matrimonio", &["Quince días <naturales>", "Se pide con antelación"]), section("Sin viñetas", &[]), section("Otros", &["Un punto"])]);
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("n.pptx"), notes_pptx(&n, "Lydia", "2026-12-24").unwrap()).unwrap();
    let slides = moodle_craft_application::SourceReader::read(&FileSources { base: dir.path().into() }, "n.pptx").unwrap();
    let ids: Vec<&str> = slides.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(ids, ["s1", "s2", "s3"], "{slides:?}");
    assert!(slides[0].1.contains("Permisos & licencias"));
    assert!(slides[1].1.contains("Matrimonio") && slides[1].1.contains("Quince días <naturales>") && slides[1].1.contains("Se pide con antelación"), "{slides:?}");
    assert!(slides[2].1.contains("Otros"));
}

#[test]
fn should_put_the_text_and_sources_of_the_section_in_the_speaker_notes() {
    let n = notes(vec![section("Matrimonio", &["Quince días"])]);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(notes_pptx(&n, "Lydia", "2026-12-24").unwrap())).unwrap();
    let mut text = String::new();
    zip.by_name("ppt/notesSlides/notesSlide2.xml").unwrap().read_to_string(&mut text).unwrap();
    assert!(text.contains("Segundo &lt;párrafo&gt;.") && text.contains("Fuentes: convention-2026, apartado 2"), "{text}");
}

#[test]
fn should_write_no_slides_when_no_section_has_bullets() {
    assert!(notes_pptx(&notes(vec![section("Matrimonio", &[])]), "Lydia", "2026-12-24").is_none());
}
