#[path = "common/office.rs"]
#[allow(dead_code)]
mod office;

use moodle_craft_domain::{Check, Notes, NotesSection};
use moodle_craft_infrastructure::{notes_docx, FileSources};

fn notes() -> Notes {
    Notes {
        id: "apuntes-1".into(),
        model: "m".into(),
        date: "2026-12-23".into(),
        input: "i".into(),
        status: "proposed".into(),
        unit: "1.1".into(),
        title: "Permisos & licencias".into(),
        sections: vec![
            NotesSection { heading: "Matrimonio".into(), body: "Primer párrafo.\n\nSegundo <párrafo>.".into(), bullets: vec![], cites: vec![Check { source: "convention-2026".into(), place: "2".into(), fragment: "quince días naturales".into() }] },
            NotesSection { heading: "Otros".into(), body: "Texto.".into(), bullets: vec![], cites: vec![Check { source: "convention-2026".into(), place: "3".into(), fragment: "x".into() }] },
        ],
    }
}

#[test]
fn should_write_a_docx_our_reader_reads_back_by_heading() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("n.docx"), notes_docx(&notes(), "Lydia", "2026-12-24")).unwrap();
    let places = moodle_craft_application::SourceReader::read(&FileSources { base: dir.path().into() }, "n.docx").unwrap();
    let ids: Vec<&str> = places.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(ids, ["h1", "h2", "h3"], "{places:?}");
    assert!(places[0].1.contains("Permisos & licencias"));
    assert!(places[1].1.contains("Segundo <párrafo>.") && places[1].1.contains("Fuentes: convention-2026"), "{places:?}");
    assert!(places[2].1.contains("Revisado por Lydia, 2026-12-24."));
}
