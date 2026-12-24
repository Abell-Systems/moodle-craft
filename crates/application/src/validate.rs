//! Checks over the course itself: points and traceability. Messages are in Spanish.

use std::collections::BTreeSet;

use moodle_craft_domain::{Course, Issue, Module, Question, QuestionBody};

const POINTS_TOLERANCE: f64 = 0.01;

/// A number as Python's `{:g}` writes it: six significant digits, no trailing zeros (`99`, `0.5`).
pub fn fmt_g(x: f64) -> String {
    fmt_sig(x, 6)
}

/// A number rounded to `digits` significant digits, no trailing zeros (Python's `{:.<digits>g}`, without exponent form).
pub(crate) fn fmt_sig(x: f64, digits: usize) -> String {
    let x = if x == 0.0 { 0.0 } else { x }; // an empty sum is -0.0 in Rust and must not print as "-0"
    format!("{:.*e}", digits - 1, x).parse::<f64>().map_or_else(|_| x.to_string(), |r| r.to_string())
}

fn differs(a: f64, b: f64) -> bool {
    (a - b).abs() >= POINTS_TOLERANCE
}

pub fn validate_points(course: &Course) -> Vec<Issue> {
    let mut issues = Vec::new();
    let modules_total: f64 = course.modules.iter().map(|m| m.points).sum();
    if differs(modules_total, course.total_points) {
        issues.push(Issue::error(
            "P001",
            format!(
                "Los módulos suman {} puntos y el curso declara {}.",
                fmt_g(modules_total),
                fmt_g(course.total_points)
            ),
            "course",
        ));
    }
    // The rubric covers the module points that are not exercises.
    for rubric in &course.rubrics {
        let reference = format!("rubric:{}", rubric.id);
        let Some(module) = course.modules.iter().find(|m| m.id == rubric.module) else {
            issues.push(Issue::error(
                "P002",
                format!("La rúbrica «{}» apunta al módulo «{}», que no existe.", rubric.name, rubric.module),
                reference,
            ));
            continue;
        };
        let expected = module.points - module.exercise_points - module.quiz_points;
        let total: f64 = rubric.criteria.iter().map(|c| c.points).sum();
        if differs(total, expected) {
            issues.push(Issue::error(
                "P002",
                format!(
                    "La rúbrica «{}» suma {} puntos y el módulo «{}» le asigna {} (puntos del módulo menos ejercicios y cuestionario).",
                    rubric.name,
                    fmt_g(total),
                    rubric.module,
                    fmt_g(expected)
                ),
                reference,
            ));
        }
    }
    for module in course.modules.iter().filter(|m| differs(m.exercise_points + m.quiz_points, m.points) && m.exercise_points + m.quiz_points > m.points) {
        issues.push(Issue::error(
            "P004",
            format!("El módulo «{}» tiene {} puntos y entre ejercicios y cuestionario reserva {}.", module.name, fmt_g(module.points), fmt_g(module.exercise_points + module.quiz_points)),
            format!("module:{}", module.id),
        ));
    }
    for module in course.modules.iter().filter(|m| m.quiz_points > 0.0) {
        if !course.questions.iter().any(|q| module.units.iter().any(|u| u.id == q.unit)) {
            issues.push(Issue::error(
                "P003",
                format!("El módulo «{}» reserva {} puntos para el cuestionario, pero no tiene preguntas.", module.name, fmt_g(module.quiz_points)),
                format!("module:{}", module.id),
            ));
        }
    }
    issues
}

/// A document shown to the students whose unit is in no module still goes into the course, in the general section.
pub fn validate_materials(course: &Course) -> Vec<Issue> {
    let mut issues = Vec::new();
    for s in course.sources.iter().filter(|s| s.student_visible) {
        if s.status == moodle_craft_domain::SourceStatus::Deprecated {
            issues.push(Issue::warning(
                "MATERIAL_DEPRECATED",
                format!("El documento «{}» está marcado como derogado y se mostraría a los alumnos.", s.file),
                format!("source:{}", s.id),
            ));
        }
        if let Some(unit) = &s.unit
            && !course.modules.iter().any(|m| m.units.iter().any(|u| &u.id == unit))
        {
            issues.push(Issue::warning(
                "MATERIAL_UNIT_UNKNOWN",
                format!("El documento «{}» se muestra a los alumnos pero su unidad «{unit}» no existe; irá a la sección general.", s.file),
                format!("source:{}", s.id),
            ));
        }
    }
    issues
}

pub fn validate_traceability(course: &Course) -> Vec<Issue> {
    let mut issues = Vec::new();
    let units: Vec<_> = course.modules.iter().flat_map(|m| &m.units).collect();

    let covered: BTreeSet<&str> = units.iter().flat_map(|u| u.outcomes.iter().map(String::as_str)).collect();
    for outcome in &course.outcomes {
        if !covered.contains(outcome.as_str()) {
            issues.push(Issue::error(
                "T001",
                format!("El resultado de aprendizaje «{outcome}» no tiene ninguna unidad."),
                format!("outcome:{outcome}"),
            ));
        }
    }

    let evidenced: BTreeSet<&str> = units.iter().flat_map(|u| u.evidence_for.iter().map(String::as_str)).collect();
    for rubric in &course.rubrics {
        for criterion in &rubric.criteria {
            if !evidenced.contains(criterion.name.as_str()) {
                issues.push(Issue::error(
                    "T002",
                    format!(
                        "El criterio «{}» de la rúbrica «{}» no tiene evidencia en ninguna unidad.",
                        criterion.name, rubric.name
                    ),
                    format!("rubric:{}", rubric.id),
                ));
            }
        }
    }

    let names: Vec<&str> = course.rubrics.iter().flat_map(|r| r.criteria.iter().map(|c| c.name.as_str())).collect();
    let mut reported = BTreeSet::new();
    for name in &names {
        if names.iter().filter(|n| *n == name).count() > 1 && reported.insert(*name) {
            issues.push(Issue::error(
                "T004",
                format!("El criterio «{name}» aparece en más de una rúbrica; los criterios se identifican por nombre y deben ser únicos."),
                "course",
            ));
        }
    }

    for question in &course.questions {
        let reference = format!("question:{}", question.n);
        if !units.iter().any(|u| u.id == question.unit) {
            issues.push(Issue::error(
                "T003",
                format!("La pregunta {} apunta a la unidad «{}», que no existe.", question.n, question.unit),
                reference.clone(),
            ));
        }
        if !names.contains(&question.criterion.as_str()) {
            issues.push(Issue::error(
                "T003",
                format!("La pregunta {} apunta al criterio «{}», que no existe.", question.n, question.criterion),
                reference,
            ));
        }
    }
    issues
}

/// Share of automatic grading below which a quiz that counts for points raises a warning.
const AUTOMATIC_TARGET: f64 = 0.9;

fn quiz_questions<'a>(course: &'a Course, module: &Module) -> Vec<&'a Question> {
    course.questions.iter().filter(|q| module.units.iter().any(|u| u.id == q.unit)).collect()
}

/// (questions Moodle grades by itself, all questions) of a module's quiz. Only essays need a person.
pub fn automatic_share(course: &Course, module: &Module) -> (usize, usize) {
    let questions = quiz_questions(course, module);
    (questions.iter().filter(|q| !matches!(q.body, QuestionBody::Essay)).count(), questions.len())
}

/// A quiz that counts for points should grade itself: warn when too much of it needs the teacher.
pub fn validate_quizzes(course: &Course) -> Vec<Issue> {
    let mut issues = Vec::new();
    for module in course.modules.iter().filter(|m| m.quiz_points > 0.0 && m.quiz_draw > 0) {
        let questions = quiz_questions(course, module);
        let small: Vec<String> = module
            .units
            .iter()
            .filter_map(|u| {
                let pool: Vec<_> = questions.iter().filter(|q| q.unit == u.id).collect();
                let variants = pool.iter().all(|q| matches!(q.body, QuestionBody::Calculated { .. }));
                (!pool.is_empty() && !variants && (pool.len() as u32) < 3 * module.quiz_draw).then(|| format!("«{}» ({})", u.title, pool.len()))
            })
            .collect();
        if !small.is_empty() {
            issues.push(Issue::warning(
                "Q102",
                format!(
                    "El cuestionario del módulo «{}» sortea {} pregunta(s) por unidad, pero estas unidades tienen menos de {} en su banco: {}. Con tan pocas, los alumnos verán casi las mismas preguntas; pida a Claude más preguntas (o preguntas calculadas).",
                    module.name,
                    module.quiz_draw,
                    3 * module.quiz_draw,
                    small.join(", ")
                ),
                format!("module:{}", module.id),
            ));
        }
    }
    for module in course.modules.iter().filter(|m| m.quiz_points > 0.0) {
        let (Some(open), Some(close)) = (module.quiz_open, module.quiz_close) else { continue };
        let reference = format!("module:{}", module.id);
        if close.unix <= open.unix {
            issues.push(Issue::error(
                "Q103",
                format!("El cuestionario del módulo «{}» se cierra ({}) antes de abrirse ({}).", module.name, close.local_text(), open.local_text()),
                reference,
            ));
            continue;
        }
        let questions: Vec<Question> = quiz_questions(course, module).into_iter().cloned().collect();
        let minutes = i64::from(crate::course_plan::quiz_minutes(module, &questions));
        if (close.unix - open.unix) / 60 < minutes {
            issues.push(Issue::warning(
                "Q104",
                format!(
                    "El cuestionario del módulo «{}» está abierto menos tiempo ({} minutos) del que dura ({minutes} minutos): nadie podría terminarlo.",
                    module.name,
                    (close.unix - open.unix) / 60
                ),
                reference,
            ));
        }
    }
    for module in course.modules.iter().filter(|m| m.quiz_points > 0.0) {
        let (auto, total) = automatic_share(course, module);
        if total == 0 || (auto as f64) / (total as f64) >= AUTOMATIC_TARGET {
            continue;
        }
        let manual: Vec<String> = quiz_questions(course, module).iter().filter(|q| matches!(q.body, QuestionBody::Essay)).map(|q| format!("P{}", q.n)).collect();
        issues.push(Issue::warning(
            "Q101",
            format!(
                "El cuestionario del módulo «{}» se corrige solo en {auto} de {total} preguntas; las otras las corregirá usted a mano ({}). Cámbielas por preguntas de opción, numéricas o calculadas.",
                module.name,
                manual.join(", ")
            ),
            format!("module:{}", module.id),
        ));
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::fmt_g;

    #[test]
    fn should_print_an_empty_sum_as_zero_not_minus_zero() {
        let empty: f64 = Vec::<f64>::new().iter().sum();
        assert_eq!(fmt_g(empty), "0");
    }

    #[test]
    fn should_format_numbers_like_python_g() {
        assert_eq!(fmt_g(99.0), "99");
        assert_eq!(fmt_g(0.5), "0.5");
        assert_eq!(fmt_g(54.0), "54");
        assert_eq!(fmt_g(45.004), "45.004");
        assert_eq!(fmt_g(0.1 + 0.2), "0.3");
    }
}
