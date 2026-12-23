//! A video transcript (`.srt` or `.vtt`): the cues grouped by the minute they start in, keyed `m0`, `m1`…

use std::path::Path;

use moodle_craft_domain::SpecError;

/// The minute a `00:12:30,000` or `12:30.000` timestamp falls in.
fn minute(stamp: &str) -> Option<u32> {
    let parts: Vec<u32> = stamp.trim().split([':', ',', '.']).take(if stamp.matches(':').count() >= 2 { 3 } else { 2 }).map(|p| p.parse().ok()).collect::<Option<_>>()?;
    match parts[..] {
        [h, m, _] => Some(h * 60 + m),
        [m, _] => Some(m),
        _ => None,
    }
}

/// Drops the markup of a cue line (`<i>`, `<v Ana>`, `<c.yellow>`).
fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in line.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

pub fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError> {
    let text = std::fs::read_to_string(path).map_err(|e| SpecError(format!("No se puede leer la transcripción {}: {e}", path.display())))?;
    let mut places: Vec<(u32, String)> = Vec::new();
    let mut lines = text.trim_start_matches('\u{feff}').lines().peekable();
    while let Some(line) = lines.next() {
        let Some((start, _)) = line.split_once("-->") else { continue };
        let Some(m) = minute(start) else { continue };
        let mut cue = Vec::new();
        while let Some(next) = lines.next_if(|l| !l.trim().is_empty()) {
            cue.push(plain(next));
        }
        let cue = cue.into_iter().filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" ");
        if cue.is_empty() {
            continue;
        }
        match places.iter_mut().find(|(k, _)| *k == m) {
            Some((_, text)) => {
                text.push(' ');
                text.push_str(&cue);
            }
            None => places.push((m, cue)),
        }
    }
    Ok(places.into_iter().map(|(m, text)| (format!("m{m}"), text)).collect())
}
