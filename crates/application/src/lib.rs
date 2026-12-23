//! Application layer: use cases over the domain model.

mod course_plan;
mod feedback;
mod proposal;
mod report;
mod sources;
mod update;
mod validate;
mod verify;

pub use proposal::{check_proposal, Proposal};
pub use report::{audit_report, locate, worked_example};
pub use validate::{automatic_share, fmt_g, validate_materials, validate_points, validate_quizzes, validate_traceability};
pub use verify::{all_issues, check_notes, coverage, verify_questions, ABSENT, ORIGINAL};
pub use sources::{compose_accents, fold, normalize, SourceReader, MAX_MATERIAL_BYTES};
pub use update::{asset_name, is_newer, parse_latest, Release};
pub use feedback::{general_feedback, place_label};
pub use course_plan::{plan_course, CoursePlan, CriterionPlan, Exercises, GradedItem, MaterialPlan, QuizPlan, SectionPlan};
