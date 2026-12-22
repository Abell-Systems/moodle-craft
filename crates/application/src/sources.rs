//! Reading the documents a course cites. The files themselves are read by infrastructure.

use moodle_craft_domain::SpecError;

/// Reads a source file as its places in document order: `(locator, text)`.
/// `file` is `Source::file` as written in the course.
pub trait SourceReader {
    fn read(&self, file: &str) -> Result<Vec<(String, String)>, SpecError>;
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

/// Text as the source check compares it: no bold or italic markers, one space between words, lowercase,
/// and Spanish accents composed (so `d\u{301}` forms and precomposed ones match).
pub fn normalize(text: &str) -> String {
    let mut composed = String::with_capacity(text.len());
    for c in text.chars().filter(|c| *c != '*' && *c != '_').flat_map(char::to_lowercase) {
        let merged = composed.chars().last().and_then(|prev| compose(prev, c));
        match merged {
            Some(m) => {
                composed.pop();
                composed.push(m);
            }
            None => composed.push(c),
        }
    }
    composed.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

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
