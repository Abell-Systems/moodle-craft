//! Plain-text and Markdown sources: articles (`**Art. N.**`) or pages (form feed).

use std::path::Path;

use moodle_craft_domain::SpecError;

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
    let mut out: Vec<(String, String)> = Vec::new();
    let mut at = 0;
    while let Some(i) = text[at..].find("**Art. ") {
        let start = at + i;
        let Some((number, body)) = article_head(&text[start..]) else {
            at = start + 7;
            continue;
        };
        let body_start = start + body;
        // an article ends where "\n\n**Art." begins, or at the end of the text; what follows is not scanned inside it
        let end = text[body_start..].find("\n\n**Art.").map_or(text.len(), |e| body_start + e);
        let body_text = text[body_start..end].trim().to_string();
        match out.iter_mut().find(|(k, _)| k == number) {
            Some(existing) => existing.1 = body_text, // as a dictionary: one place per number, the last text wins
            None => out.push((number.to_string(), body_text)),
        }
        at = end;
    }
    out
}

/// Markdown notes: one place per `#` heading (`h1`, `h2`…, like Word); no headings: the whole text is `p1`.
fn headings_or_whole(text: &str) -> Vec<(String, String)> {
    let mut sections: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') || sections.is_empty() {
            sections.push(String::new());
        }
        let last = sections.last_mut().expect("a section was just pushed");
        last.push_str(line);
        last.push('\n');
    }
    let has_heading = text.lines().any(|l| l.starts_with('#'));
    sections
        .into_iter()
        .enumerate()
        .filter(|(_, s)| !s.trim().is_empty())
        .map(|(i, s)| (if has_heading { format!("h{}", i + 1) } else { "p1".to_string() }, s.trim().to_string()))
        .collect()
}

pub(super) fn places(text: &str) -> Vec<(String, String)> {
    let articles = articles(text);
    if !articles.is_empty() {
        return articles;
    }
    if !text.contains('\x0c') {
        return headings_or_whole(text);
    }
    text.split('\x0c')
        .enumerate()
        .filter(|(_, page)| !page.trim().is_empty())
        .map(|(i, page)| (format!("p{}", i + 1), page.trim().to_string()))
        .collect()
}

pub(super) fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| SpecError(format!("No se puede leer la fuente {}: {}", path.display(), crate::io_reason::io_reason(&e))))?;
    let text = raw.strip_prefix('\u{feff}').unwrap_or(&raw).replace("\r\n", "\n");
    Ok(places(&text))
}
