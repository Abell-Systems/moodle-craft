//! Application layer: use cases over the domain model.

mod course_plan;
mod feedback;
mod sources;

pub use sources::{normalize, SourceReader};
pub use feedback::{general_feedback, place_label};
pub use course_plan::{plan_course, CoursePlan, CriterionPlan, Exercises, GradedItem, QuizPlan, SectionPlan};
