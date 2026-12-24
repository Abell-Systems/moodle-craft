//! Notes an AI drafted for a unit: `proposals/notes/<id>.toml` while they wait, `materials/<id>.docx` once approved.
//! Same road as questions: nothing is written unless every cite checks, and approval is by a named person.

use std::path::{Path, PathBuf};

use moodle_craft_application::check_notes;
use moodle_craft_domain::{Notes, NotesSection, SpecError};

use crate::course_toml::{load_course, parse_check, parse_course};
use crate::proposals::{proposed_status_line, write_atomic};
use crate::{notes_docx, notes_pptx, set_visible, FileSources};

const FOLDER: &str = "proposals/notes";

fn io(what: &Path, e: std::io::Error) -> SpecError {
    SpecError(format!("No se puede escribir {}: {e}", what.display()))
}

/// The pending and settled notes of a course folder, by file name.
pub fn list_notes(course_folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(course_folder.join(FOLDER))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    files
}

pub fn load_notes(path: &Path) -> Result<Notes, SpecError> {
    let text = std::fs::read_to_string(path).map_err(|e| SpecError(format!("No se pueden leer los apuntes {}: {e}", path.display())))?;
    parse_notes(&text, path)
}

fn parse_notes(text: &str, path: &Path) -> Result<Notes, SpecError> {
    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let raw: toml::Table = text.parse().map_err(|e| SpecError(format!("No se pueden leer los apuntes {name}: {e}")))?;
    let field = |t: &toml::Table, key: &str| -> Result<String, SpecError> {
        match t.get(key) {
            Some(toml::Value::String(s)) => Ok(s.clone()),
            _ => Err(SpecError(format!("Falta la clave «{key}» de los apuntes {name}."))),
        }
    };
    let sections = match raw.get("sections") {
        Some(toml::Value::Array(items)) => items
            .iter()
            .map(|item| {
                let t = item.as_table().ok_or_else(|| SpecError(format!("Cada sección de {name} debe ser una tabla.")))?;
                let cites = match t.get("cites") {
                    Some(toml::Value::Array(c)) => c
                        .iter()
                        .map(|c| {
                            let cite = c.as_str().ok_or_else(|| SpecError(format!("Las citas de {name} deben ser texto.")))?;
                            parse_check(cite, "los apuntes")
                        })
                        .collect::<Result<_, _>>()?,
                    Some(_) => return Err(SpecError(format!("Las citas de una sección de {name} deben ser una lista."))),
                    None => Vec::new(),
                };
                let bullets = match t.get("bullets") {
                    Some(toml::Value::Array(b)) => b
                        .iter()
                        .map(|b| b.as_str().map(str::to_string).ok_or_else(|| SpecError(format!("Las viñetas de {name} deben ser texto."))))
                        .collect::<Result<_, _>>()?,
                    Some(_) => return Err(SpecError(format!("Las viñetas de una sección de {name} deben ser una lista."))),
                    None => Vec::new(),
                };
                Ok(NotesSection { heading: field(t, "heading")?, body: field(t, "body")?, bullets, cites })
            })
            .collect::<Result<_, _>>()?,
        _ => Vec::new(),
    };
    Ok(Notes { id: field(&raw, "id")?, model: field(&raw, "model")?, date: field(&raw, "date")?, input: field(&raw, "input")?, status: field(&raw, "status")?, unit: field(&raw, "unit")?, title: field(&raw, "title")?, sections })
}

/// Write `proposals/notes/<id>.toml` only if the notes would pass every check of `approve_notes`. `notes` holds `unit`, `title`, `sections`.
pub fn write_notes_proposal(course_path: &Path, id: &str, model: &str, input: &str, notes: &toml::Table, today: &str) -> Result<PathBuf, SpecError> {
    let plain = !id.is_empty() && id.len() <= 64 && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit()) && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !plain {
        return Err(SpecError(format!("El identificador «{id}» solo puede llevar minúsculas sin acentos, números y «-» (máximo 64).")));
    }
    if model.trim().is_empty() || input.trim().is_empty() {
        return Err(SpecError("Indica qué modelo escribió los apuntes («model») y de qué partió («input»).".into()));
    }
    let course = load_course(course_path)?;
    let base = course_path.parent().unwrap_or(Path::new("."));
    let target = base.join(FOLDER).join(format!("{id}.toml"));
    if target.exists() || base.join("materials").join(format!("{id}.docx")).exists() {
        return Err(SpecError(format!("Ya existen unos apuntes «{id}». Elige otro identificador.")));
    }
    let mut file = toml::Table::new();
    for (key, value) in [("id", id), ("model", model), ("date", today), ("input", input), ("status", "proposed")] {
        file.insert(key.into(), toml::Value::String(value.into()));
    }
    for (key, value) in notes {
        if !["unit", "title", "sections"].contains(&key.as_str()) {
            return Err(SpecError(format!("No conozco el campo «{key}». Los campos son: id, model, input, unit, title, sections.")));
        }
        file.insert(key.clone(), value.clone());
    }
    let text = file.to_string();
    let parsed = parse_notes(&text, &target)?;
    check_notes(&course, &parsed, &FileSources { base: base.into() })?;
    std::fs::create_dir_all(target.parent().unwrap_or(base)).map_err(|e| io(&target, e))?;
    write_atomic(&target, text.as_bytes()).map_err(|e| io(&target, e))?;
    Ok(target)
}

fn mark(path: &Path, to: &str, extra: &[(&str, &str)]) -> Result<(), SpecError> {
    let text = std::fs::read_to_string(path).map_err(|e| io(path, e))?;
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let at = proposed_status_line(&lines).ok_or_else(|| SpecError(format!("No encuentro la línea `status = \"proposed\"` en {}.", path.display())))?;
    lines[at] = lines[at].replacen("proposed", to, 1);
    for (i, (key, value)) in extra.iter().enumerate() {
        lines.insert(at + 1 + i, format!("{key} = {}", toml::Value::String((*value).into())));
    }
    write_atomic(path, lines.join("\n").as_bytes()).map_err(|e| io(path, e))
}

/// Publish the notes: `materials/<id>.docx`, a source of the unit in `course.toml`, shown to the students. Undone on any failure.
pub fn approve_notes(course_path: &Path, file: &Path, approver: &str, date: &str) -> Result<(), SpecError> {
    let course = load_course(course_path)?;
    let notes = load_notes(file)?;
    let base = course_path.parent().unwrap_or(Path::new("."));
    check_notes(&course, &notes, &FileSources { base: base.into() })?;
    let original = std::fs::read_to_string(course_path).map_err(|e| io(course_path, e))?;
    // (source id, file name, bytes): the notes always, the slides only when a section has bullets
    let mut published = vec![(notes.id.clone(), format!("materials/{}.docx", notes.id), notes_docx(&notes, approver, date))];
    if let Some(slides) = notes_pptx(&notes, approver, date) {
        published.push((format!("{}-slides", notes.id), format!("materials/{}-slides.pptx", notes.id), slides));
    }
    let mut updated = original.clone();
    for (id, relative, _) in &published {
        updated += &format!("\n[[sources]]\nid = {}\nfile = {}\nversion = {}\nstatus = \"current\"\nunit = {}\n", toml_str(id), toml_str(relative), toml_str(date), toml_str(&notes.unit));
    }
    parse_course(&updated, base)?; // never write a course the loader cannot read back
    let undo = |e: SpecError| {
        for (_, relative, _) in &published {
            let _ = std::fs::remove_file(base.join(relative));
        }
        let _ = write_atomic(course_path, original.as_bytes());
        e
    };
    std::fs::create_dir_all(base.join("materials")).map_err(|e| io(base, e))?;
    for (_, relative, bytes) in &published {
        std::fs::write(base.join(relative), bytes).map_err(|e| undo(io(&base.join(relative), e)))?;
    }
    write_atomic(course_path, updated.as_bytes()).map_err(|e| undo(io(course_path, e)))?;
    mark(file, "approved", &[("approved_by", approver), ("approval_date", date)]).map_err(undo)?;
    for (_, relative, _) in &published {
        set_visible(base, relative, true);
    }
    Ok(())
}

fn toml_str(s: &str) -> String {
    toml::Value::String(s.into()).to_string()
}

/// Mark the notes rejected; nothing else changes. Only notes still waiting can be rejected.
pub fn reject_notes(file: &Path) -> Result<(), SpecError> {
    let notes = load_notes(file)?;
    if notes.status != "proposed" {
        return Err(SpecError(format!("Los apuntes {} ya están en estado «{}», no se pueden rechazar.", notes.id, notes.status)));
    }
    mark(file, "rejected", &[])
}
