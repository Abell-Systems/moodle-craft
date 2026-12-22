//! Plain-text and Markdown sources: articles (`**Art. N.**`) or pages (form feed).

use std::path::PathBuf;

use moodle_craft_application::SourceReader;
use moodle_craft_domain::SpecError;

/// Reads the sources of a course from the folder that holds `course.toml`.
pub struct FileSources {
    pub base: PathBuf,
}

/// The article that starts at `rest` (`**Art. 12a. Title.** body`): its number and where its body begins.
fn article_head(rest: &str) -> Option<(&str, usize)> {
    let after = rest.strip_prefix("**Art. ")?;
    let digits = after.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let mut end = digits;
    if after.as_bytes().get(end).is_some_and(|b| b.is_ascii_lowercase()) {
        end += 1;
    }
    let number = &after[..end];
    let tail = after[end..].strip_prefix('.')?;
    let close = tail.find("**")?;
    if tail[..close].contains('*') {
        return None;
    }
    Some((number, rest.len() - tail[close + 2..].len()))
}

fn articles(text: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, usize, usize)> = Vec::new(); // number, body start, article start
    let mut at = 0;
    while let Some(i) = text[at..].find("**Art. ") {
        let start = at + i;
        match article_head(&text[start..]) {
            Some((number, body)) => {
                found.push((number.to_string(), start + body, start));
                at = start + body;
            }
            None => at = start + 7,
        }
    }
    let mut out = Vec::new();
    for (k, (number, body, _)) in found.iter().enumerate() {
        // an article ends at the next article that starts after a blank line, or at the end of the text
        let end = found[k + 1..]
            .iter()
            .map(|(_, _, s)| *s)
            .find(|s| text[..*s].ends_with("\n\n"))
            .map_or(text.len(), |s| s - 2);
        out.push((number.clone(), text[*body..end.max(*body)].trim().to_string()));
    }
    out
}

fn places(text: &str) -> Vec<(String, String)> {
    let articles = articles(text);
    if !articles.is_empty() || !text.contains('\x0c') {
        return articles;
    }
    text.split('\x0c')
        .enumerate()
        .filter(|(_, page)| !page.trim().is_empty())
        .map(|(i, page)| (format!("p{}", i + 1), page.trim().to_string()))
        .collect()
}

impl SourceReader for FileSources {
    fn read(&self, file: &str) -> Result<Vec<(String, String)>, SpecError> {
        let lower = file.to_lowercase();
        if [".pptx", ".pdf", ".docx"].iter().any(|ext| lower.ends_with(ext)) {
            return Err(SpecError(format!(
                "No se puede leer la fuente {file}: este formato todavía no está soportado; usa un archivo de texto (.md o .txt)."
            )));
        }
        let path = self.base.join(file);
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| SpecError(format!("No se puede leer la fuente {}: {e}", path.display())))?;
        let text = raw.strip_prefix('\u{feff}').unwrap_or(&raw).replace("\r\n", "\n");
        Ok(places(&text))
    }
}
