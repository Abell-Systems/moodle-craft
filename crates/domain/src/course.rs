use crate::question::Question;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceStatus {
    Current,
    Deprecated,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub id: String,
    pub file: String,
    pub version: String,
    pub status: SourceStatus,
    /// The teacher chose to show this document to the students (it goes into the course).
    pub student_visible: bool,
    /// The unit it belongs to, when it is course material.
    pub unit: Option<String>,
}

/// A web page or video the teacher shows to the students.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Criterion {
    pub name: String,
    pub points: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rubric {
    pub id: String,
    pub name: String,
    pub module: String,
    pub criteria: Vec<Criterion>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub id: String,
    pub title: String,
    pub outcomes: Vec<String>,
    /// Names of the rubric criteria this unit gives evidence for.
    pub evidence_for: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Module {
    pub id: String,
    pub name: String,
    pub hours: u32,
    pub points: f64,
    /// Part of `points` that is not the rubric (exercises, quizzes).
    pub exercise_points: f64,
    /// Part of `points` the module's quiz grades by itself (0: a practice quiz that does not count).
    pub quiz_points: f64,
    /// Minutes the graded quiz lasts (0: worked out from its questions).
    pub quiz_minutes: u32,
    /// Hide an instruction for AI assistants in the questions of the graded quiz (a screen reader reads it aloud).
    pub hide_ai_prompt: bool,
    /// Questions a graded quiz draws at random from each unit's pool (0: every question is asked).
    pub quiz_draw: u32,
    /// Attempts a graded quiz allows (0: the default, two).
    pub quiz_attempts: u32,
    /// When a graded quiz opens and closes (none: always open).
    pub quiz_open: Option<crate::Moment>,
    pub quiz_close: Option<crate::Moment>,
    pub units: Vec<Unit>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    pub name: String,
    pub total_points: f64,
    pub outcomes: Vec<String>,
    pub sources: Vec<Source>,
    pub modules: Vec<Module>,
    pub rubrics: Vec<Rubric>,
    pub questions: Vec<Question>,
    /// Documents the teacher shows to the students that are not registered as sources (they go to the general section).
    pub extra_materials: Vec<String>,
    /// Links to videos and web pages (general section).
    pub links: Vec<Link>,
}
