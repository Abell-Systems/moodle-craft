//! Reading the documents a course cites. The files themselves are read by infrastructure.

use moodle_craft_domain::SpecError;

/// Reads a source file as its places in document order: `(locator, text)`.
/// `file` is `Source::file` as written in the course.
/// Documents above this size are not packed into the course: Moodle limits uploads.
pub const MAX_MATERIAL_BYTES: u64 = 50 * 1024 * 1024;

pub trait SourceReader {
    fn read(&self, file: &str) -> Result<Vec<(String, String)>, SpecError>;

    /// The size in bytes of `file`, when it can be known.
    fn size(&self, _file: &str) -> Option<u64> {
        None
    }

    /// A warning the report prints under every passage quoted from `file` (for text that was extracted, not written).
    fn note(&self, _file: &str) -> Option<String> {
        None
    }
}

/// Compose `base` + combining mark for the accents Spanish uses (a, e, i, o, u with acute, u with diaeresis, n with tilde).
fn compose(base: char, mark: char) -> Option<char> {
    Some(match (base, mark) {
        ('a', '\u{301}') => 'á',
        ('e', '\u{301}') => 'é',
        ('i', '\u{301}') => 'í',
        ('o', '\u{301}') => 'ó',
        ('u', '\u{301}') => 'ú',
        ('u', '\u{308}') => 'ü',
        ('n', '\u{303}') => 'ñ',
        _ => return None,
    })
}

/// The text with Spanish accents written as single characters (what Python calls NFC, for the accents we meet).
pub fn compose_accents(text: &str) -> String {
    let mut composed = String::with_capacity(text.len());
    for c in text.chars() {
        match composed.chars().last().and_then(|prev| compose(prev, c)) {
            Some(m) => {
                composed.pop();
                composed.push(m);
            }
            None => composed.push(c),
        }
    }
    composed
}

/// Text as the source check compares it: no bold or italic markers, one space between words, lowercase,
/// and Spanish accents composed (so decomposed forms and precomposed ones match).
pub fn normalize(text: &str) -> String {
    let lower: String = text.chars().filter(|c| *c != '*' && *c != '_').flat_map(char::to_lowercase).collect();
    compose_accents(&lower).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `normalize` without accents (`á` is `a`), to search text the way a person types it. Same number of characters as `normalize`.
pub fn fold(text: &str) -> String {
    normalize(text)
        .chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_ignore_accents_and_case_when_folding() {
        assert_eq!(fold("**Cuántos**  DÍAS"), "cuantos dias");
    }

    #[test]
    fn should_strip_bold_and_collapse_whitespace_and_lowercase_when_normalising() {
        assert_eq!(normalize("**Quince**  días\n naturales_"), "quince días naturales");
    }

    #[test]
    fn should_match_composed_and_decomposed_accents_when_normalising() {
        assert_eq!(normalize("cancio\u{301}n"), normalize("canción"));
        assert_eq!(normalize("CANCIO\u{301}N, pin\u{303}a"), "canción, piña");
    }

    #[test]
    fn should_treat_non_breaking_space_as_a_space_when_normalising() {
        assert_eq!(normalize("quince\u{a0}días"), "quince días");
    }
}
