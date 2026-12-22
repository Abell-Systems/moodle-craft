//! What the window knows about an open course. No drawing code here: tests call it directly.

use std::path::{Path, PathBuf};

use moodle_craft_application::{all_issues, fmt_g, validate_points, validate_traceability};
pub use moodle_craft_domain::Level;
use moodle_craft_domain::{Course, Issue};
use moodle_craft_infrastructure::{load_course, FileSources};

pub struct ModuleRow {
    pub name: String,
    pub points: String,
    pub hours: String,
    pub units: usize,
}

pub struct CourseSummary {
    pub name: String,
    pub total_points: String,
    pub modules: Vec<ModuleRow>,
    pub errors: usize,
    pub warnings: usize,
}

pub struct IssueRow {
    pub level: Level,
    /// `V003 (pregunta 1): …`
    pub text: String,
}

pub struct Session {
    course_path: PathBuf,
    course: Course,
    issues: Vec<Issue>,
}

fn reference_label(reference: &str) -> String {
    match reference.split_once(':') {
        Some(("question", n)) => format!("pregunta {n}"),
        Some(("rubric", id)) => format!("rúbrica {id}"),
        Some(("outcome", id)) => format!("resultado {id}"),
        Some(("source", id)) => format!("fuente {id}"),
        _ if reference == "course" => "curso".into(),
        _ => reference.to_string(),
    }
}

impl Session {
    /// Open `course.toml`. With `read_sources` false only the checks that need no source file run
    /// (points and traceability), so the window can appear at once.
    pub fn open(course_toml: &Path, read_sources: bool) -> Result<Session, String> {
        let course = load_course(course_toml).map_err(|e| format!("No se puede abrir el curso: {}", e.0))?;
        let issues = if read_sources {
            let base = course_toml.parent().unwrap_or(Path::new(".")).to_path_buf();
            all_issues(&course, &FileSources { base })
        } else {
            let mut issues = validate_points(&course);
            issues.extend(validate_traceability(&course));
            issues
        };
        Ok(Session { course_path: course_toml.to_path_buf(), course, issues })
    }

    pub fn course_path(&self) -> &Path {
        &self.course_path
    }

    pub fn summary(&self) -> CourseSummary {
        let errors = self.issues.iter().filter(|i| i.level == Level::Error).count();
        CourseSummary {
            name: self.course.name.clone(),
            total_points: fmt_g(self.course.total_points),
            modules: self
                .course
                .modules
                .iter()
                .map(|m| ModuleRow {
                    name: m.name.clone(),
                    points: fmt_g(m.points),
                    hours: m.hours.to_string(),
                    units: m.units.len(),
                })
                .collect(),
            errors,
            warnings: self.issues.len() - errors,
        }
    }

    /// Errors first, then warnings, each group in audit order.
    pub fn issues(&self) -> Vec<IssueRow> {
        let row = |i: &Issue| IssueRow {
            level: i.level,
            text: format!("{} ({}): {}", i.code, reference_label(&i.reference), i.message),
        };
        let errors = self.issues.iter().filter(|i| i.level == Level::Error).map(row);
        let warnings = self.issues.iter().filter(|i| i.level == Level::Warning).map(row);
        errors.chain(warnings).collect()
    }
}
