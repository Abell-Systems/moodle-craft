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
    files.extend(moodle_craft_infrastructure::list_notes(folder));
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

/// The configuration an AI client (Claude Code, another MCP client…) needs. No folder: the server follows the course open in the window.
pub fn connect_snippet(program: &Path) -> String {
    format!("{{\n  \"mcpServers\": {{\n    \"moodle-craft\": {{\n      \"command\": {},\n      \"args\": []\n    }}\n  }}\n}}", json_string(&program.to_string_lossy()))
}

/// Claude Desktop's settings file, if its folder exists on this computer.
pub fn claude_desktop_config() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut candidates = Vec::new();
    if cfg!(windows) {
        // The Microsoft Store build keeps its files under Packages\Claude_*\LocalCache\Roaming.
        if let Some(packages) = var("LOCALAPPDATA").map(|d| d.join("Packages")).and_then(|d| std::fs::read_dir(d).ok()) {
            for entry in packages.filter_map(Result::ok).filter(|e| e.file_name().to_string_lossy().starts_with("Claude_")) {
                candidates.push(entry.path().join("LocalCache").join("Roaming").join("Claude"));
            }
        }
        candidates.extend(var("APPDATA").map(|d| d.join("Claude")));
    } else {
        candidates.extend(var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config"))).map(|d| d.join("Claude")));
    }
    candidates.into_iter().find(|d| d.is_dir()).map(|d| d.join("claude_desktop_config.json"))
}

/// Whether Claude Desktop's settings already list Moodle Craft.
pub fn claude_connected(config_file: &Path) -> bool {
    std::fs::read_to_string(config_file).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).is_some_and(|v| v["mcpServers"]["moodle-craft"].is_object())
}

/// Add Moodle Craft to Claude Desktop's settings: everything else in the file stays, and the old file is kept as `.json.bak`.
/// Never creates Claude's own folder: no folder means Claude Desktop is not installed.
pub fn connect_claude_desktop(config_file: &Path, program: &Path) -> Result<String, String> {
    if !config_file.parent().is_some_and(Path::is_dir) {
        return Err("No encuentro Claude Desktop en este equipo. Instálalo desde claude.com/download, ábrelo una vez y vuelve a pulsar el botón.".into());
    }
    let mut config = match std::fs::read_to_string(config_file) {
        Ok(text) if text.trim().is_empty() => serde_json::json!({}),
        Ok(text) => serde_json::from_str::<serde_json::Value>(&text).ok().filter(serde_json::Value::is_object).ok_or("El archivo de ajustes de Claude Desktop no se puede leer; no lo he tocado.")?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
        Err(e) => return Err(format!("No se pudo leer los ajustes de Claude Desktop ({e}); no los he tocado.")),
    };
    let servers = config.as_object_mut().expect("checked above").entry("mcpServers").or_insert_with(|| serde_json::json!({}));
    let Some(servers) = servers.as_object_mut() else {
        return Err("Los ajustes de Claude Desktop tienen un formato que no esperaba; no los he tocado.".into());
    };
    servers.insert("moodle-craft".into(), serde_json::json!({"command": program.to_string_lossy(), "args": []}));
    if config_file.is_file() {
        std::fs::copy(config_file, config_file.with_extension("json.bak")).map_err(|e| format!("No pude guardar una copia de los ajustes de Claude Desktop ({e}); no los he tocado."))?;
    }
    let text = serde_json::to_string_pretty(&config).expect("a json value always serializes");
    std::fs::write(config_file, text).map_err(|e| format!("No pude escribir los ajustes de Claude Desktop: {e}"))?;
    Ok("Listo. Cierra Claude Desktop del todo (también el icono de la bandeja) y vuelve a abrirlo.".into())
}
