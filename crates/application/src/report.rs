//! The audit report a person reads before approving the course. Markdown, in Spanish.

use moodle_craft_domain::{datasets, evaluate, Course, Issue, Level, Question, QuestionBody};

use crate::feedback::place_label;
use crate::sources::{compose_accents, SourceReader};
use crate::validate::{fmt_g, fmt_sig};
use crate::verify::{ABSENT, ORIGINAL};

/// Each readable source: its id, its places and the note its reader attaches to quotes from it.
type Sources = Vec<(String, Vec<(String, String)>, Option<String>)>;

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

fn same(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// Length in bytes of the match of `words` (case-insensitive, joined by whitespace, `*` or `_`) at the start of `text`.
fn match_at(text: &[(usize, char)], words: &[Vec<char>]) -> Option<usize> {
    let mut i = 0;
    for (w, word) in words.iter().enumerate() {
        if w > 0 {
            let start = i;
            while i < text.len() && (text[i].1.is_whitespace() || text[i].1 == '*' || text[i].1 == '_') {
                i += 1;
            }
            if i == start {
                return None;
            }
        }
        for c in word {
            if i >= text.len() || !same(text[i].1, *c) {
                return None;
            }
            i += 1;
        }
    }
    Some(i)
}

/// Bold the fragment in the article, matching it the way the check does (case, spaces, bold markers); first match only.
fn highlight(article: &str, fragment: &str) -> String {
    let fragment = compose_accents(fragment).replace(['*', '_'], "");
    let words: Vec<Vec<char>> = fragment.split_whitespace().map(|w| w.chars().collect()).collect();
    let article = compose_accents(article);
    if words.is_empty() {
        return article;
    }
    let chars: Vec<(usize, char)> = article.char_indices().collect();
    for start in 0..chars.len() {
        if let Some(len) = match_at(&chars[start..], &words) {
            let from = chars[start].0;
            let to = chars.get(start + len).map_or(article.len(), |c| c.0);
            let shown = article[from..to].replace(['*', '_'], "");
            return format!("{}**{}**{}", &article[..from], shown, &article[to..]);
        }
    }
    article
}

fn question_lines(q: &Question, sources: &Sources) -> Vec<String> {
    let mut origin = q.origin.clone();
    if !q.approved_by.is_empty() {
        origin += &format!(" (aprobada por {}, {})", q.approved_by, q.approval_date);
    }
    let mut lines = vec![format!("### Pregunta {} ({})", q.n, q.kind), String::new(), q.prompt.clone(), String::new(), format!("- Origen: {origin}")];
    match &q.body {
        QuestionBody::MultipleChoice { options, correct } => {
            let items: Vec<String> = options
                .iter()
                .enumerate()
                .map(|(i, o)| {
                    let mark = if i + 1 == *correct { "**" } else { "" };
                    format!("{mark}{}) {o}{mark}", i + 1)
                })
                .collect();
            lines.push(format!("- Opciones: {}  (correcta en negrita)", items.join(" · ")));
        }
        QuestionBody::TrueFalse { correct } => {
            lines.push(format!("- Correcta: {}", if *correct { "verdadero" } else { "falso" }));
        }
        QuestionBody::Calculated { formula, variables, decimals, tolerance, .. } => {
            let values = datasets(variables, *decimals, 1, q.n).remove(0);
            let ranges: Vec<String> =
                variables.iter().map(|v| format!("{} entre {} y {}", v.name, fmt_g(v.min), fmt_g(v.max))).collect();
            lines.push(format!("- Fórmula: `{formula}`; variables: {}", ranges.join(", ")));
            let given: Vec<String> = variables.iter().map(|v| format!("{} = {}", v.name, fmt_g(values[&v.name]))).collect();
            let result = evaluate(formula, &values).map_or_else(|e| e, |x| fmt_sig(x, 4));
            let tol = if *tolerance != 0.0 { format!(" (tolerancia ±{} en términos relativos)", fmt_g(*tolerance)) } else { String::new() };
            lines.push(format!("- Ejemplo con {}: {result}{tol}", given.join(", ")));
        }
        QuestionBody::Numerical { value, tolerance } => {
            let tol = if *tolerance != 0.0 { format!(" (tolerancia ±{})", fmt_g(*tolerance)) } else { String::new() };
            lines.push(format!("- Valor correcto: {}{tol}", fmt_g(*value)));
        }
        _ => {}
    }
    if !q.model.is_empty() {
        lines.push(format!("- Redactada por: {}, {}. Entrada: {}", q.model, q.proposed_on, q.input));
    }
    lines.push(format!("- Unidad: {} · Criterio: {}", q.unit, q.criterion));
    for c in &q.checks {
        lines.push(format!(
            "- Cita (existe en la fuente; que respalde la respuesta lo juzga una persona): `{}#{}#{}`",
            c.source, c.place, c.fragment
        ));
        let source = sources.iter().find(|(id, _, _)| *id == c.source);
        let text = source.and_then(|(_, p, _)| p.iter().find(|(k, _)| *k == c.place));
        if let (true, Some((_, text))) = (c.source != ABSENT, text) {
            lines.push(String::new());
            lines.push(format!("  > {} de {}:", capitalize(&place_label(&c.place)), c.source));
            lines.extend(highlight(text, &c.fragment).split('\n').map(|p| format!("  > {p}")));
            if let Some((_, _, Some(note))) = source {
                lines.push(format!("  > Nota: {note}"));
            }
        }
    }
    if q.checks.is_empty() && q.kind == ORIGINAL {
        lines.push("- Fuente: ninguna (pregunta original del autor; la respuesta la revisa una persona, no una cita)".into());
    }
    lines.push(format!("- Respuesta esperada: {}", q.answer));
    lines.push(String::new());
    lines
}

/// The report: findings (errors first), every question with its origin and cited passage, places nobody asks about, a summary.
pub fn audit_report(course: &Course, issues: &[Issue], coverage: &[(String, Vec<String>)], reader: &dyn SourceReader) -> String {
    let sources: Sources = course.sources.iter().filter_map(|s| reader.read(&s.file).ok().map(|p| (s.id.clone(), p, reader.note(&s.file)))).collect();
    let mut ordered: Vec<&Issue> = issues.iter().collect();
    ordered.sort_by_key(|i| i.level != Level::Error); // stable: errors first
    let mut lines = vec![format!("# Informe de auditoría: {}", course.name), String::new(), "## Incidencias".into(), String::new()];
    if ordered.is_empty() {
        lines.push("Ninguna.".into());
    }
    lines.extend(ordered.iter().map(|i| format!("- **{}** {} ({}): {}", i.level.word(), i.code, i.reference, i.message)));
    lines.extend([String::new(), "## Preguntas".into(), String::new()]);
    for q in &course.questions {
        lines.extend(question_lines(q, &sources));
    }
    lines.extend(["## Apartados sin preguntas".to_string(), String::new()]);
    let uncovered: Vec<String> = coverage
        .iter()
        .filter(|(_, places)| !places.is_empty())
        .map(|(id, places)| format!("- {id}: {}", places.iter().map(|p| place_label(p)).collect::<Vec<_>>().join(", ")))
        .collect();
    if uncovered.is_empty() {
        lines.push("Ninguno.".into());
    }
    lines.extend(uncovered);
    let errors = issues.iter().filter(|i| i.level == Level::Error).count();
    let unsourced = course.questions.iter().filter(|q| q.checks.is_empty()).count();
    let tail = if unsourced > 0 { format!(", {unsourced} sin fuente.") } else { ".".into() };
    lines.push(String::new());
    lines.push(format!(
        "**Resumen:** {errors} error(es), {} aviso(s), {} pregunta(s){tail}",
        issues.len() - errors,
        course.questions.len()
    ));
    lines.join("\n") + "\n"
}
