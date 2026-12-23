mod common;

use common::office::zip_of;
use moodle_craft_application::SourceReader;
use moodle_craft_infrastructure::FileSources;

const NS: &str = r#"xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;

/// A workbook with two sheets listed in the order `sheets` (name, file): the file names do not follow the show order.
fn workbook(sheets: &[(&str, &str, String)], strings: &[&str]) -> Vec<u8> {
    let listed: String = sheets.iter().enumerate().map(|(i, (name, _, _))| format!(r#"<sheet name="{name}" sheetId="{}" r:id="rId{}"/>"#, i + 1, i + 1)).collect();
    let rels: String = sheets.iter().enumerate().map(|(i, (_, file, _))| format!(r#"<Relationship Id="rId{}" Target="worksheets/{file}"/>"#, i + 1)).collect();
    let workbook = format!("<workbook {NS}><sheets>{listed}</sheets></workbook>");
    let rels = format!(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#);
    let shared = format!("<sst {NS}>{}</sst>", strings.iter().map(|s| format!("<si><t>{s}</t></si>")).collect::<String>());
    let paths: Vec<String> = sheets.iter().map(|(_, file, _)| format!("xl/worksheets/{file}")).collect();
    let mut files: Vec<(&str, &str)> = vec![("xl/workbook.xml", &workbook), ("xl/_rels/workbook.xml.rels", &rels), ("xl/sharedStrings.xml", &shared)];
    for (path, (_, _, xml)) in paths.iter().zip(sheets) {
        files.push((path, xml));
    }
    zip_of(&files)
}

fn sheet(rows: &str) -> String {
    format!("<worksheet {NS}><sheetData>{rows}</sheetData></worksheet>")
}

fn read(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("t.xlsx"), bytes).unwrap();
    FileSources { base: dir.path().into() }.read("t.xlsx").map_err(|e| e.0)
}

#[test]
fn should_give_one_place_per_sheet_with_its_rows_in_order() {
    let rows = r#"<row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c></row><row r="2"><c r="A2" t="s"><v>2</v></c><c r="B2"><v>1200.5</v></c></row>"#;
    let places = read(&workbook(&[("Salarios", "sheet1.xml", sheet(rows))], &["Categoría", "Euros", "Analista"])).unwrap();
    assert_eq!(places, [("x1".to_string(), "Salarios\nCategoría\tEuros\nAnalista\t1200.5".to_string())]);
}

#[test]
fn should_follow_the_order_of_the_workbook_not_the_file_names() {
    let a = sheet(r#"<row r="1"><c r="A1" t="inlineStr"><is><t>segunda</t></is></c></row>"#);
    let b = sheet(r#"<row r="1"><c r="A1" t="inlineStr"><is><t>primera</t></is></c></row>"#);
    let places = read(&workbook(&[("Uno", "sheet2.xml", b), ("Dos", "sheet1.xml", a)], &[])).unwrap();
    assert_eq!((places[0].0.as_str(), places[0].1.as_str()), ("x1", "Uno\nprimera"));
    assert_eq!(places[1].0, "x2");
}

#[test]
fn should_read_formula_results_and_booleans_and_skip_empty_cells() {
    let rows = r#"<row r="1"><c r="A1" t="str"><f>A2&amp;"x"</f><v>texto</v></c><c r="B1" t="b"><v>1</v></c><c r="C1"/><c r="D1"><v>7</v></c></row>"#;
    let places = read(&workbook(&[("H", "sheet1.xml", sheet(rows))], &[])).unwrap();
    assert_eq!(places[0].1, "H\ntexto\tVERDADERO\t7");
}

#[test]
fn should_say_so_in_spanish_when_the_file_is_not_a_workbook() {
    let error = read(b"no es un excel").unwrap_err();
    assert!(error.starts_with("No se puede leer la hoja de cálculo"), "{error}");
}

#[test]
fn should_say_so_when_the_workbook_has_no_sheet_it_can_read() {
    let strict = r#"<workbook xmlns="http://purl.oclc.org/ooxml/spreadsheetml/main"><sheets><sheet name="H" sheetId="1"/></sheets></workbook>"#;
    let rels = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"/>"#;
    let error = read(&zip_of(&[("xl/workbook.xml", strict), ("xl/_rels/workbook.xml.rels", rels)])).unwrap_err();
    assert!(error.starts_with("No se puede leer la hoja de cálculo") && error.contains("hojas"), "{error}");
}
