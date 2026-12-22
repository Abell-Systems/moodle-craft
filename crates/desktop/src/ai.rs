//! What the window shows about the AI connection: the course draft an AI proposed, how to connect an AI, and when files change.
//! Headless like `model`: Spanish view structs, no egui types.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use moodle_craft_application::fmt_g;
use moodle_craft_domain::Level;
use moodle_craft_infrastructure::{DRAFT_FILE, accept_course_draft, discard_course_draft, read_course_draft, today};

use crate::model::{IssueRow, ModuleRow};

/// The course skeleton an AI proposed, ready to read.
pub struct DraftRow {
    pub name: String,
    pub total_points: String,
    pub modules: Vec<ModuleRow>,
    pub issues: Vec<IssueRow>,
    pub errors: usize,
}

/// `None` when there is no draft; `Some(Err)` when the file cannot be read.
pub fn read_draft(folder: &Path) -> Option<Result<DraftRow, String>> {
    read_course_draft(folder).map(|read| {
        let (course, report) = read.map_err(|e| e.0)?;
        let row = |i: &moodle_craft_domain::Issue| IssueRow { level: i.level, text: i.message.clone() };
        let errors = report.issues.iter().filter(|i| i.level == Level::Error).count();
        let issues = report.issues.iter().filter(|i| i.level == Level::Error).chain(report.issues.iter().filter(|i| i.level == Level::Warning)).map(row).collect();
        Ok(DraftRow {
            name: course.name.clone(),
            total_points: fmt_g(course.total_points),
            modules: course
                .modules
                .iter()
                .map(|m| ModuleRow { name: m.name.clone(), points: fmt_g(m.points), hours: m.hours.to_string(), units: m.units.len() })
                .collect(),
            issues,
            errors,
        })
    })
}

/// Make the draft the course; the approver's name is required.
pub fn accept_draft(folder: &Path, approver: &str) -> Result<String, String> {
    accept_course_draft(folder, approver, &today()).map_err(|e| e.0)?;
    Ok("Borrador aceptado: ya es el curso. Las preguntas que proponga la IA aparecerán en Revisión.".into())
}

pub fn discard_draft(folder: &Path) -> Result<String, String> {
    discard_course_draft(folder).map_err(|e| e.0)?;
    Ok("Borrador descartado.".into())
}

/// Modification times and sizes of the files an AI can change; two equal stamps mean nothing changed.
pub type Stamp = Vec<(PathBuf, SystemTime, u64)>;

pub fn stamp(folder: &Path) -> Stamp {
    let mut files: Vec<PathBuf> = vec![folder.join("course.toml"), folder.join(DRAFT_FILE)];
    if let Ok(entries) = std::fs::read_dir(folder.join("proposals")) {
        files.extend(entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")));
    }
    files.sort();
    files
        .into_iter()
        .filter_map(|p| {
            let meta = std::fs::metadata(&p).ok()?;
            Some((p, meta.modified().ok()?, meta.len()))
        })
        .collect()
}

/// Where the console program an AI client launches sits: next to this one.
pub fn mcp_program() -> PathBuf {
    let name = if cfg!(windows) { "moodle-craft-mcp.exe" } else { "moodle-craft-mcp" };
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join(name))).unwrap_or_else(|| PathBuf::from(name))
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The configuration an AI client (Claude Desktop, Claude Code…) needs to start the server for this course folder.
pub fn connect_snippet(program: &Path, folder: &Path) -> String {
    format!(
        "{{\n  \"mcpServers\": {{\n    \"moodle-craft\": {{\n      \"command\": {},\n      \"args\": [{}]\n    }}\n  }}\n}}",
        json_string(&program.to_string_lossy()),
        json_string(&folder.to_string_lossy())
    )
}
