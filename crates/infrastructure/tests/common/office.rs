//! Builders of Office files for tests: nothing binary is committed.
use std::io::Write;

use zip::write::SimpleFileOptions;

const A: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

pub fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, text) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// A slide with one text box: each paragraph is a list of runs.
pub fn slide(paragraphs: &[&[&str]]) -> String {
    let body: String = paragraphs
        .iter()
        .map(|runs| format!("<a:p>{}</a:p>", runs.iter().map(|r| format!("<a:r><a:t>{r}</a:t></a:r>")).collect::<String>()))
        .collect();
    format!("<p:sld {A}><p:cSld><p:spTree><p:sp><p:txBody>{body}</p:txBody></p:sp></p:spTree></p:cSld></p:sld>")
}

/// A presentation whose file names follow creation order while the show order is the reverse
/// (a deck whose slides were moved), with a notes page that must never be read.
pub fn make_pptx_xml(slides_in_show_order: &[String]) -> Vec<u8> {
    let n = slides_in_show_order.len();
    let rels: String = (1..=n).map(|i| format!(r#"<Relationship Id="rId{i}" Target="slides/slide{i}.xml"/>"#)).collect();
    let ids: String = (1..=n).rev().map(|i| format!(r#"<p:sldId id="{}" r:id="rId{i}"/>"#, 255 + i)).collect();
    let rels = format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#);
    let presentation = format!(r#"<p:presentation {A} xmlns:r="{R}"><p:sldIdLst>{ids}</p:sldIdLst></p:presentation>"#);
    let notes = format!("<p:notes {A}><a:p><a:r><a:t>NOTA SECRETA</a:t></a:r></a:p></p:notes>");
    let names: Vec<String> = (1..=n).map(|i| format!("ppt/slides/slide{i}.xml")).collect();
    let mut files: Vec<(&str, &str)> = vec![
        ("ppt/_rels/presentation.xml.rels", &rels),
        ("ppt/presentation.xml", &presentation),
        ("ppt/notesSlides/notesSlide1.xml", &notes),
    ];
    for (i, name) in names.iter().enumerate() {
        files.push((name.as_str(), slides_in_show_order[n - 1 - i].as_str()));
    }
    zip_of(&files)
}

/// One paragraph of one run per slide.
pub fn make_pptx(slides_in_show_order: &[&str]) -> Vec<u8> {
    make_pptx_xml(&slides_in_show_order.iter().map(|t| slide(&[&[t]])).collect::<Vec<_>>())
}
