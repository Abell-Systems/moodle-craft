//! Check the questions against the documents they cite. Messages are in Spanish.

use moodle_craft_domain::{Check, Course, Issue, SourceStatus};

use crate::sources::{normalize, SourceReader};
use crate::validate::{validate_points, validate_traceability};

/// The source id a question uses to say "this is not in any source".
pub const ABSENT: &str = "ABSENT";
/// Kind of a question whose answer comes from the author, not from a source.
pub const ORIGINAL: &str = "original";
/// Shorter fragments match almost any place.
const MIN_FRAGMENT: usize = 6;

type Places = Vec<(String, String)>;

/// The sources that can be read, in course order. An unreadable one is reported as V001 where a question cites it.
pub(crate) fn load_sources(course: &Course, reader: &dyn SourceReader) -> Vec<(String, Places)> {
    course.sources.iter().filter_map(|s| reader.read(&s.file).ok().map(|p| (s.id.clone(), p))).collect()
}

/// Why a declared source cannot be read, to say it in V001.
fn unreadable_reason(course: &Course, reader: &dyn SourceReader, id: &str) -> Option<String> {
    let source = course.sources.iter().find(|s| s.id == id)?;
    reader.read(&source.file).err().map(|e| e.0)
}

pub fn verify_questions(course: &Course, reader: &dyn SourceReader) -> Vec<Issue> {
    let sources = load_sources(course, reader);
    let status = |id: &str| course.sources.iter().find(|s| s.id == id).map(|s| s.status);
    let mut issues = Vec::new();
    for (id, places) in &sources {
        if places.is_empty() {
            issues.push(Issue::warning(
                "V008",
                format!("La fuente «{id}» no tiene ningún apartado reconocible (artículos «**Art. N.**», títulos de Markdown, páginas separadas por salto de página, una presentación .pptx o un documento .docx)."),
                format!("source:{id}"),
            ));
        }
    }
    for q in &course.questions {
        let reference = format!("question:{}", q.n);
        let n = q.n;
        if q.kind == "deprecated" && !q.checks.iter().any(|c| status(&c.source) == Some(SourceStatus::Deprecated)) {
            issues.push(Issue::error(
                "V009",
                format!("La pregunta {n} es de tipo deprecated, pero no cita ninguna fuente derogada."),
                &reference,
            ));
        }
        if q.checks.is_empty() && q.kind != ORIGINAL {
            issues.push(Issue::error("V004", format!("La pregunta {n} no tiene ninguna verificación."), &reference));
        }
        for c in &q.checks {
            verify_check(course, reader, &sources, &format!("La pregunta {n}"), &q.kind, c, &reference, &mut issues);
        }
    }
    issues
}

/// One cite of `who` ("La pregunta 3", "La sección «X»"): the fragment must appear word for word in the place it names.
#[allow(clippy::too_many_arguments)]
pub(crate) fn verify_check(course: &Course, reader: &dyn SourceReader, sources: &[(String, Places)], who: &str, kind: &str, c: &Check, reference: &str, issues: &mut Vec<Issue>) {
    let status = |id: &str| course.sources.iter().find(|s| s.id == id).map(|s| s.status);
    let place = |source: &str, place: &str| {
        sources.iter().find(|(id, _)| id == source).map(|(_, places)| places.iter().find(|(p, _)| p == place))
    };
    let fragment = normalize(&c.fragment);
    if c.source != ABSENT && fragment.chars().count() < MIN_FRAGMENT {
        issues.push(Issue::warning(
            "V007",
            format!("{who}: el fragmento «{}» es tan corto que casi cualquier artículo lo contiene.", c.fragment),
            reference,
        ));
    }
    if c.source == ABSENT {
        let found = sources
            .iter()
            .find(|(_, places)| places.iter().any(|(_, text)| normalize(text).contains(&fragment)));
        if let Some((id, _)) = found {
            issues.push(Issue::error(
                "V005",
                format!("{who} es de tipo ausente, pero «{}» aparece en {id}.", c.fragment),
                reference,
            ));
        }
        return;
    }
    match place(&c.source, &c.place) {
        None => {
            let reason = unreadable_reason(course, reader, &c.source).map(|r| format!(" Motivo: {r}")).unwrap_or_default();
            issues.push(Issue::error(
                "V001",
                format!("{who} cita la fuente «{}», que no existe o no se puede leer.{reason}", c.source),
                reference,
            ));
        }
        Some(None) => issues.push(Issue::error(
            "V002",
            format!("{who} cita el apartado {}, que no está en {}.", c.place, c.source),
            reference,
        )),
        Some(Some((_, text))) if !normalize(text).contains(&fragment) => issues.push(Issue::error(
            "V003",
            format!("{who}: «{}» no aparece en el apartado {} de {}.", c.fragment, c.place, c.source),
            reference,
        )),
        Some(_) if status(&c.source) == Some(SourceStatus::Deprecated) && kind != "deprecated" => {
            issues.push(Issue::error(
                "V006",
                format!("{who} cita {}, que está derogada, y no es de tipo deprecated.", c.source),
                reference,
            ))
        }
        Some(_) => {}
    }
}

/// For each readable source, the places no question cites.
pub fn coverage(course: &Course, reader: &dyn SourceReader) -> Vec<(String, Vec<String>)> {
    load_sources(course, reader)
        .into_iter()
        .map(|(id, places)| {
            let uncited = places
                .into_iter()
                .map(|(p, _)| p)
                .filter(|p| !course.questions.iter().any(|q| q.checks.iter().any(|c| c.source == id && &c.place == p)))
                .collect();
            (id, uncited)
        })
        .collect()
}

/// A document shown to the students that is too big to pack goes unpacked: say so.
fn material_sizes(course: &Course, reader: &dyn SourceReader) -> Vec<Issue> {
    let limit_mb = crate::MAX_MATERIAL_BYTES / (1024 * 1024);
    course
        .sources
        .iter()
        .filter(|s| s.student_visible && reader.size(&s.file).is_some_and(|n| n > crate::MAX_MATERIAL_BYTES))
        .map(|s| {
            Issue::warning(
                "MATERIAL_TOO_BIG",
                format!("El documento «{}» pesa más de {limit_mb} MB y no irá en el archivo del curso: súbelo a Moodle aparte.", s.file),
                format!("source:{}", s.id),
            )
        })
        .collect()
}

/// Every finding of the audit, in the order the teacher reads them: points, traceability, sources.
pub fn all_issues(course: &Course, reader: &dyn SourceReader) -> Vec<Issue> {
    let mut issues = validate_points(course);
    issues.extend(validate_traceability(course));
    issues.extend(crate::validate::validate_materials(course));
    issues.extend(crate::validate::validate_quizzes(course));
    issues.extend(material_sizes(course, reader));
    issues.extend(verify_questions(course, reader));
    issues
}

const MAX_BULLETS: usize = 6;
const MAX_BULLET_CHARS: usize = 160;

/// Notes can enter the course only if every section cites passages that really say what is cited.
pub fn check_notes(course: &Course, notes: &moodle_craft_domain::Notes, reader: &dyn SourceReader) -> Result<(), moodle_craft_domain::SpecError> {
    use moodle_craft_domain::SpecError;
    if notes.status != "proposed" {
        return Err(SpecError(format!("Los apuntes {} ya están en estado «{}».", notes.id, notes.status)));
    }
    if !course.modules.iter().any(|m| m.units.iter().any(|u| u.id == notes.unit)) {
        return Err(SpecError(format!("La unidad «{}» no existe en el curso.", notes.unit)));
    }
    if course.sources.iter().any(|s| s.id == notes.id) {
        return Err(SpecError(format!("Ya existe una fuente «{}». Elige otro identificador.", notes.id)));
    }
    if notes.title.trim().is_empty() || notes.sections.is_empty() {
        return Err(SpecError("Los apuntes necesitan un título y al menos una sección.".into()));
    }
    let sources = load_sources(course, reader);
    let mut problems = Vec::new();
    for s in &notes.sections {
        if s.heading.trim().is_empty() || s.body.trim().is_empty() {
            problems.push("una sección no tiene título o texto".to_string());
        }
        if s.cites.is_empty() {
            problems.push(format!("la sección «{}» no cita ningún documento", s.heading));
        }
        if s.bullets.len() > MAX_BULLETS || s.bullets.iter().any(|b| b.trim().is_empty() || b.chars().count() > MAX_BULLET_CHARS) {
            problems.push(format!("la sección «{}» debe tener como máximo {MAX_BULLETS} viñetas, ninguna vacía ni de más de {MAX_BULLET_CHARS} caracteres", s.heading));
        }
        let who = format!("La sección «{}»", s.heading);
        let mut issues = Vec::new();
        for c in &s.cites {
            if c.source == ABSENT {
                problems.push(format!("{who} no puede citar ABSENT"));
            } else {
                verify_check(course, reader, &sources, &who, "normal", c, "notes", &mut issues);
            }
        }
        problems.extend(issues.iter().filter(|i| i.level == moodle_craft_domain::Level::Error).map(|i| i.message.clone()));
    }
    if problems.is_empty() { Ok(()) } else { Err(SpecError(format!("Los apuntes no pasan las verificaciones: {}", problems.join("; ")))) }
}
