//! Small helpers to write Moodle backup XML.

/// Moodle's marker for a NULL column.
pub const NULL: &str = "$@NULL@$";

pub const HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

/// Escapes text for an element body.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_escape_markup_characters_when_text_has_them() {
        assert_eq!(escape("Módulo <1> & \"2\""), "Módulo &lt;1&gt; &amp; \"2\"");
    }
}
