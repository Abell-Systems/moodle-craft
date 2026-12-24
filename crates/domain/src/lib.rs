//! Domain layer: the course model. No I/O.

mod calculated;
mod course;
mod error;
mod issue;
mod moment;
mod notes;
mod question;

pub use calculated::{datasets, evaluate, wildcards};
pub use course::{Course, Criterion, Link, Module, Rubric, Source, SourceStatus, Unit};
pub use error::SpecError;
pub use issue::{Issue, Level};
pub use moment::Moment;
pub use notes::{Notes, NotesSection};
pub use question::{BodyFields, Check, Correct, Question, QuestionBody, Variable};

#[cfg(test)]
mod tests {
    #[test]
    fn should_expose_crate_name_when_built() {
        assert_eq!(env!("CARGO_PKG_NAME"), "moodle-craft-domain");
    }
}
