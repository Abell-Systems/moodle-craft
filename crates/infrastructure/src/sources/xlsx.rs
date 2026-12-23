//! A `.xlsx` workbook: one place per sheet in workbook order, keyed `x1`, `x2`…; the text is the sheet name,
//! then one line per row with its non-empty cells separated by tabs. Formulas give their last calculated value.

use std::path::Path;

use moodle_craft_domain::SpecError;
use roxmltree::Node;

use super::office::{entry, fail, open, parse};

const WHAT: &str = "la hoja de cálculo";
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// The text of a shared string or inline string: its runs, without the phonetic guide.
fn string_text(node: Node) -> String {
    node.descendants().filter(|n| n.has_tag_name((MAIN, "t")) && !n.ancestors().any(|a| a.has_tag_name((MAIN, "rPh")))).filter_map(|n| n.text()).collect()
}

fn cell_text(cell: Node, shared: &[String]) -> Option<String> {
    let value = cell.children().find(|c| c.has_tag_name((MAIN, "v"))).and_then(|v| v.text());
    let text = match cell.attribute("t") {
        Some("s") => shared.get(value?.trim().parse::<usize>().ok()?)?.clone(),
        Some("inlineStr") => string_text(cell.children().find(|c| c.has_tag_name((MAIN, "is")))?),
        Some("b") => if value? == "1" { "VERDADERO" } else { "FALSO" }.to_string(),
        _ => value?.to_string(),
    };
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

pub fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError> {
    let mut zip = open(path, WHAT)?;
    let workbook = entry(&mut zip, "xl/workbook.xml", WHAT, path)?;
    let rels = entry(&mut zip, "xl/_rels/workbook.xml.rels", WHAT, path)?;
    let shared_xml = entry(&mut zip, "xl/sharedStrings.xml", WHAT, path).unwrap_or_default();
    let shared: Vec<String> = if shared_xml.is_empty() {
        Vec::new()
    } else {
        parse(&shared_xml, WHAT, path)?.descendants().filter(|n| n.has_tag_name((MAIN, "si"))).map(string_text).collect()
    };
    let workbook = parse(&workbook, WHAT, path)?;
    let rels = parse(&rels, WHAT, path)?;
    let mut places = Vec::new();
    for (i, sheet) in workbook.descendants().filter(|n| n.has_tag_name((MAIN, "sheet"))).enumerate() {
        let name = sheet.attribute("name").unwrap_or_default();
        let target = sheet
            .attribute((REL, "id"))
            .and_then(|id| rels.descendants().find(|r| r.attribute("Id") == Some(id)))
            .and_then(|r| r.attribute("Target"))
            .ok_or_else(|| fail(WHAT, path, format!("la hoja «{name}» no tiene contenido")))?;
        let part = target.strip_prefix('/').map_or_else(|| format!("xl/{target}"), String::from);
        let xml = entry(&mut zip, &part, WHAT, path)?;
        let doc = parse(&xml, WHAT, path)?;
        let mut lines = vec![name.to_string()];
        for row in doc.descendants().filter(|n| n.has_tag_name((MAIN, "row"))) {
            let cells: Vec<String> = row.children().filter(|c| c.has_tag_name((MAIN, "c"))).filter_map(|c| cell_text(c, &shared)).collect();
            if !cells.is_empty() {
                lines.push(cells.join("\t"));
            }
        }
        places.push((format!("x{}", i + 1), lines.join("\n")));
    }
    if places.is_empty() {
        return Err(fail(WHAT, path, "no tiene hojas que pueda leer (guárdalo de nuevo como «Libro de Excel (.xlsx)» normal)"));
    }
    Ok(places)
}
