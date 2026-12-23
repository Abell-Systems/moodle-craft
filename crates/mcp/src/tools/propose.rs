//! `propose_question`: the AI's question becomes a pending proposal only if it passes every check of `approve`.

use std::path::Path;

use moodle_craft_infrastructure::{today, write_proposal};
use serde_json::Value;

/// The keys of a question the AI may send. Anything else is a typo and is refused, not silently dropped.
const QUESTION_KEYS: [&str; 15] = [
    "prompt", "kind", "answer", "unit", "criterion", "checks", "type", "accept", "options", "correct", "value", "tolerance", "formula",
    "variables", "decimals",
];

pub(super) fn to_toml(value: &Value) -> Option<toml::Value> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(b) => toml::Value::Boolean(*b),
        Value::Number(n) => match n.as_i64() {
            Some(i) => toml::Value::Integer(i),
            None => toml::Value::Float(n.as_f64()?),
        },
        Value::String(s) => toml::Value::String(s.clone()),
        Value::Array(items) => toml::Value::Array(items.iter().filter_map(to_toml).collect()),
        Value::Object(map) => toml::Value::Table(map.iter().filter_map(|(k, v)| Some((k.clone(), to_toml(v)?))).collect()),
    })
}

pub fn propose_question(args: &Value, course: &Path) -> Result<String, String> {
    if !course.is_file() {
        return Err("Todavía no hay curso: la profesora debe aceptar primero el borrador del curso en la ventana de Moodle Craft.".into());
    }
    let Some(map) = args.as_object() else { return Err("Los argumentos deben ser un objeto.".into()) };
    let text = |key: &str| map.get(key).and_then(Value::as_str).unwrap_or_default();
    let mut question = toml::Table::new();
    for (key, value) in map {
        let known = QUESTION_KEYS.contains(&key.as_str());
        if !known && !["input", "id", "model", "items"].contains(&key.as_str()) {
            return Err(format!("No conozco el campo «{key}». Los campos son: id, model, input, {}.", [QUESTION_KEYS.as_slice(), &["items"]].concat().join(", ")));
        }
        if (known || key == "items")
            && let Some(v) = to_toml(value)
        {
            question.insert(key.clone(), v);
        }
    }
    question.entry("checks").or_insert_with(|| toml::Value::Array(Vec::new()));
    let id = text("id");
    let path = write_proposal(course, id, text("model"), text("input"), &question, &today()).map_err(|e| e.0)?;
    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    Ok(format!("Propuesta «{id}» creada ({name}); queda pendiente de revisión en la ventana. Aún no forma parte del curso."))
}

pub fn propose_notes(args: &Value, course: &Path) -> Result<String, String> {
    if !course.is_file() {
        return Err("Todavía no hay curso: la profesora debe aceptar primero el borrador del curso en la ventana de Moodle Craft.".into());
    }
    let Some(map) = args.as_object() else { return Err("Los argumentos deben ser un objeto.".into()) };
    let text = |key: &str| map.get(key).and_then(Value::as_str).unwrap_or_default();
    let mut notes = toml::Table::new();
    for (key, value) in map {
        if ["id", "model", "input"].contains(&key.as_str()) {
            continue;
        }
        if !["unit", "title", "sections"].contains(&key.as_str()) {
            return Err(format!("No conozco el campo «{key}». Los campos son: id, model, input, unit, title, sections."));
        }
        if let Some(v) = to_toml(value) {
            notes.insert(key.clone(), v);
        }
    }
    let id = text("id");
    let path = moodle_craft_infrastructure::write_notes_proposal(course, id, text("model"), text("input"), &notes, &today()).map_err(|e| e.0)?;
    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    Ok(format!("Apuntes «{id}» creados ({name}); quedan pendientes de revisión en la ventana. Aún no los ven los alumnos."))
}
