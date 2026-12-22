//! Slides of a `.pptx` in show order, keyed `s1`, `s2`…; notes, images and charts are not read.

use std::collections::HashMap;
use std::path::Path;

use moodle_craft_domain::SpecError;

use super::office::{entry, fail, open, parse};

const WHAT: &str = "la presentación";
const DRAWING: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const PRESENTATION: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

pub(super) fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError> {
    let mut zip = open(path, WHAT)?;
    let rels_text = entry(&mut zip, "ppt/_rels/presentation.xml.rels", WHAT, path)?;
    let rels_doc = parse(&rels_text, WHAT, path)?;
    let targets: HashMap<&str, &str> = rels_doc
        .descendants()
        .filter_map(|n| Some((n.attribute("Id")?, n.attribute("Target")?)))
        .collect();
    let presentation_text = entry(&mut zip, "ppt/presentation.xml", WHAT, path)?;
    let presentation = parse(&presentation_text, WHAT, path)?;
    let mut places = Vec::new();
    let slide_ids = presentation.descendants().filter(|n| n.has_tag_name((PRESENTATION, "sldId")));
    for (i, id) in slide_ids.enumerate() {
        let rid = id.attribute((RELATIONSHIPS, "id")).unwrap_or("");
        let target = targets.get(rid).ok_or_else(|| fail(WHAT, path, format!("la diapositiva {} no tiene relación {rid}", i + 1)))?;
        let name = format!("ppt/{}", target.strip_prefix("/ppt/").unwrap_or(target));
        let slide_text = entry(&mut zip, &name, WHAT, path)?;
        let slide = parse(&slide_text, WHAT, path)?;
        // runs inside a paragraph are joined without a space: PowerPoint splits words into runs
        let text = slide
            .descendants()
            .filter(|n| n.has_tag_name((DRAWING, "p")))
            .map(|p| {
                p.descendants().filter(|n| n.has_tag_name((DRAWING, "t"))).map(|t| t.text().unwrap_or("")).collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        places.push((format!("s{}", i + 1), text.trim().to_string()));
    }
    Ok(places)
}
