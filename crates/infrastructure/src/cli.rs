//! The `craft` command line: validate, bank, report, mbz, approve, new-question.
//! `run` returns what to print instead of printing, so tests can read it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use moodle_craft_application::{all_issues, audit_report, coverage, plan_course};
use moodle_craft_domain::{Course, Level, SpecError};

use crate::{approve, bank_xml, load_course, new_question, write_mbz_in, FileSources};

/// What a command did: the exit code and the two output streams.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

const USAGE: &str = "uso: craft validate|bank|report|mbz|approve|new-question CURSO.toml [opciones]\n\
  validate CURSO.toml\n  bank CURSO.toml --out ARCHIVO.xml\n  report CURSO.toml --out ARCHIVO.md\n  mbz CURSO.toml --out ARCHIVO.mbz\n\
  approve CURSO.toml PROPUESTA.toml --by NOMBRE [--date AAAA-MM-DD]\n  new-question CURSO.toml --id ID --out CARPETA\n";

fn usage(message: &str) -> Outcome {
    Outcome { code: 2, stdout: String::new(), stderr: format!("{message}\n{USAGE}") }
}

fn ok(stdout: String) -> Outcome {
    Outcome { code: 0, stdout, stderr: String::new() }
}

fn fail(e: &SpecError) -> Outcome {
    Outcome { code: 1, stdout: String::new(), stderr: format!("ERROR: {e}\n") }
}

fn write(path: &Path, text: &str) -> Result<(), SpecError> {
    std::fs::write(path, text).map_err(|e| SpecError(format!("No se puede escribir {}: {e}", path.display())))
}

fn validate(course: &Course, base: &Path) -> Outcome {
    let issues = all_issues(course, &FileSources { base: base.into() });
    let mut out = String::new();
    for i in &issues {
        out += &format!("{} {} ({}): {}\n", i.level.word().to_uppercase(), i.code, i.reference, i.message);
    }
    let errors = issues.iter().filter(|i| i.level == Level::Error).count();
    out += &format!("{errors} error(es), {} aviso(s).\n", issues.len() - errors);
    Outcome { code: i32::from(errors > 0), stdout: out, stderr: String::new() }
}

/// Run one command. `args` are the words after the program name; `today` is `AAAA-MM-DD`.
pub fn run(args: &[String], today: &str) -> Outcome {
    let Some((command, rest)) = args.split_first() else { return usage("Falta el comando.") };
    if !["validate", "bank", "report", "mbz", "approve", "new-question"].contains(&command.as_str()) {
        return usage(&format!("Comando desconocido: {command}."));
    }
    let mut positional: Vec<&String> = Vec::new();
    let mut flags: BTreeMap<&str, &String> = BTreeMap::new();
    let mut it = rest.iter();
    while let Some(word) = it.next() {
        if let Some(name) = word.strip_prefix("--") {
            match it.next() {
                Some(value) => flags.insert(name, value),
                None => return usage(&format!("Falta el valor de --{name}.")),
            };
        } else {
            positional.push(word);
        }
    }
    let wanted = if command == "approve" { 2 } else { 1 };
    if positional.len() != wanted {
        return usage("Número de argumentos incorrecto.");
    }
    let allowed: &[&str] = match command.as_str() {
        "validate" => &[],
        "approve" => &["by", "date"],
        "new-question" => &["id", "out"],
        _ => &["out"],
    };
    if let Some(bad) = flags.keys().find(|k| !allowed.contains(k)) {
        return usage(&format!("Opción desconocida: --{bad}."));
    }
    let need = |name: &str| flags.get(name).map(|v| (*v).clone());
    let course_path = PathBuf::from(positional[0]);
    let base = course_path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")).to_path_buf();
    let result = (|| -> Result<Outcome, Outcome> {
        let missing = |name: &str| usage(&format!("Falta --{name}."));
        let course = load_course(&course_path).map_err(|e| fail(&e))?;
        let sources = FileSources { base: base.clone() };
        let done = |r: Result<(), SpecError>| r.map(|()| ok(String::new())).map_err(|e| fail(&e));
        match command.as_str() {
            "validate" => Ok(validate(&course, &base)),
            "bank" => {
                let out = need("out").ok_or_else(|| missing("out"))?;
                done(write(Path::new(&out), &bank_xml(&course.questions, &course.name)))
            }
            "report" => {
                let out = need("out").ok_or_else(|| missing("out"))?;
                let issues = all_issues(&course, &sources);
                done(write(Path::new(&out), &audit_report(&course, &issues, &coverage(&course, &sources), &sources)))
            }
            "mbz" => {
                let out = need("out").ok_or_else(|| missing("out"))?;
                done(write_mbz_in(&plan_course(&course), &base, Path::new(&out)).map_err(|e| SpecError(e.to_string())))
            }
            "approve" => {
                let by = need("by").ok_or_else(|| missing("by"))?;
                let date = need("date").unwrap_or_else(|| today.to_string());
                approve(&course_path, Path::new(positional[1]), &by, &date).map_err(|e| fail(&e))?;
                Ok(ok("Pregunta añadida al curso.\n".into()))
            }
            _ => {
                let id = need("id").ok_or_else(|| missing("id"))?;
                let out = need("out").ok_or_else(|| missing("out"))?;
                let target = new_question(&course_path, Path::new(&out), &id, today).map_err(|e| fail(&e))?;
                Ok(ok(format!("Plantilla creada en {}\n", target.display())))
            }
        }
    })();
    result.unwrap_or_else(|o| o)
}
