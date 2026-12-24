//! The `.docx` of approved notes: a title, one heading and paragraphs per section, the cited sources under each section.

use std::io::Write;

use moodle_craft_domain::Notes;

use crate::mbz::xml::escape;

const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn paragraph(style: Option<&str>, text: &str, small: bool) -> String {
    let ppr = style.map_or_else(String::new, |s| format!("<w:pPr><w:pStyle w:val=\"{s}\"/></w:pPr>"));
    let rpr = if small { "<w:rPr><w:i/><w:sz w:val=\"18\"/></w:rPr>" } else { "" };
    format!("<w:p>{ppr}<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", escape(text))
}

fn style(id: &str, name: &str, size: u32) -> String {
    format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"240\" w:after=\"120\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"{size}\"/></w:rPr></w:style>")
}

/// `place` as a reader would say it: `p3` page 3, `s5` slide 5…
pub(crate) fn cite_line(notes: &Notes, i: usize) -> String {
    let cites: Vec<String> = notes.sections[i].cites.iter().map(|c| format!("{}, apartado {}", c.source, c.place)).collect();
    format!("Fuentes: {}", cites.join("; "))
}

pub fn notes_docx(notes: &Notes, approver: &str, date: &str) -> Vec<u8> {
    let mut body = paragraph(Some("Heading1"), &notes.title, false);
    for (i, s) in notes.sections.iter().enumerate() {
        body += &paragraph(Some("Heading2"), &s.heading, false);
        for line in s.body.split("\n\n").map(str::trim).filter(|l| !l.is_empty()) {
            body += &paragraph(None, line, false);
        }
        body += &paragraph(None, &cite_line(notes, i), true);
    }
    body += &paragraph(None, &format!("Revisado por {approver}, {date}."), true);
    let files = [
        ("[Content_Types].xml", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>".to_string()),
        ("_rels/.rels", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>".to_string()),
        ("word/_rels/document.xml.rels", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>".to_string()),
        ("word/styles.xml", format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:styles xmlns:w=\"{WORD}\"><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:pPr><w:spacing w:after=\"120\"/></w:pPr></w:style>{}{}</w:styles>", style("Heading1", "heading 1", 36), style("Heading2", "heading 2", 28))),
        ("word/document.xml", format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:document xmlns:w=\"{WORD}\"><w:body>{body}</w:body></w:document>")),
    ];
    zip_bytes(files)
}

/// A zip with these files in this order.
pub(crate) fn zip_bytes<'a>(files: impl IntoIterator<Item = (&'a str, String)>) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for (name, content) in files {
        zip.start_file(name, options).expect("an in-memory zip accepts a new file");
        zip.write_all(content.as_bytes()).expect("an in-memory zip accepts bytes");
    }
    zip.finish().expect("an in-memory zip finishes").into_inner()
}
