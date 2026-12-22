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

const W: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;

/// A paragraph with a style id (empty for none) and one run.
pub fn para(style_id: &str, text: &str) -> String {
    let style = if style_id.is_empty() { String::new() } else { format!(r#"<w:pPr><w:pStyle w:val="{style_id}"/></w:pPr>"#) };
    format!("<w:p>{style}<w:r><w:t>{text}</w:t></w:r></w:p>")
}

/// A Word file from a body and a list of `(style id, style name)`.
pub fn docx_zip(styles: &[(&str, &str)], body: &str) -> Vec<u8> {
    let styles: String =
        styles.iter().map(|(id, name)| format!(r#"<w:style w:type="paragraph" w:styleId="{id}"><w:name w:val="{name}"/></w:style>"#)).collect();
    zip_of(&[
        ("word/styles.xml", &format!("<w:styles {W}>{styles}</w:styles>")),
        ("word/document.xml", &format!("<w:document {W}><w:body>{body}</w:body></w:document>")),
    ])
}

/// `parts` are `(style name or "", text)`; the style ids are made up (`Estilo1`…), never the names.
pub fn make_docx(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut names: Vec<&str> = Vec::new();
    for (name, _) in parts.iter().filter(|(n, _)| !n.is_empty()) {
        if !names.contains(name) {
            names.push(name);
        }
    }
    let id_of = |name: &str| names.iter().position(|n| *n == name).map_or(String::new(), |i| format!("Estilo{}", i + 1));
    let styles: Vec<(String, &str)> = names.iter().map(|n| (id_of(n), *n)).collect();
    let styles: Vec<(&str, &str)> = styles.iter().map(|(i, n)| (i.as_str(), *n)).collect();
    let body: String = parts.iter().map(|(name, text)| para(&id_of(name), text)).collect();
    docx_zip(&styles, &body)
}

/// The `mini` course with its `convention-2026` source replaced by `file` (a built Office file or PDF);
/// returns the path of its `course.toml`. Question 1 cites place `{place}` of it.
pub fn course_with_source(dir: &std::path::Path, file: &str, bytes: &[u8], place: &str) -> String {
    let mini = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    let text = std::fs::read_to_string(mini.join("course.toml"))
        .unwrap()
        .replace("sources/convention-2026.md", file)
        .replace("convention-2026#2#", &format!("convention-2026#{place}#"));
    std::fs::write(dir.join("course.toml"), text).unwrap();
    std::fs::create_dir_all(dir.join("sources")).unwrap();
    std::fs::copy(mini.join("sources/convention-2024.md"), dir.join("sources/convention-2024.md")).unwrap();
    std::fs::write(dir.join(file), bytes).unwrap();
    dir.join("course.toml").to_str().unwrap().to_string()
}

/// `validate` output and the written audit report of a course.
pub fn validate_and_report(dir: &std::path::Path, course: &str) -> (String, String) {
    let run = |args: Vec<String>| moodle_craft_infrastructure::run(&args, "2026-12-22");
    let validate = run(vec!["validate".into(), course.into()]).stdout;
    let out = dir.join("report.md");
    let outcome = run(vec!["report".into(), course.into(), "--out".into(), out.to_str().unwrap().into()]);
    assert_eq!(outcome.code, 0, "{}", outcome.stderr);
    (validate, std::fs::read_to_string(out).unwrap())
}

fn pdf_string(text: &str) -> String {
    let mut out = String::from("(");
    for c in text.chars() {
        match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            ' '..='~' => out.push(c),
            // Latin-1 and WinAnsi agree on these letters; written as octal escapes
            _ if (c as u32) < 256 => out.push_str(&format!("\\{:03o}", c as u32)),
            _ => out.push('?'),
        }
    }
    out.push(')');
    out
}

/// A minimal valid PDF, one Helvetica page per text (lines split on `\n`); `trailer` is added to the trailer dictionary.
pub fn make_pdf_with(pages: &[&str], trailer: &str, extra_objects: &[String]) -> Vec<u8> {
    let n = pages.len();
    let mut objects: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        format!("<< /Type /Pages /Kids [{}] /Count {n} >>", (0..n).map(|i| format!("{} 0 R", 4 + 2 * i)).collect::<Vec<_>>().join(" ")),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    ];
    for (i, text) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            5 + 2 * i
        ));
        let lines: Vec<String> = text.split('\n').filter(|l| !l.is_empty()).map(|l| format!("{} Tj", pdf_string(l))).collect();
        let stream = if lines.is_empty() { String::new() } else { format!("BT /F1 12 Tf 14 TL 72 720 Td {} ET", lines.join(" T* ")) };
        objects.push(format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len() + 1));
    }
    objects.extend(extra_objects.iter().cloned());
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (i, body) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.push_str(&format!("{} 0 obj\n{body}\nendobj\n", i + 1));
    }
    let xref = pdf.len();
    pdf.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
    for offset in offsets {
        pdf.push_str(&format!("{offset:010} 00000 n \n"));
    }
    pdf.push_str(&format!("trailer\n<< /Size {} /Root 1 0 R {trailer} >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1));
    pdf.into_bytes()
}

pub fn make_pdf(pages: &[&str]) -> Vec<u8> {
    make_pdf_with(pages, "", &[])
}
