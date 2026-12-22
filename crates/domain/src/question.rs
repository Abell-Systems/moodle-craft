use std::collections::BTreeSet;

use crate::calculated::{datasets, evaluate, wildcards};
use crate::error::SpecError;

#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    pub source: String,
    /// Where in the source: `12` article, `p3` page, `s5` slide.
    pub place: String,
    pub fragment: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Variable {
    pub name: String,
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum QuestionBody {
    Essay,
    ShortAnswer { accept: Vec<String> },
    /// `correct` counts from 1.
    MultipleChoice { options: Vec<String>, correct: usize },
    TrueFalse { correct: bool },
    Numerical { value: f64, tolerance: f64 },
    Calculated { formula: String, variables: Vec<Variable>, decimals: u8, items: u32, tolerance: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub n: u32,
    pub prompt: String,
    pub kind: String,
    pub answer: String,
    pub unit: String,
    pub criterion: String,
    pub checks: Vec<Check>,
    pub origin: String,
    pub approved_by: String,
    pub approval_date: String,
    pub model: String,
    pub proposed_on: String,
    pub input: String,
    pub body: QuestionBody,
}

/// The value of `correct` as written in the course file.
#[derive(Debug, Clone, PartialEq)]
pub enum Correct {
    Number(i64),
    Bool(bool),
    /// Anything else (a float, a text): always an error, kept to report it.
    Invalid,
}

/// The raw, still unchecked fields that decide the body of a question.
#[derive(Debug, Clone, Default)]
pub struct BodyFields {
    pub n: u32,
    pub prompt: String,
    pub kind: String,
    pub accept: Vec<String>,
    pub options: Vec<String>,
    pub correct: Option<Correct>,
    pub value: Option<f64>,
    pub tolerance: f64,
    pub formula: String,
    pub variables: Vec<Variable>,
    pub decimals: i64,
    pub items: i64,
}

const TYPES: [&str; 6] = ["essay", "shortanswer", "multichoice", "truefalse", "numerical", "calculated"];

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

impl QuestionBody {
    /// Validate the fields of question `where_` (for example `la pregunta 3`) and build its body.
    pub fn from_fields(f: BodyFields, where_: &str) -> Result<QuestionBody, SpecError> {
        let err = |m: String| Err(SpecError(m));
        if !f.kind.is_empty() && !TYPES.contains(&f.kind.as_str()) {
            return err(format!("El tipo «{}» de {where_} no existe. Tipos: {}.", f.kind, TYPES.join(", ")));
        }
        if f.tolerance < 0.0 {
            return err(format!("En {where_}, `tolerance` no puede ser negativa."));
        }
        let kind = match f.kind.as_str() {
            "" if f.accept.is_empty() => "essay",
            "" => "shortanswer",
            other => other,
        };
        match kind {
            "essay" => Ok(QuestionBody::Essay),
            "shortanswer" if f.accept.is_empty() => {
                err(format!("{} es de respuesta corta y necesita `accept`.", capitalize(where_)))
            }
            "shortanswer" => Ok(QuestionBody::ShortAnswer { accept: f.accept }),
            "multichoice" => {
                if f.options.len() < 2 {
                    return err(format!("{} es de opción múltiple y necesita al menos dos `options`.", capitalize(where_)));
                }
                match f.correct {
                    Some(Correct::Number(n)) if (1..=f.options.len() as i64).contains(&n) => {
                        Ok(QuestionBody::MultipleChoice { correct: n as usize, options: f.options })
                    }
                    _ => err(format!(
                        "En {where_}, `correct` debe ser el número (desde 1) de la opción correcta, entre 1 y {}.",
                        f.options.len()
                    )),
                }
            }
            "truefalse" => match f.correct {
                Some(Correct::Bool(correct)) => Ok(QuestionBody::TrueFalse { correct }),
                _ => err(format!("En {where_}, `correct` debe ser true o false.")),
            },
            "numerical" => match f.value {
                Some(value) => Ok(QuestionBody::Numerical { value, tolerance: f.tolerance }),
                None => err(format!("{} es numérica y necesita `value` (un número).", capitalize(where_))),
            },
            _ => {
                if f.formula.is_empty() || f.variables.is_empty() {
                    return err(format!("{} es calculada y necesita `formula` y `variables`.", capitalize(where_)));
                }
                if f.variables.iter().any(|v| v.min > v.max) {
                    return err(format!("En {where_}, el mínimo de una variable no puede ser mayor que el máximo."));
                }
                if !(0..=6).contains(&f.decimals) || !(1..=100).contains(&f.items) {
                    return err(format!("En {where_}, `decimals` va de 0 a 6 e `items` de 1 a 100."));
                }
                let declared: BTreeSet<String> = f.variables.iter().map(|v| v.name.clone()).collect();
                let in_prompt = wildcards(&f.prompt);
                let used: BTreeSet<String> = wildcards(&f.formula).union(&in_prompt).cloned().collect();
                let undeclared: Vec<&String> = used.difference(&declared).collect();
                if !undeclared.is_empty() {
                    let names: Vec<&str> = undeclared.iter().map(|s| s.as_str()).collect();
                    return err(format!("En {where_}, se usan {{{}}} sin declararlas en `variables`.", names.join(", ")));
                }
                let unused: Vec<&String> = declared.difference(&in_prompt).collect();
                if !unused.is_empty() {
                    let names: Vec<&str> = unused.iter().map(|s| s.as_str()).collect();
                    return err(format!("En {where_}, el enunciado no usa todas las variables: faltan {{{}}}.", names.join(", ")));
                }
                for values in datasets(&f.variables, f.decimals as u8, f.items as u32, f.n) {
                    if let Err(e) = evaluate(&f.formula, &values) {
                        return err(format!("En {where_}, {e}."));
                    }
                }
                Ok(QuestionBody::Calculated {
                    formula: f.formula,
                    variables: f.variables,
                    decimals: f.decimals as u8,
                    items: f.items as u32,
                    tolerance: f.tolerance,
                })
            }
        }
    }
}
