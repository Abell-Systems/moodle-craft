//! Proposal files: read them, write approved questions into `course.toml`, and the template for a new one.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use moodle_craft_application::{check_proposal, Proposal};
use moodle_craft_domain::{Course, Question, QuestionBody, SpecError};

use crate::course_toml::{load_course, parse_course, parse_question};
use crate::sources::FileSources;

/// A TOML basic string: quotes, backslashes and every control character escaped (TOML forbids DEL raw).
fn toml_str(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                let _ = write!(out, "\\u{:04X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn toml_list(items: &[String]) -> String {
    format!("[{}]", items.iter().map(|i| toml_str(i)).collect::<Vec<_>>().join(", "))
}

/// A number as TOML writes a float: always with a fraction or an exponent.
fn toml_float(x: f64) -> String {
    format!("{x:?}")
}

/// The `[[questions]]` block of `q`, starting with a blank line, ready to append to `course.toml`.
pub fn question_toml(q: &Question) -> String {
    let checks: Vec<String> = q.checks.iter().map(|c| format!("{}#{}#{}", c.source, c.place, c.fragment)).collect();
    let mut s = format!(
        "\n[[questions]]\nn = {}\nprompt = {}\nkind = {}\nanswer = {}\nunit = {}\ncriterion = {}\nchecks = {}\norigin = {}\n\
         approved_by = {}\napproval_date = {}\nmodel = {}\nproposed_on = {}\ninput = {}\n",
        q.n,
        toml_str(&q.prompt),
        toml_str(&q.kind),
        toml_str(&q.answer),
        toml_str(&q.unit),
        toml_str(&q.criterion),
        toml_list(&checks),
        toml_str(&q.origin),
        toml_str(&q.approved_by),
        toml_str(&q.approval_date),
        toml_str(&q.model),
        toml_str(&q.proposed_on),
        toml_str(&q.input),
    );
    match &q.body {
        QuestionBody::Essay => s.push_str("type = \"essay\"\n"),
        QuestionBody::ShortAnswer { accept } => {
            let _ = write!(s, "type = \"shortanswer\"\naccept = {}\n", toml_list(accept));
        }
        QuestionBody::MultipleChoice { options, correct } => {
            let _ = write!(s, "type = \"multichoice\"\noptions = {}\ncorrect = {correct}\n", toml_list(options));
        }
        QuestionBody::TrueFalse { correct } => {
            let _ = write!(s, "type = \"truefalse\"\ncorrect = {correct}\n");
        }
        QuestionBody::Numerical { value, tolerance } => {
            let _ = write!(s, "type = \"numerical\"\nvalue = {}\n", toml_float(*value));
            if *tolerance != 0.0 {
                let _ = writeln!(s, "tolerance = {}", toml_float(*tolerance));
            }
        }
        QuestionBody::Calculated { formula, variables, decimals, items, tolerance } => {
            let vars: Vec<String> = variables
                .iter()
                .map(|v| format!("{} = [{}, {}]", toml_str(&v.name), toml_float(v.min), toml_float(v.max)))
                .collect();
            let _ = write!(
                s,
                "type = \"calculated\"\nformula = {}\nvariables = {{ {} }}\ndecimals = {decimals}\nitems = {items}\n",
                toml_str(formula),
                vars.join(", ")
            );
            if *tolerance != 0.0 {
                let _ = writeln!(s, "tolerance = {}", toml_float(*tolerance));
            }
        }
    }
    s
}

pub fn load_proposal(path: &Path) -> Result<Proposal, SpecError> {
    let text = std::fs::read_to_string(path).map_err(|e| SpecError(format!("No se puede leer la propuesta {}: {e}", path.display())))?;
    parse_proposal(&text, path)
}

fn parse_proposal(text: &str, path: &Path) -> Result<Proposal, SpecError> {
    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let mut raw: toml::Table =
        text.parse().map_err(|e| SpecError(format!("No se puede leer la propuesta {}: {e}", path.display())))?;
    let field = |raw: &toml::Table, key: &str| -> Result<String, SpecError> {
        match raw.get(key) {
            Some(toml::Value::String(s)) => Ok(s.clone()),
            _ => Err(SpecError(format!("Falta la clave «{key}» de la propuesta {name}."))),
        }
    };
    let id = field(&raw, "id")?;
    let (model, date, input, status) = (field(&raw, "model")?, field(&raw, "date")?, field(&raw, "input")?, field(&raw, "status")?);
    let Some(toml::Value::Table(question)) = raw.get_mut("question") else {
        return Err(SpecError(format!("Falta la clave «question» de la propuesta {name}.")));
    };
    question.insert("origin".into(), toml::Value::String(format!("proposal:{id}")));
    let question = parse_question(question)?;
    Ok(Proposal { id, question, model, date, input, status })
}

/// The highest question number used by the course and by every proposal file in `proposals_dir`.
fn highest_question_number(course: &Course, proposals_dir: &Path) -> u32 {
    let in_files = std::fs::read_dir(proposals_dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .filter_map(|p| load_proposal(&p).ok())
        .map(|p| p.question.n);
    course.questions.iter().map(|q| q.n).chain(in_files).max().unwrap_or(0)
}

/// Write a new pending proposal `proposals/<id>.toml` next to the course, but only if the question would pass every check
/// of `approve` (the approver is not known yet). The number `n` is assigned here. Nothing is written on failure,
/// and an existing proposal is never overwritten.
pub fn write_proposal(course_path: &Path, id: &str, model: &str, input: &str, question: &toml::Table, today: &str) -> Result<PathBuf, SpecError> {
    let plain = !id.is_empty()
        && id.len() <= 64
        && id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !plain {
        return Err(SpecError(format!("El identificador «{id}» solo puede llevar minúsculas sin acentos, números y «-» (máximo 64).")));
    }
    if model.trim().is_empty() || input.trim().is_empty() {
        return Err(SpecError("Indica qué modelo escribió la pregunta («model») y de qué partió («input»).".into()));
    }
    let course = load_course(course_path)?;
    let base = course_path.parent().unwrap_or(Path::new("."));
    let folder = base.join("proposals");
    let target = folder.join(format!("{id}.toml"));
    if target.exists() {
        return Err(SpecError(format!("Ya existe una propuesta «{id}». Elige otro identificador.")));
    }
    let mut question = question.clone();
    question.insert("n".into(), toml::Value::Integer(i64::from(highest_question_number(&course, &folder)) + 1));
    let mut file = toml::Table::new();
    for (key, value) in [("id", id), ("model", model), ("date", today), ("input", input), ("status", "proposed")] {
        file.insert(key.into(), toml::Value::String(value.into()));
    }
    file.insert("question".into(), toml::Value::Table(question));
    let text = file.to_string();
    let proposal = parse_proposal(&text, &target)?;
    check_proposal(&course, &proposal, "pendiente", today, &FileSources { base: base.into() })?;
    let io = |e: std::io::Error| SpecError(format!("No se puede escribir {}: {e}", target.display()));
    std::fs::create_dir_all(&folder).map_err(io)?;
    write_atomic(&target, text.as_bytes()).map_err(io)?;
    Ok(target)
}

/// The index of the top-level line `status = "proposed"` (any TOML spelling: single quotes, no spaces, a trailing comment).
pub(crate) fn proposed_status_line(lines: &[String]) -> Option<usize> {
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t.starts_with('[') {
            return None; // past the top-level keys: the status must come before any table
        }
        let Some(value) = t.strip_prefix("status").map(str::trim_start).and_then(|r| r.strip_prefix('=')) else { continue };
        let value = value.trim_start();
        let rest = ["\"proposed\"", "'proposed'"].iter().find_map(|q| value.strip_prefix(q))?;
        let rest = rest.trim();
        return (rest.is_empty() || rest.starts_with('#')).then_some(i);
    }
    None
}

/// Write to a temporary file next to `path` and move it over, so a crash never leaves a half-written file.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let temp = path.with_file_name(name);
    std::fs::write(&temp, bytes)?;
    std::fs::rename(&temp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&temp);
    })
}

/// Add the proposed question to `course.toml` and mark the proposal approved.
/// If the proposal cannot be written, `course.toml` is put back byte for byte.
pub fn approve(course_path: &Path, proposal_path: &Path, approver: &str, date: &str) -> Result<(), SpecError> {
    let course = load_course(course_path)?;
    let proposal = load_proposal(proposal_path)?;
    let base = course_path.parent().unwrap_or(Path::new("."));
    let question = check_proposal(&course, &proposal, approver, date, &FileSources { base: base.into() })?;

    let io = |what: &Path, e: std::io::Error| SpecError(format!("No se puede escribir {}: {e}", what.display()));
    let original = std::fs::read(course_path).map_err(|e| io(course_path, e))?;
    let original_text = String::from_utf8_lossy(&original).into_owned();
    let proposal_text = std::fs::read_to_string(proposal_path).map_err(|e| io(proposal_path, e))?;
    let mut lines: Vec<String> = proposal_text.split('\n').map(str::to_string).collect();
    let marked = proposed_status_line(&lines)
        .ok_or_else(|| SpecError(format!("No encuentro la línea `status = \"proposed\"` en {}.", proposal_path.display())))?;
    lines[marked] = lines[marked].replacen("proposed", "approved", 1);

    let updated = format!("{original_text}{}", question_toml(&question));
    parse_course(&updated, base)?; // never write a course the loader cannot read back

    write_atomic(course_path, updated.as_bytes()).map_err(|e| io(course_path, e))?;
    if let Err(e) = std::fs::write(proposal_path, lines.join("\n")) {
        write_atomic(course_path, &original).map_err(|e2| io(course_path, e2))?;
        return Err(io(proposal_path, e)); // never leave a question approved while its proposal still says "proposed"
    }
    Ok(())
}

/// Mark the proposal rejected; the course is not touched. Only a proposal still waiting can be rejected.
pub fn reject_proposal(proposal_path: &Path) -> Result<(), SpecError> {
    let proposal = load_proposal(proposal_path)?;
    if proposal.status != "proposed" {
        return Err(SpecError(format!(
            "La propuesta {} ya está en estado «{}», no se puede rechazar.",
            proposal.id, proposal.status
        )));
    }
    let io = |e: std::io::Error| SpecError(format!("No se puede escribir {}: {e}", proposal_path.display()));
    let text = std::fs::read_to_string(proposal_path).map_err(io)?;
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let marked = proposed_status_line(&lines)
        .ok_or_else(|| SpecError(format!("No encuentro la línea `status = \"proposed\"` en {}.", proposal_path.display())))?;
    lines[marked] = lines[marked].replacen("proposed", "rejected", 1);
    write_atomic(proposal_path, lines.join("\n").as_bytes()).map_err(io)
}

/// The text of a new proposal for `course`: instructions, the units, criteria and sources to choose from, the next free number.
pub fn proposal_template(course: &Course, id: &str, today: &str) -> String {
    let units: Vec<_> = course.modules.iter().flat_map(|m| &m.units).collect();
    let criteria: Vec<&str> = course.rubrics.iter().flat_map(|r| r.criteria.iter().map(|c| c.name.as_str())).collect();
    let sources: Vec<&str> = course.sources.iter().map(|s| s.id.as_str()).collect();
    let unit_list: Vec<String> = units.iter().map(|u| format!("{} ({})", u.id, u.title)).collect();
    format!(
        "# Propuesta de pregunta. Rellena los textos y deja el resto como está.\n\
         # Unidades: {units}\n\
         # Criterios de la rúbrica: {criteria}\n\
         # Fuentes: {sources}\n\
         # Verificación: \"fuente#lugar#fragmento literal que aparece en ese lugar\" (lugar: 12 = artículo, p3 = página, s5 = diapositiva)\n\
         id = {id}\n\
         model = \"autor\"\n\
         date = {today}\n\
         input = \"Describe de dónde sale la pregunta\"\n\
         status = \"proposed\"\n\
         \n\
         [question]\n\
         n = {n}\n\
         prompt = \"Escribe aquí la pregunta\"\n\
         kind = \"normal\"   # \"original\" si la respuesta no sale de una fuente (por ejemplo, un problema tuyo): entonces no hace falta checks\n\
         answer = \"Escribe aquí la respuesta esperada\"\n\
         unit = {unit}\n\
         criterion = {criterion}\n\
         checks = [\"fuente#artículo#fragmento\"]\n\
         # Opcional: textos que Moodle corrige solo, con * como comodín. Sin esto, la corrige una persona.\n\
         # accept = [\"*15*\", \"*quince*\"]\n",
        units = unit_list.join(", "),
        criteria = criteria.join(", "),
        sources = sources.join(", "),
        id = toml_str(id),
        today = toml_str(today),
        n = course.questions.iter().map(|q| q.n).max().unwrap_or(0) + 1,
        unit = toml_str(units.first().map_or("", |u| u.id.as_str())),
        criterion = toml_str(criteria.first().copied().unwrap_or("")),
    )
}

/// Write a new proposal template to `out_dir/<id>.toml`; an existing file is never overwritten.
pub fn new_question(course_path: &Path, out_dir: &Path, id: &str, today: &str) -> Result<PathBuf, SpecError> {
    let plain = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !plain {
        return Err(SpecError(format!("El identificador «{id}» solo puede llevar letras, números, «-» y «_».")));
    }
    let course = load_course(course_path)?;
    std::fs::create_dir_all(out_dir).map_err(|e| SpecError(format!("No se puede crear {}: {e}", out_dir.display())))?;
    let target = out_dir.join(format!("{id}.toml"));
    if target.exists() {
        return Err(SpecError(format!("Ya existe {}.", target.display())));
    }
    std::fs::write(&target, proposal_template(&course, id, today))
        .map_err(|e| SpecError(format!("No se puede escribir {}: {e}", target.display())))?;
    Ok(target)
}
