//! Sections of a `.docx`, one per heading in document order, keyed `h1`, `h2`…; text before the first heading is `h0`.

use std::path::Path;

use moodle_craft_domain::SpecError;
use roxmltree::Node;

use super::office::{entry, open, parse};

const WHAT: &str = "el documento";
const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const MATH: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";

/// Word names its built-in heading styles `heading N` (`Título N` in some Spanish files); the style id may be anything.
fn is_heading_name(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    let level = name.strip_prefix("heading ").or_else(|| name.strip_prefix("título ")).or_else(|| name.strip_prefix("titulo "));
    matches!(level, Some(n) if n.len() == 1 && n.as_bytes()[0] != b'0' && n.as_bytes()[0].is_ascii_digit())
        || matches!(name.as_str(), "title" | "título" | "titulo")
}

/// Ids of the heading styles, including styles based (`w:basedOn`) on one; a cycle of styles ends after a few steps.
fn heading_style_ids(styles: &str, path: &Path) -> Result<Vec<String>, SpecError> {
    let doc = parse(styles, WHAT, path)?;
    let all: Vec<(String, String, Option<String>)> = doc
        .descendants()
        .filter(|n| n.has_tag_name((WORD, "style")))
        .filter_map(|style| {
            let child = |tag: &str| style.children().find(|c| c.has_tag_name((WORD, tag))).and_then(|c| c.attribute((WORD, "val"))).map(String::from);
            Some((style.attribute((WORD, "styleId"))?.to_string(), child("name")?, child("basedOn")))
        })
        .collect();
    let is_heading = |start: &str| {
        let mut id = start;
        for _ in 0..10 {
            let Some((_, name, parent)) = all.iter().find(|(i, _, _)| i == id) else { return false };
            if is_heading_name(name) {
                return true;
            }
            match parent {
                Some(parent) => id = parent.as_str(),
                None => return false,
            }
        }
        false
    };
    Ok(all.iter().filter(|(id, _, _)| is_heading(id)).map(|(id, _, _)| id.clone()).collect())
}

fn style_of<'a>(p: Node<'a, '_>) -> Option<&'a str> {
    let ppr = p.children().find(|c| c.has_tag_name((WORD, "pPr")))?;
    ppr.children().find(|c| c.has_tag_name((WORD, "pStyle")))?.attribute((WORD, "val"))
}

/// The text of a paragraph, equations included: its own runs only (a paragraph nested in a text box is its own paragraph).
fn paragraph_text(p: Node) -> String {
    let mut text = String::new();
    for n in p.descendants().filter(|n| n.is_element() && n.ancestors().find(|a| a.has_tag_name((WORD, "p"))) == Some(p)) {
        if n.has_tag_name((WORD, "t")) || n.has_tag_name((MATH, "t")) {
            text.push_str(n.text().unwrap_or(""));
        } else if n.has_tag_name((WORD, "tab")) {
            text.push(' ');
        } else if n.has_tag_name((WORD, "br")) {
            text.push('\n');
        }
    }
    text.trim().to_string()
}

pub(super) fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError> {
    let mut zip = open(path, WHAT)?;
    let headings = if zip.index_for_name("word/styles.xml").is_some() {
        heading_style_ids(&entry(&mut zip, "word/styles.xml", WHAT, path)?, path)?
    } else {
        Vec::new()
    };
    let document_text = entry(&mut zip, "word/document.xml", WHAT, path)?;
    let document = parse(&document_text, WHAT, path)?;
    let mut sections: Vec<(String, Vec<String>)> = vec![("h0".into(), Vec::new())];
    let mut count = 0;
    for p in document.descendants().filter(|n| n.has_tag_name((WORD, "p"))) {
        // Word writes a text box twice: once in `mc:Fallback`, which is skipped
        if p.ancestors().any(|a| a.tag_name().name() == "Fallback") {
            continue;
        }
        let text = paragraph_text(p);
        if style_of(p).is_some_and(|id| headings.iter().any(|h| h == id)) {
            count += 1;
            sections.push((format!("h{count}"), Vec::new()));
        }
        if !text.is_empty() {
            sections.last_mut().expect("h0 is always there").1.push(text);
        }
    }
    Ok(sections
        .into_iter()
        .filter(|(key, lines)| key != "h0" || !lines.is_empty())
        .map(|(key, lines)| (key, lines.join("\n")))
        .collect())
}
