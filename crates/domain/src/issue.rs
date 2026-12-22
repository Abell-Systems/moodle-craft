/// How serious a finding of the audit is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
}

impl Level {
    /// `error` or `warning`, as the audit report writes it.
    pub fn word(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
        }
    }
}

/// A finding of the audit. The message is in Spanish: teachers read it.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub level: Level,
    pub code: &'static str,
    pub message: String,
    /// What it is about: `course`, `rubric:r1`, `question:3`, `outcome:X`, `source:id`.
    pub reference: String,
}

impl Issue {
    pub fn error(code: &'static str, message: String, reference: impl Into<String>) -> Issue {
        Issue { level: Level::Error, code, message, reference: reference.into() }
    }

    pub fn warning(code: &'static str, message: String, reference: impl Into<String>) -> Issue {
        Issue { level: Level::Warning, code, message, reference: reference.into() }
    }
}
