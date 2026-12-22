//! The course skeleton: the AI proposes it, the teacher accepts it in the window.

use std::path::Path;

use moodle_craft_domain::{Course, Issue, Level};
use moodle_craft_infrastructure::{read_course_draft, write_course_draft};
use serde_json::{Value, json};

use super::propose::to_toml;
use super::read::base;

fn issues_json(issues: &[Issue]) -> Value {
    let rows: Vec<Value> = issues.iter().map(|i| json!({"level": i.level.word(), "about": i.reference, "message": i.message})).collect();
    json!(rows)
}

fn outline(course: &Course) -> Value {
    json!({
        "name": course.name, "total_points": course.total_points, "outcomes": course.outcomes,
        "sources": course.sources.iter().map(|s| &s.id).collect::<Vec<_>>(),
        "modules": course.modules.iter().map(|m| json!({"id": m.id, "name": m.name, "points": m.points, "units": m.units.iter().map(|u| &u.id).collect::<Vec<_>>()})).collect::<Vec<_>>(),
    })
}

fn summary(saved_note: &str, course: &Course, issues: &[Issue]) -> Result<String, String> {
    let errors = issues.iter().filter(|i| i.level == Level::Error).count();
    let next = if errors == 0 {
        "Sin errores. Dile a la profesora que acepte el borrador en la pestaña Revisión de Moodle Craft; hasta entonces no se pueden proponer preguntas."
    } else {
        "Corrige los errores y vuelve a enviar el borrador completo."
    };
    serde_json::to_string_pretty(&json!({"note": saved_note, "errors": errors, "issues": issues_json(issues), "draft": outline(course), "next": next})).map_err(|e| e.to_string())
}

pub fn propose_course_draft(args: &Value, course: &Path) -> Result<String, String> {
    let Some(map) = args.as_object() else { return Err("Los argumentos deben ser un objeto.".into()) };
    let table: toml::Table = map.iter().filter_map(|(k, v)| Some((k.clone(), to_toml(v)?))).collect();
    let report = write_course_draft(base(course), &table).map_err(|e| e.0)?;
    let saved = read_course_draft(base(course)).ok_or("No se ha podido guardar el borrador.")?.map_err(|e| e.0)?.0;
    summary("Borrador guardado en course.draft.toml. Sustituye a cualquier borrador anterior.", &saved, &report.issues)
}

pub fn get_course_draft(course: &Path) -> Result<String, String> {
    match read_course_draft(base(course)) {
        None => Ok(json!({"exists": false}).to_string()),
        Some(Err(e)) => Err(e.0),
        Some(Ok((draft, report))) => summary("Borrador actual.", &draft, &report.issues),
    }
}
