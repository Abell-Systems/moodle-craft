mod common;

use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

use common::office::{make_pptx, make_pptx_xml, slide};
use moodle_craft_application::SourceReader;
use moodle_craft_infrastructure::{FileSources, run};

fn read(name: &str, bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(name), bytes).unwrap();
    FileSources { base: dir.path().into() }.read(name).map_err(|e| e.0)
}

fn pairs(places: &[(String, String)]) -> Vec<(&str, &str)> {
    places.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

#[test]
fn should_read_slides_in_presentation_order_when_file_names_are_not_in_order() {
    let places = read("d.pptx", &make_pptx(&["uno", "dos", "tres"])).unwrap();
    assert_eq!(pairs(&places), [("s1", "uno"), ("s2", "dos"), ("s3", "tres")]);
}

#[test]
fn should_join_runs_of_a_paragraph_without_space_and_paragraphs_with_newline() {
    let xml = slide(&[&["Precio ", "y cantidad"], &["segunda línea"]]);
    let places = read("d.pptx", &make_pptx_xml(&[xml])).unwrap();
    assert_eq!(pairs(&places), [("s1", "Precio y cantidad\nsegunda línea")]);
}

#[test]
fn should_keep_an_empty_slide_as_a_place_with_empty_text() {
    let places = read("d.pptx", &make_pptx(&["uno", "", "tres"])).unwrap();
    assert_eq!(pairs(&places), [("s1", "uno"), ("s2", ""), ("s3", "tres")]);
}

#[test]
fn should_read_text_in_tables_and_grouped_shapes() {
    let a = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
    let xml = format!(
        "<p:sld {a}><p:cSld><p:spTree><p:grpSp><p:sp><p:txBody><a:p><a:r><a:t>en grupo</a:t></a:r></a:p></p:txBody></p:sp></p:grpSp>\
         <p:graphicFrame><a:graphic><a:graphicData><a:tbl><a:tr><a:tc><a:txBody><a:p><a:r><a:t>celda</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>\
         </p:spTree></p:cSld></p:sld>"
    );
    let places = read("d.pptx", &make_pptx_xml(&[xml])).unwrap();
    assert_eq!(pairs(&places), [("s1", "en grupo\ncelda")]);
}

#[test]
fn should_not_read_notes() {
    let places = read("d.pptx", &make_pptx(&["uno"])).unwrap();
    assert!(!places[0].1.contains("NOTA"), "{places:?}");
}

#[test]
fn should_fail_with_spanish_message_when_the_file_is_not_a_pptx() {
    let err = read("d.pptx", b"no soy un zip").unwrap_err();
    assert!(err.starts_with("No se puede leer la presentación ") && err.contains("d.pptx"), "{err}");
}

#[test]
fn should_fail_when_the_zip_is_truncated() {
    let bytes = make_pptx(&["uno", "dos"]);
    let err = read("d.pptx", &bytes[..bytes.len() / 2]).unwrap_err();
    assert!(err.starts_with("No se puede leer la presentación "), "{err}");
}

#[test]
fn should_fail_when_a_slide_listed_in_the_presentation_is_missing() {
    let zip = common::office::zip_of(&[
        ("ppt/_rels/presentation.xml.rels", r#"<Relationships><Relationship Id="rId1" Target="slides/slide1.xml"/></Relationships>"#),
        ("ppt/presentation.xml", r#"<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><p:sldIdLst><p:sldId id="256" r:id="rId1"/></p:sldIdLst></p:presentation>"#),
    ]);
    let err = read("d.pptx", &zip).unwrap_err();
    assert!(err.starts_with("No se puede leer la presentación "), "{err}");
}

#[test]
fn should_refuse_an_entry_that_inflates_beyond_the_limit() {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("ppt/_rels/presentation.xml.rels", zip::write::SimpleFileOptions::default()).unwrap();
    let chunk = vec![b' '; 1 << 20];
    for _ in 0..70 {
        zip.write_all(&chunk).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    assert!(bytes.len() < 1 << 20, "the bomb must be small on disk");
    let started = Instant::now();
    let err = read("d.pptx", &bytes).unwrap_err();
    assert!(started.elapsed() < Duration::from_secs(5), "took {:?}", started.elapsed());
    assert!(err.contains("demasiado grande"), "{err}");
}

#[test]
fn should_refuse_a_zip_with_too_many_entries() {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..10_001 {
        zip.start_file(format!("f{i}"), zip::write::SimpleFileOptions::default()).unwrap();
    }
    let err = read("d.pptx", &zip.finish().unwrap().into_inner()).unwrap_err();
    assert!(err.contains("demasiados archivos"), "{err}");
}

fn course_citing(dir: &Path, pptx: &[u8]) -> String {
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini/course.toml");
    let text = std::fs::read_to_string(mini).unwrap().replace("sources/convention-2026.md", "deck.pptx");
    std::fs::write(dir.join("course.toml"), text).unwrap();
    std::fs::create_dir_all(dir.join("sources")).unwrap();
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini/sources/convention-2024.md"),
        dir.join("sources/convention-2024.md"),
    )
    .unwrap();
    std::fs::write(dir.join("deck.pptx"), pptx).unwrap();
    dir.join("course.toml").to_str().unwrap().to_string()
}

#[test]
fn should_cite_a_pptx_slide_in_validate_and_report() {
    let dir = tempfile::tempdir().unwrap();
    // question 1 cites place "2" of the source: slides are keyed s<N>, so cite s2 instead
    let course = course_citing(dir.path(), &make_pptx(&["Introducción", "La persona trabajadora tiene derecho a quince días naturales", "Cierre"]));
    let text = std::fs::read_to_string(&course).unwrap().replace("convention-2026#2#", "convention-2026#s2#");
    std::fs::write(&course, text).unwrap();
    let args = |c: &str| vec![c.to_string(), course.clone()];
    let validate = run(&args("validate"), "2026-12-22");
    assert!(!validate.stdout.contains("V001"), "{}", validate.stdout);
    let out = dir.path().join("report.md");
    let mut report_args = args("report");
    report_args.extend(["--out".to_string(), out.to_str().unwrap().to_string()]);
    assert_eq!(run(&report_args, "2026-12-22").code, 0);
    let report = std::fs::read_to_string(out).unwrap();
    assert!(report.contains("Diapositiva 2 de convention-2026"), "{report}");
}
