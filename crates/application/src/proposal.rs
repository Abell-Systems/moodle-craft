//! A question proposed by someone (or an AI) enters the course only if every check passes.

use moodle_craft_domain::{Course, Question, SpecError};

use crate::sources::SourceReader;
use crate::validate::validate_traceability;
use crate::verify::verify_questions;

/// A question waiting for approval, with where it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    pub id: String,
    pub question: Question,
    pub model: String,
    pub date: String,
    pub input: String,
    /// `proposed`, `approved` or `rejected`.
    pub status: String,
}

/// The question as it would enter `course`, approved by `approver` on `date`; an error says why it cannot.
pub fn check_proposal(
    course: &Course,
    proposal: &Proposal,
    approver: &str,
    date: &str,
    reader: &dyn SourceReader,
) -> Result<Question, SpecError> {
    if proposal.status != "proposed" {
        return Err(SpecError(format!(
            "La propuesta {} ya está en estado «{}», no se puede aprobar.",
            proposal.id, proposal.status
        )));
    }
    let mut question = proposal.question.clone();
    question.approved_by = approver.into();
    question.approval_date = date.into();
    question.model = proposal.model.clone();
    question.proposed_on = proposal.date.clone();
    question.input = proposal.input.clone();
    if course.questions.iter().any(|q| q.n == question.n) {
        return Err(SpecError(format!("Ya existe la pregunta {} en el curso.", question.n)));
    }
    let mut candidate = course.clone();
    candidate.questions.push(question.clone());
    let reference = format!("question:{}", question.n);
    let mut issues = verify_questions(&candidate, reader);
    issues.extend(validate_traceability(&candidate));
    let errors: Vec<String> = issues
        .iter()
        .filter(|i| i.reference == reference && i.level == moodle_craft_domain::Level::Error)
        .map(|i| format!("{} {}", i.code, i.message))
        .collect();
    if !errors.is_empty() {
        return Err(SpecError(format!("La propuesta no pasa las verificaciones: {}", errors.join("; "))));
    }
    Ok(question)
}
