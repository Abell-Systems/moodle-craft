//! Application layer: use cases over the domain model.

mod course_plan;

pub use course_plan::{plan_course, CoursePlan, CriterionPlan, Exercises, GradedItem, QuizPlan, SectionPlan};
