//! The course skeleton an AI drafts (`course.draft.toml`): audited like a course, but it becomes `course.toml` only when a person accepts it.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use moodle_craft_application::{SourceReader, all_issues};
use moodle_craft_domain::{Course, Issue, Level, SpecError};

use crate::course_toml::{load_course, parse_course};
use crate::proposals::{question_toml, write_atomic};
use crate::sources::FileSources;

pub const DRAFT_FILE: &str = "course.draft.toml";
const PREVIOUS_FILE: &str = "course.previous.toml";
const SKELETON_KEYS: [&str; 6] = ["name", "total_points", "outcomes", "sources", "modules", "rubrics"];

/// What the audit says about a draft; the draft is saved even with errors so it can be corrected and sent again.
#[derive(Debug)]
pub struct DraftReport {
    pub issues: Vec<Issue>,
}

fn io(path: &Path, e: &std::io::Error) -> SpecError {
    SpecError(format!("No se puede escribir {}: {e}", path.display()))
}

/// The audit of a draft: the usual findings plus every registered source that cannot be read (there are no questions yet to cite it).
fn draft_issues(course: &Course, folder: &Path) -> Vec<Issue> {
    let reader = FileSources { base: folder.into() };
    let mut issues = all_issues(course, &reader);
    for s in &course.sources {
        if let Err(e) = reader.read(&s.file) {
            issues.push(Issue::error("V001", format!("No se puede leer la fuente «{}» ({}): {}", s.id, s.file, e.0), format!("source:{}", s.id)));
        }
    }
    issues
}

fn duplicate(kind: &str, ids: impl Iterator<Item = String>) -> Result<(), SpecError> {
    let mut seen = HashSet::new();
    for id in ids {
        if !seen.insert(id.clone()) {
            return Err(SpecError(format!("{kind} «{id}» está repetido en el borrador.")));
        }
    }
    Ok(())
}

/// Shape errors the audit does not report: repeated ids, a rubric of a module that does not exist, a source outside `sources/`.
fn check_structure(course: &Course) -> Result<(), SpecError> {
    duplicate("El módulo", course.modules.iter().map(|m| m.id.clone()))?;
    duplicate("La unidad", course.modules.iter().flat_map(|m| m.units.iter().map(|u| u.id.clone())))?;
    duplicate("La fuente", course.sources.iter().map(|s| s.id.clone()))?;
    duplicate("La rúbrica", course.rubrics.iter().map(|r| r.id.clone()))?;
    for r in &course.rubrics {
        if !course.modules.iter().any(|m| m.id == r.module) {
            return Err(SpecError(format!("La rúbrica «{}» es de un módulo que no existe: «{}».", r.id, r.module)));
        }
    }
    for s in &course.sources {
        let path = Path::new(&s.file);
        let clean = path.components().all(|c| matches!(c, Component::Normal(_)));
        if !clean || !path.starts_with("sources") {
            return Err(SpecError(format!("La fuente «{}» apunta a «{}», que no está en la carpeta «sources» del curso.", s.id, s.file)));
        }
    }
    Ok(())
}

/// Save `skeleton` (name, total_points, outcomes, sources, modules, rubrics: no questions) as `<folder>/course.draft.toml`.
pub fn write_course_draft(folder: &Path, skeleton: &toml::Table) -> Result<DraftReport, SpecError> {
    if let Some(key) = skeleton.keys().find(|k| !SKELETON_KEYS.contains(&k.as_str())) {
        let hint = if key == "questions" { " Las preguntas se proponen una a una con propose_question." } else { "" };
        return Err(SpecError(format!("El borrador no admite el campo «{key}».{hint}")));
    }
    let text = skeleton.to_string();
    let course = parse_course(&text, folder)?;
    check_structure(&course)?;
    let path = folder.join(DRAFT_FILE);
    std::fs::create_dir_all(folder).map_err(|e| io(folder, &e))?;
    write_atomic(&path, text.as_bytes()).map_err(|e| io(&path, &e))?;
    Ok(DraftReport { issues: draft_issues(&course, folder) })
}

/// The saved draft and its audit, or `None` when there is no draft.
pub fn read_course_draft(folder: &Path) -> Option<Result<(Course, DraftReport), SpecError>> {
    let path = folder.join(DRAFT_FILE);
    path.is_file().then(|| {
        let course = load_course(&path)?;
        let issues = draft_issues(&course, folder);
        Ok((course, DraftReport { issues }))
    })
}

/// Make the draft the course. Refused with errors in the draft, without the approver's name, or if an approved question
/// would lose its unit, criterion or source. An existing `course.toml` is kept as `course.previous.toml`; its approved
/// questions are carried over.
pub fn accept_course_draft(folder: &Path, approver: &str, today: &str) -> Result<(), SpecError> {
    if approver.trim().is_empty() {
        return Err(SpecError("Escribe tu nombre para aceptar el borrador.".into()));
    }
    let Some(read) = read_course_draft(folder) else { return Err(SpecError("No hay ningún borrador del curso.".into())) };
    let (draft, report) = read?;
    let errors = report.issues.iter().filter(|i| i.level == Level::Error).count();
    if errors > 0 {
        return Err(SpecError(format!("El borrador tiene {errors} error(es); corrígelos antes de aceptarlo.")));
    }
    let course_path = folder.join("course.toml");
    let existing = if course_path.is_file() { Some(load_course(&course_path)?) } else { None };
    let mut text = format!("# Esqueleto aceptado por {} el {today}.\n{}", approver.trim().replace(['\n', '\r'], " "), std::fs::read_to_string(folder.join(DRAFT_FILE)).map_err(|e| io(&folder.join(DRAFT_FILE), &e))?);
    if let Some(old) = &existing {
        for q in &old.questions {
            let unit = draft.modules.iter().flat_map(|m| &m.units).any(|u| u.id == q.unit);
            let criterion = draft.rubrics.iter().flat_map(|r| &r.criteria).any(|c| c.name == q.criterion);
            let sources = q.checks.iter().all(|c| c.source == "ABSENT" || draft.sources.iter().any(|s| s.id == c.source));
            if !(unit && criterion && sources) {
                return Err(SpecError(format!("El borrador quitaría la unidad, el criterio o la fuente que usa la pregunta {}, que ya está aprobada.", q.n)));
            }
            text.push_str(&question_toml(q));
        }
    }
    parse_course(&text, folder)?; // never write a course the loader cannot read back
    if existing.is_some() {
        let previous = folder.join(PREVIOUS_FILE);
        std::fs::copy(&course_path, &previous).map_err(|e| io(&previous, &e))?;
    }
    write_atomic(&course_path, text.as_bytes()).map_err(|e| io(&course_path, &e))?;
    std::fs::remove_file(folder.join(DRAFT_FILE)).map_err(|e| io(&folder.join(DRAFT_FILE), &e))
}

/// Delete the draft; the course is not touched.
pub fn discard_course_draft(folder: &Path) -> Result<(), SpecError> {
    let path: PathBuf = folder.join(DRAFT_FILE);
    std::fs::remove_file(&path).map_err(|e| SpecError(format!("No se puede borrar el borrador {}: {e}", path.display())))
}
