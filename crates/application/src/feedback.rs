//! What a student sees after answering: where the answer comes from.

use moodle_craft_domain::Question;

/// How a person calls a place in a source: `12` is art. 12, `p3` page 3, `s5` slide 5, `h3` heading 3 of a Word file.
pub fn place_label(place: &str) -> String {
    let number = |prefix: char| place.strip_prefix(prefix).filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
    if let Some(n) = number('p') {
        format!("pág. {n}")
    } else if let Some(n) = number('s') {
        format!("diapositiva {n}")
    } else if let Some(n) = number('x') {
        format!("hoja {n}")
    } else if place == "m0" {
        "inicio del vídeo".to_string()
    } else if let Some(n) = number('m') {
        format!("minuto {n}")
    } else if place == "h0" {
        "inicio del documento".to_string()
    } else if let Some(n) = number('h') {
        format!("apartado {n}")
    } else {
        format!("art. {place}")
    }
}

/// The general feedback of a question: its sources, or a note that the answer is not in them.
pub fn general_feedback(question: &Question) -> String {
    let mut cites: Vec<String> = Vec::new();
    for check in question.checks.iter().filter(|c| c.place != "-") {
        let cite = format!("{}, {}", check.source, place_label(&check.place));
        if !cites.contains(&cite) {
            cites.push(cite);
        }
    }
    if !cites.is_empty() {
        format!("Fuente: {}", cites.join("; "))
    } else if question.kind == "absent" {
        "Esta información no está en las fuentes.".into()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_name_a_sheet_and_a_minute_of_a_video() {
        assert_eq!(place_label("x2"), "hoja 2");
        assert_eq!(place_label("m12"), "minuto 12");
        assert_eq!(place_label("m0"), "inicio del vídeo");
    }

    use moodle_craft_domain::{Check, QuestionBody};

    fn question(kind: &str, checks: &[(&str, &str)]) -> Question {
        Question {
            n: 1,
            prompt: "p".into(),
            kind: kind.into(),
            answer: "a".into(),
            unit: "1.1".into(),
            criterion: "c".into(),
            checks: checks
                .iter()
                .map(|(s, p)| Check { source: (*s).into(), place: (*p).into(), fragment: "x".into() })
                .collect(),
            origin: "author".into(),
            approved_by: String::new(),
            approval_date: String::new(),
            model: String::new(),
            proposed_on: String::new(),
            input: String::new(),
            body: QuestionBody::Essay,
        }
    }

    #[test]
    fn should_label_h3_as_apartado_3_and_h0_as_the_start_of_the_document() {
        assert_eq!(place_label("h3"), "apartado 3");
        assert_eq!(place_label("h0"), "inicio del documento");
    }

    #[test]
    fn should_label_articles_pages_and_slides() {
        assert_eq!(place_label("12"), "art. 12");
        assert_eq!(place_label("p3"), "pág. 3");
        assert_eq!(place_label("s5"), "diapositiva 5");
    }

    #[test]
    fn should_list_each_source_once_when_checks_repeat() {
        let q = question("normal", &[("policy", "6"), ("convention", "p3"), ("policy", "6")]);
        assert_eq!(general_feedback(&q), "Fuente: policy, art. 6; convention, pág. 3");
    }

    #[test]
    fn should_skip_checks_without_place_when_listing_sources() {
        assert_eq!(general_feedback(&question("normal", &[("policy", "-")])), "");
    }

    #[test]
    fn should_say_not_in_sources_when_question_is_absent() {
        assert_eq!(general_feedback(&question("absent", &[("policy", "-")])), "Esta información no está en las fuentes.");
    }
}
