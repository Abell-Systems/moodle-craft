//! What the window knows about an open course. No drawing code here: tests call it directly.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use moodle_craft_application::{all_issues, fmt_g, place_label, validate_points, validate_traceability, SourceReader};
pub use moodle_craft_domain::Level;
use moodle_craft_domain::{Course, Issue, SourceStatus};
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

pub struct PlaceRow {
    /// `Pág. 3`, `Art. 12`, `Diapositiva 5`
    pub label: String,
    /// The first 120 characters of the place.
    pub preview: String,
}

pub struct SourceRow {
    pub id: String,
    pub file: String,
    /// `vigente` or `derogada`
    pub status: String,
    /// What to keep in mind when reading this source (text extracted from a PDF).
    pub note: Option<String>,
    /// The places, or the Spanish reason why the file cannot be read.
    pub outcome: Result<Vec<PlaceRow>, String>,
}

pub struct Session {
    course_path: PathBuf,
    course: Course,
    issues: Vec<Issue>,
}

pub(crate) fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

fn read_sources(course: &Course, base: &Path) -> Vec<SourceRow> {
    let reader = FileSources { base: base.to_path_buf() };
    course
        .sources
        .iter()
        .map(|s| SourceRow {
            id: s.id.clone(),
            file: s.file.clone(),
            status: if s.status == SourceStatus::Current { "vigente" } else { "derogada" }.into(),
            note: reader.note(&s.file),
            outcome: reader.read(&s.file).map_err(|e| e.0).map(|places| {
                places
                    .into_iter()
                    .map(|(place, text)| {
                        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
                        let preview = if line.chars().count() > 120 {
                            format!("{}…", line.chars().take(120).collect::<String>())
                        } else {
                            line
                        };
                        PlaceRow { label: capitalised(&place_label(&place)), preview }
                    })
                    .collect()
            }),
        })
        .collect()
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

    fn base(&self) -> &Path {
        self.course_path.parent().unwrap_or(Path::new("."))
    }

    /// Reads every source now. Slow for big PDFs: the window uses `sources_in_background`.
    pub fn sources(&self) -> Vec<SourceRow> {
        read_sources(&self.course, self.base())
    }

    /// Reads the sources on a worker thread; the window polls the receiver.
    pub fn sources_in_background(&self) -> Receiver<Vec<SourceRow>> {
        let (sender, receiver) = channel();
        let (course, base) = (self.course.clone(), self.base().to_path_buf());
        std::thread::spawn(move || {
            let _ = sender.send(read_sources(&course, &base));
        });
        receiver
    }
}
