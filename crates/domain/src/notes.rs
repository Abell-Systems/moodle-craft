//! Lecture notes drafted by an AI for one unit: every section cites the documents it rests on.

use crate::Check;

#[derive(Debug, Clone, PartialEq)]
pub struct NotesSection {
    pub heading: String,
    pub body: String,
    /// Short lines for the slide of this section; none means no slide.
    pub bullets: Vec<String>,
    pub cites: Vec<Check>,
}

/// Notes waiting for approval, with where they came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Notes {
    pub id: String,
    pub model: String,
    pub date: String,
    pub input: String,
    /// `proposed`, `approved` or `rejected`.
    pub status: String,
    pub unit: String,
    pub title: String,
    pub sections: Vec<NotesSection>,
}
