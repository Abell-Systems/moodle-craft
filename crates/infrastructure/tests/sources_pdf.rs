mod common;

use common::office::{course_with_source, make_pdf, make_pdf_with, validate_and_report};
use moodle_craft_application::SourceReader;
use moodle_craft_infrastructure::FileSources;

fn reader(bytes: &[u8]) -> (tempfile::TempDir, FileSources) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("d.pdf"), bytes).unwrap();
    let base = dir.path().into();
    (dir, FileSources { base })
}

fn read(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let (_dir, sources) = reader(bytes);
    sources.read("d.pdf").map_err(|e| e.0)
}

fn pairs(places: &[(String, String)]) -> Vec<(&str, &str)> {
    places.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

#[test]
fn should_read_one_place_per_page() {
    let places = read(&make_pdf(&["La oferta", "La demanda"])).unwrap();
    assert_eq!(pairs(&places), [("p1", "La oferta"), ("p2", "La demanda")]);
}

#[test]
fn should_read_accents_and_enye() {
    let places = read(&make_pdf(&["Indemnización por año"])).unwrap();
    assert_eq!(pairs(&places), [("p1", "Indemnización por año")]);
}

#[test]
fn should_count_blank_pages_when_numbering() {
    let places = read(&make_pdf(&["uno", "", "tres"])).unwrap();
    assert_eq!(pairs(&places), [("p1", "uno"), ("p3", "tres")]);
}

#[test]
fn should_keep_lines_of_a_page() {
    let places = read(&make_pdf(&["primera línea\nsegunda línea"])).unwrap();
    assert_eq!(pairs(&places), [("p1", "primera línea\nsegunda línea")]);
}

#[test]
fn should_join_a_word_hyphenated_at_a_line_end() {
    let places = read(&make_pdf(&["La pro-\nvisión del contrato"])).unwrap();
    assert_eq!(pairs(&places), [("p1", "La provisión del contrato")]);
}

#[test]
fn should_find_a_typed_fragment_in_a_hyphenated_pdf_when_validating() {
    let dir = tempfile::tempdir().unwrap();
    let pdf = make_pdf(&["La persona trabajadora tiene derecho a quin-\nce días naturales por matrimonio."]);
    let course = course_with_source(dir.path(), "doc.pdf", &pdf, "p1");
    let (validate, report) = validate_and_report(dir.path(), &course);
    assert!(!validate.contains("V001") && !validate.contains("V003"), "{validate}");
    assert!(report.contains("Pág. 1 de convention-2026"), "{report}");
}

#[test]
fn should_print_the_extraction_note_under_a_quoted_pdf_page() {
    let dir = tempfile::tempdir().unwrap();
    let pdf = make_pdf(&["La persona trabajadora tiene derecho a quince días naturales."]);
    let course = course_with_source(dir.path(), "doc.pdf", &pdf, "p1");
    let (_validate, report) = validate_and_report(dir.path(), &course);
    let note = "  > Nota: texto extraído de un PDF: puede tener errores de extracción; comprueba la cita en el original";
    assert!(report.contains(note), "{report}");
    assert_eq!(report.matches("Nota: texto extraído").count(), 1, "only the PDF source has a note: {report}");
}

#[test]
fn should_not_print_a_note_for_text_sources() {
    let dir = tempfile::tempdir().unwrap();
    let mini = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    let course = mini.join("course.toml");
    let out = dir.path().join("r.md");
    let outcome = moodle_craft_infrastructure::run(
        &["report".into(), course.to_str().unwrap().into(), "--out".into(), out.to_str().unwrap().into()],
        "2026-12-22",
    );
    assert_eq!(outcome.code, 0);
    assert!(!std::fs::read_to_string(out).unwrap().contains("Nota:"));
}

#[test]
fn should_fail_with_a_reason_when_the_pdf_has_no_text() {
    let err = read(&make_pdf(&["", ""])).unwrap_err();
    assert!(err.contains("no tiene texto seleccionable") && err.contains("escaneo"), "{err}");
}

#[test]
fn should_fail_with_a_reason_when_the_file_is_not_a_pdf() {
    let err = read(b"esto no es un pdf").unwrap_err();
    assert!(err.contains("no se puede leer el PDF"), "{err}");
}

#[test]
fn should_not_panic_when_the_pdf_is_truncated() {
    let bytes = make_pdf(&["La oferta", "La demanda"]);
    assert!(read(&bytes[..bytes.len() / 2]).is_err());
}

#[test]
fn should_say_the_pdf_is_password_protected_when_it_is_encrypted() {
    let o = "(".to_string() + &"a".repeat(32) + ")";
    let encrypt = format!("<< /Filter /Standard /V 1 /R 2 /O {o} /U {o} /P -4 >>");
    let pdf = make_pdf_with(&["La oferta"], "/Encrypt 6 0 R /ID [(aaaaaaaaaaaaaaaa) (aaaaaaaaaaaaaaaa)]", &[encrypt]);
    let err = read(&pdf).unwrap_err();
    assert!(err.contains("protegido con contraseña"), "{err}");
}
