mod common;

use common::office::{course_with_source, docx_zip, make_docx, para, validate_and_report};
use moodle_craft_application::SourceReader;
use moodle_craft_infrastructure::FileSources;

fn read(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("d.docx"), bytes).unwrap();
    FileSources { base: dir.path().into() }.read("d.docx").map_err(|e| e.0)
}

fn pairs(places: &[(String, String)]) -> Vec<(&str, &str)> {
    places.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

#[test]
fn should_group_paragraphs_under_their_heading() {
    let docx = make_docx(&[("heading 1", "Oferta"), ("", "La oferta crece."), ("", "Otra línea."), ("heading 1", "Demanda"), ("", "La demanda cae.")]);
    let places = read(&docx).unwrap();
    assert_eq!(pairs(&places), [("h1", "Oferta\nLa oferta crece.\nOtra línea."), ("h2", "Demanda\nLa demanda cae.")]);
}

#[test]
fn should_find_headings_when_style_ids_differ_from_names() {
    let docx = make_docx(&[("heading 1", "Uno"), ("", "a"), ("Título 2", "Dos"), ("", "b"), ("Title", "Tres"), ("", "c")]);
    let places = read(&docx).unwrap();
    assert_eq!(pairs(&places), [("h1", "Uno\na"), ("h2", "Dos\nb"), ("h3", "Tres\nc")]);
}

#[test]
fn should_not_take_other_styles_for_headings() {
    let docx = make_docx(&[("heading 1", "Uno"), ("Normal", "a"), ("heading 10", "no es título"), ("Subtitle", "tampoco")]);
    let places = read(&docx).unwrap();
    assert_eq!(pairs(&places), [("h1", "Uno\na\nno es título\ntampoco")]);
}

#[test]
fn should_keep_numbering_when_a_heading_is_empty() {
    let docx = make_docx(&[("heading 1", "Uno"), ("", "a"), ("heading 1", ""), ("heading 1", "Tres"), ("", "c")]);
    let places = read(&docx).unwrap();
    assert_eq!(pairs(&places), [("h1", "Uno\na"), ("h2", ""), ("h3", "Tres\nc")]);
}

#[test]
fn should_put_text_before_the_first_heading_in_h0() {
    let docx = make_docx(&[("", "Portada"), ("", "  "), ("heading 1", "Uno"), ("", "a")]);
    let places = read(&docx).unwrap();
    assert_eq!(pairs(&places), [("h0", "Portada"), ("h1", "Uno\na")]);
}

#[test]
fn should_not_create_h0_when_the_text_before_the_first_heading_is_blank() {
    let docx = make_docx(&[("", ""), ("heading 1", "Uno")]);
    assert_eq!(pairs(&read(&docx).unwrap()), [("h1", "Uno")]);
}

#[test]
fn should_read_paragraphs_inside_tables() {
    let body = format!(
        "{}<w:tbl><w:tr><w:tc>{}</w:tc></w:tr></w:tbl>",
        para("H", "Uno"),
        para("", "en una celda")
    );
    let places = read(&docx_zip(&[("H", "heading 1")], &body)).unwrap();
    assert_eq!(pairs(&places), [("h1", "Uno\nen una celda")]);
}

#[test]
fn should_read_tabs_and_line_breaks() {
    let body = r#"<w:p><w:r><w:t>a</w:t><w:tab/><w:t>b</w:t><w:br/><w:t>c</w:t></w:r></w:p>"#;
    let places = read(&docx_zip(&[], body)).unwrap();
    assert_eq!(pairs(&places), [("h0", "a b\nc")]);
}

#[test]
fn should_read_a_text_box_once_when_word_writes_a_fallback_copy() {
    let body = r#"<w:p><w:r><mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice><w:txbxContent><w:p><w:r><w:t>caja</w:t></w:r></w:p></w:txbxContent></mc:Choice><mc:Fallback><w:txbxContent><w:p><w:r><w:t>caja</w:t></w:r></w:p></w:txbxContent></mc:Fallback></mc:AlternateContent></w:r></w:p>"#;
    let places = read(&docx_zip(&[], body)).unwrap();
    assert_eq!(pairs(&places), [("h0", "caja")]);
}

#[test]
fn should_treat_every_paragraph_as_body_when_the_file_has_no_styles_part() {
    let zip = common::office::zip_of(&[(
        "word/document.xml",
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>solo texto</w:t></w:r></w:p></w:body></w:document>"#,
    )]);
    assert_eq!(pairs(&read(&zip).unwrap()), [("h0", "solo texto")]);
}

#[test]
fn should_fail_in_spanish_when_the_file_is_not_a_docx() {
    let err = read(b"no soy un zip").unwrap_err();
    assert!(err.starts_with("No se puede leer el documento ") && err.contains("d.docx"), "{err}");
}

#[test]
fn should_cite_h3_and_label_it_apartado_3() {
    let dir = tempfile::tempdir().unwrap();
    let docx = make_docx(&[
        ("heading 1", "Ámbito"),
        ("", "Este convenio se aplica a todos."),
        ("heading 1", "Permisos"),
        ("", "Hay derecho a quince días naturales por matrimonio."),
        ("heading 1", "Vacaciones"),
        ("", "Treinta días."),
    ]);
    let course = course_with_source(dir.path(), "doc.docx", &docx, "h2");
    let (validate, report) = validate_and_report(dir.path(), &course);
    assert!(!validate.contains("V001"), "{validate}");
    assert!(report.contains("Apartado 2 de convention-2026"), "{report}");
}

#[test]
fn should_read_the_text_of_word_equations() {
    let body = r#"<w:p><w:r><w:t>Demanda: </w:t></w:r><m:oMath xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:r><m:t>Q=a-bP</m:t></m:r></m:oMath></w:p>"#;
    let places = read(&docx_zip(&[], body)).unwrap();
    assert_eq!(pairs(&places), [("h0", "Demanda: Q=a-bP")]);
}

#[test]
fn should_take_a_custom_style_based_on_a_heading_for_a_heading() {
    let styles = r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:styleId="H1"><w:name w:val="heading 1"/></w:style><w:style w:styleId="Mio"><w:name w:val="Mi apartado"/><w:basedOn w:val="H1"/></w:style><w:style w:styleId="Cycle"><w:name w:val="Ciclo"/><w:basedOn w:val="Cycle"/></w:style></w:styles>"#;
    let doc = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:pPr><w:pStyle w:val="Mio"/></w:pPr><w:r><w:t>Uno</w:t></w:r></w:p><w:p><w:r><w:t>a</w:t></w:r></w:p><w:p><w:pPr><w:pStyle w:val="Cycle"/></w:pPr><w:r><w:t>b</w:t></w:r></w:p></w:body></w:document>"#;
    let zip = common::office::zip_of(&[("word/styles.xml", styles), ("word/document.xml", doc)]);
    assert_eq!(pairs(&read(&zip).unwrap()), [("h1", "Uno\na\nb")]);
}

#[test]
fn should_not_hang_or_crash_on_deeply_nested_xml() {
    let depth = 5000;
    let body = format!("{}x{}", "<w:p>".repeat(depth), "</w:p>".repeat(depth));
    let started = std::time::Instant::now();
    let _ = read(&docx_zip(&[], &body)); // an error is fine; a stack overflow or a hang is not
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}
