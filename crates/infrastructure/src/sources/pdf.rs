//! Pages of a `.pdf`, keyed `p1`, `p2`…, with the text the PDF draws (no OCR: a scan has no text to read).

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use moodle_craft_domain::SpecError;

pub(super) const NOTE: &str = "texto extraído de un PDF: puede tener errores de extracción; comprueba la cita en el original";

fn fail(path: &Path, reason: impl std::fmt::Display) -> SpecError {
    SpecError(format!("No se puede leer la fuente {}: {reason}", path.display()))
}

/// The text of a page as a person would type it: words split by a hyphen at a line end joined,
/// soft hyphens dropped, ligatures expanded, runs of spaces collapsed, empty lines dropped.
pub(super) fn clean_page(raw: &str) -> String {
    let mut text = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\u{ad}' => {}
            'ﬀ' => text.push_str("ff"),
            'ﬁ' => text.push_str("fi"),
            'ﬂ' => text.push_str("fl"),
            'ﬃ' => text.push_str("ffi"),
            'ﬄ' => text.push_str("ffl"),
            '-' if i > 0 && chars[i - 1].is_alphabetic() => {
                let mut j = i + 1;
                while chars.get(j).is_some_and(|c| *c == ' ' || *c == '\t') {
                    j += 1;
                }
                if chars.get(j) == Some(&'\n') && chars.get(j + 1).is_some_and(|c| c.is_lowercase()) {
                    i = j; // the hyphen and the line break go; the word continues on the next line
                } else {
                    text.push('-');
                }
            }
            _ => text.push(c),
        }
        i += 1;
    }
    text.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError> {
    let bytes = std::fs::read(path).map_err(|e| fail(path, e))?;
    let pages = match catch_unwind(AssertUnwindSafe(|| pdf_extract::extract_text_from_mem_by_pages(&bytes))) {
        Ok(Ok(pages)) => pages,
        Ok(Err(e)) => {
            let reason = e.to_string();
            let lower = reason.to_lowercase();
            return Err(if lower.contains("encrypt") || lower.contains("decrypt") || lower.contains("password") {
                fail(path, "el PDF está protegido con contraseña")
            } else {
                fail(path, format!("no se puede leer el PDF: {reason}"))
            });
        }
        Err(_) => return Err(fail(path, "no se puede leer el PDF: el archivo está dañado o tiene una estructura que no se entiende")),
    };
    let places: Vec<(String, String)> = pages
        .iter()
        .enumerate()
        .map(|(i, page)| (format!("p{}", i + 1), clean_page(page)))
        .filter(|(_, text)| !text.is_empty())
        .collect();
    if places.is_empty() {
        return Err(fail(path, "el PDF no tiene texto seleccionable: ¿es un escaneo? Hace falta una versión con texto"));
    }
    Ok(places)
}

#[cfg(test)]
mod tests {
    use super::clean_page;

    #[test]
    fn should_expand_ligatures_and_drop_soft_hyphens() {
        assert_eq!(clean_page("o\u{fb01}cina e\u{fb00}ect \u{fb02}ujo su\u{fb03}jo ba\u{fb04}e pro\u{ad}visión"), "oficina effect flujo suffijo baffle provisión");
    }

    #[test]
    fn should_join_a_hyphenated_word_only_when_the_next_line_starts_in_lowercase() {
        assert_eq!(clean_page("la pro-\nvisión"), "la provisión");
        assert_eq!(clean_page("la pro- \nvisión"), "la provisión");
        assert_eq!(clean_page("Art. 5 -\nSegundo"), "Art. 5 -\nSegundo");
        assert_eq!(clean_page("coste-\nBeneficio"), "coste-\nBeneficio");
    }

    #[test]
    fn should_collapse_spaces_and_drop_empty_lines() {
        assert_eq!(clean_page("a   b\n\n  c  \n"), "a b\nc");
    }

    #[test]
    fn should_return_an_empty_text_for_a_blank_page() {
        assert_eq!(clean_page(" \n\u{ad}\n"), "");
    }
}
