//! Small helpers to write Moodle backup XML.

/// Moodle's marker for a NULL column.
pub const NULL: &str = "$@NULL@$";

pub const HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

/// Escapes text for an element body.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Plain text typed by a teacher, stored as HTML: HTML-escaped (so Moodle shows it as typed), then XML-escaped.
pub fn html_text(text: &str) -> String {
    escape(&escape(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_escape_markup_characters_when_text_has_them() {
        assert_eq!(escape("Módulo <1> & \"2\""), "Módulo &lt;1&gt; &amp; \"2\"");
    }

    #[test]
    fn should_escape_twice_when_text_is_stored_as_html() {
        assert_eq!(html_text("a < b"), "a &amp;lt; b");
    }
}
