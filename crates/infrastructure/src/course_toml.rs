//! Reads `course.toml` into the domain model. Error messages are Spanish and match the Python tool.

use std::collections::HashSet;
use std::path::Path;

use moodle_craft_domain::{
    BodyFields, Check, Correct, Course, Criterion, Module, Question, QuestionBody, Rubric, Source, SourceStatus,
    Moment, SpecError, Unit, Variable,
};
use toml::{Table, Value};

fn fail<T>(message: String) -> Result<T, SpecError> {
    Err(SpecError(message))
}

fn require<'a>(table: &'a Table, key: &str, where_: &str) -> Result<&'a Value, SpecError> {
    table.get(key).ok_or_else(|| SpecError(format!("Falta la clave «{key}» en {where_}.")))
}

fn text(table: &Table, key: &str, where_: &str) -> Result<String, SpecError> {
    match require(table, key, where_)? {
        Value::String(s) => Ok(s.clone()),
        _ => fail(format!("La clave «{key}» de {where_} debe ser un texto.")),
    }
}

fn optional_text(table: &Table, key: &str, where_: &str) -> Result<String, SpecError> {
    if table.contains_key(key) { text(table, key, where_) } else { Ok(String::new()) }
}

fn number_of(value: &Value) -> Option<f64> {
    match value {
        Value::Integer(i) => Some(*i as f64),
        Value::Float(f) if f.is_finite() => Some(*f),
        _ => None,
    }
}

fn number(table: &Table, key: &str, where_: &str) -> Result<f64, SpecError> {
    number_of(require(table, key, where_)?)
        .map_or_else(|| fail(format!("La clave «{key}» de {where_} debe ser un número.")), Ok)
}

/// A whole number inside `min..=max`; a float is accepted only when it has no fractional part.
fn whole(table: &Table, key: &str, default: i64, min: i64, max: i64, where_: &str) -> Result<i64, SpecError> {
    if !table.contains_key(key) {
        return Ok(default);
    }
    let n = number(table, key, where_)?;
    if n.fract() != 0.0 || n < min as f64 || n > max as f64 {
        return fail(format!("La clave «{key}» de {where_} debe ser un número entero entre {min} y {max}."));
    }
    Ok(n as i64)
}

fn optional_flag(table: &Table, key: &str, where_: &str) -> Result<bool, SpecError> {
    match table.get(key) {
        None => Ok(false),
        Some(Value::Boolean(b)) => Ok(*b),
        Some(_) => fail(format!("La clave «{key}» de {where_} debe ser true o false.")),
    }
}

/// A date, a time and a UTC offset (`2027-01-20T09:00:00+01:00`): without an offset the exam could be an hour off.
fn optional_moment(table: &Table, key: &str, where_: &str) -> Result<Option<Moment>, SpecError> {
    use toml::value::Offset;
    let Some(value) = table.get(key) else { return Ok(None) };
    let message = format!("La clave «{key}» de {where_} debe ser una fecha y hora con desfase horario, por ejemplo 2027-01-20T09:00:00+01:00.");
    // A draft written by the AI carries the date as text.
    let dt = match value {
        Value::Datetime(dt) => *dt,
        Value::String(text) => match text.parse::<toml::value::Datetime>() {
            Ok(dt) => dt,
            Err(_) => return fail(message),
        },
        _ => return fail(message),
    };
    let (Some(date), Some(time), Some(offset)) = (dt.date, dt.time, dt.offset) else { return fail(message) };
    let minutes = match offset {
        Offset::Z => 0,
        Offset::Custom { minutes } => i32::from(minutes),
    };
    Ok(Some(Moment::from_local((date.year.into(), date.month.into(), date.day.into()), (time.hour.into(), time.minute.into(), time.second.into()), minutes)))
}

fn optional_number(table: &Table, key: &str, default: f64, where_: &str) -> Result<f64, SpecError> {
    if table.contains_key(key) { number(table, key, where_) } else { Ok(default) }
}

fn texts(table: &Table, key: &str, where_: &str) -> Result<Vec<String>, SpecError> {
    match table.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                Value::String(s) => Ok(s.clone()),
                _ => fail(format!("La lista «{key}» de {where_} solo puede contener textos.")),
            })
            .collect(),
        Some(_) => fail(format!("La clave «{key}» de {where_} debe ser una lista.")),
    }
}

fn tables<'a>(table: &'a Table, key: &str) -> Result<Vec<&'a Table>, SpecError> {
    match table.get(key) {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| v.as_table().ok_or_else(|| SpecError(format!("Cada elemento de «{key}» debe ser una tabla."))))
            .collect(),
        Some(_) => fail(format!("La clave «{key}» debe ser una lista de tablas.")),
    }
}

pub(crate) fn parse_check(raw: &str, where_: &str) -> Result<Check, SpecError> {
    let parts: Vec<&str> = raw.splitn(3, '#').collect();
    if parts.len() != 3 {
        return fail(format!("La verificación «{raw}» de {where_} no tiene el formato fuente#artículo#fragmento."));
    }
    Ok(Check { source: parts[0].into(), place: parts[1].into(), fragment: parts[2].into() })
}

fn parse_variables(raw: Option<&Value>, where_: &str) -> Result<Vec<Variable>, SpecError> {
    let Some(raw) = raw else { return Ok(Vec::new()) };
    let Some(table) = raw.as_table() else {
        return fail(format!("En {where_}, `variables` debe ser una tabla con una variable por línea."));
    };
    table
        .iter()
        .map(|(name, bounds)| {
            let pair = bounds.as_array().filter(|a| a.len() == 2).map(|a| (number_of(&a[0]), number_of(&a[1])));
            match pair {
                Some((Some(min), Some(max))) => Ok(Variable { name: name.clone(), min, max }),
                _ => fail(format!("En {where_}, la variable «{name}» debe escribirse como {name} = [mínimo, máximo].")),
            }
        })
        .collect()
}

fn parse_correct(raw: Option<&Value>) -> Option<Correct> {
    raw.map(|v| match v {
        Value::Integer(i) => Correct::Number(*i),
        Value::Boolean(b) => Correct::Bool(*b),
        _ => Correct::Invalid,
    })
}

pub fn parse_question(raw: &Table) -> Result<Question, SpecError> {
    require(raw, "n", "una pregunta")?;
    let n = whole(raw, "n", 0, 0, u32::MAX as i64, "una pregunta")? as u32;
    let where_ = format!("la pregunta {n}");
    let checks = texts(raw, "checks", &where_)?.iter().map(|c| parse_check(c, &where_)).collect::<Result<_, _>>()?;
    let kind = text(raw, "kind", &where_)?;
    let body = QuestionBody::from_fields(
        BodyFields {
            n,
            prompt: text(raw, "prompt", &where_)?,
            kind: optional_text(raw, "type", &where_)?,
            accept: texts(raw, "accept", &where_)?,
            options: texts(raw, "options", &where_)?,
            correct: parse_correct(raw.get("correct")),
            value: if raw.contains_key("value") { Some(number(raw, "value", &where_)?) } else { None },
            tolerance: optional_number(raw, "tolerance", 0.0, &where_)?,
            formula: optional_text(raw, "formula", &where_)?,
            variables: parse_variables(raw.get("variables"), &where_)?,
            decimals: whole(raw, "decimals", 1, i64::MIN / 2, i64::MAX / 2, &where_)?,
            items: whole(raw, "items", 10, i64::MIN / 2, i64::MAX / 2, &where_)?,
        },
        &where_,
    )?;
    Ok(Question {
        n,
        prompt: text(raw, "prompt", &where_)?,
        kind,
        answer: text(raw, "answer", &where_)?,
        unit: text(raw, "unit", &where_)?,
        criterion: text(raw, "criterion", &where_)?,
        checks,
        origin: if raw.contains_key("origin") { text(raw, "origin", &where_)? } else { "author".into() },
        approved_by: optional_text(raw, "approved_by", &where_)?,
        approval_date: optional_text(raw, "approval_date", &where_)?,
        model: optional_text(raw, "model", &where_)?,
        proposed_on: optional_text(raw, "proposed_on", &where_)?,
        input: optional_text(raw, "input", &where_)?,
        body,
    })
}

fn parse_unit(raw: &Table) -> Result<Unit, SpecError> {
    let w = "una unidad";
    Ok(Unit {
        id: text(raw, "id", w)?,
        title: text(raw, "title", w)?,
        outcomes: texts(raw, "outcomes", w)?,
        evidence_for: texts(raw, "evidence_for", w)?,
    })
}

fn parse_module(raw: &Table) -> Result<Module, SpecError> {
    let w = "un módulo";
    Ok(Module {
        id: text(raw, "id", w)?,
        name: text(raw, "name", w)?,
        hours: require(raw, "hours", w).and_then(|_| whole(raw, "hours", 0, 0, u32::MAX as i64, w))? as u32,
        points: number(raw, "points", w)?,
        exercise_points: optional_number(raw, "exercise_points", 0.0, w)?,
        quiz_points: optional_number(raw, "quiz_points", 0.0, w)?,
        quiz_minutes: whole(raw, "quiz_minutes", 0, 0, 1000, w)? as u32,
        hide_ai_prompt: optional_flag(raw, "hide_ai_prompt", w)?,
        quiz_draw: whole(raw, "quiz_draw", 0, 0, 50, w)? as u32,
        quiz_attempts: whole(raw, "quiz_attempts", 0, 0, 5, w)? as u32,
        quiz_open: optional_moment(raw, "quiz_open", w)?,
        quiz_close: optional_moment(raw, "quiz_close", w)?,
        units: tables(raw, "units")?.into_iter().map(parse_unit).collect::<Result<_, _>>()?,
    })
}

fn parse_rubric(raw: &Table) -> Result<Rubric, SpecError> {
    let w = "una rúbrica";
    let criteria = tables(raw, "criteria")?
        .into_iter()
        .map(|c| Ok(Criterion { name: text(c, "name", w)?, points: number(c, "points", w)? }))
        .collect::<Result<_, SpecError>>()?;
    Ok(Rubric { id: text(raw, "id", w)?, name: text(raw, "name", w)?, module: text(raw, "module", w)?, criteria })
}

fn parse_source(raw: &Table, visible: &[String]) -> Result<Source, SpecError> {
    let w = "una fuente";
    let status = match text(raw, "status", w)?.as_str() {
        "current" => SourceStatus::Current,
        "deprecated" => SourceStatus::Deprecated,
        other => return fail(format!("El estado «{other}» de una fuente debe ser current o deprecated.")),
    };
    let file = text(raw, "file", w)?;
    let unit = raw.get("unit").and_then(|u| u.as_str()).map(String::from);
    Ok(Source { id: text(raw, "id", w)?, version: text(raw, "version", w)?, status, student_visible: visible.contains(&file), unit, file })
}

pub fn parse_course(source: &str, base: &Path) -> Result<Course, SpecError> {
    let data: Table = source.parse().map_err(|e: toml::de::Error| SpecError(format!("course.toml no es un TOML válido: {e}.")))?;
    let questions: Vec<Question> = tables(&data, "questions")?.into_iter().map(parse_question).collect::<Result<_, _>>()?;
    let mut seen = HashSet::new();
    for q in &questions {
        if !seen.insert(q.n) {
            return fail(format!("La pregunta {} está duplicada.", q.n));
        }
    }
    let visible = crate::visible_files(base);
    let sources: Vec<Source> = tables(&data, "sources")?.into_iter().map(|s| parse_source(s, &visible)).collect::<Result<_, _>>()?;
    let extra_materials = visible.iter().filter(|f| !sources.iter().any(|s| &s.file == *f) && base.join(f).is_file()).cloned().collect();
    Ok(Course {
        name: text(&data, "name", "el curso")?,
        total_points: number(&data, "total_points", "el curso")?,
        outcomes: texts(&data, "outcomes", "el curso")?,
        sources,
        extra_materials,
        links: crate::read_links(base),
        modules: tables(&data, "modules")?.into_iter().map(parse_module).collect::<Result<_, _>>()?,
        rubrics: tables(&data, "rubrics")?.into_iter().map(parse_rubric).collect::<Result<_, _>>()?,
        questions,
    })
}

pub fn load_course(path: &Path) -> Result<Course, SpecError> {
    let source = std::fs::read_to_string(path).map_err(|e| SpecError(format!("No se puede leer {}: {}.", path.display(), crate::io_reason::io_reason(&e))))?;
    parse_course(&source, path.parent().unwrap_or(Path::new(".")))
}
