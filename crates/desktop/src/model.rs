//! What the window knows about an open course. No drawing code here: tests call it directly.

use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

use moodle_craft_application::{
    all_issues, audit_report, check_proposal, coverage, plan_course, compose_accents, fmt_g, fold, locate, place_label, validate_points, validate_quizzes, validate_traceability, worked_example,
    SourceReader, ABSENT,
};
pub use moodle_craft_domain::Level;
use moodle_craft_domain::{Course, Issue, Question, QuestionBody, SourceStatus};
use moodle_craft_infrastructure::{approve, approve_notes, list_notes, load_course, load_notes, load_proposal, mbz_bytes_in, reject_notes, reject_proposal, today, FileSources};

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
    /// The finding in plain words, without its code.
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

/// A passage cited by a question, cut around the quoted fragment.
#[derive(Clone)]
pub struct Citation {
    pub source: String,
    /// `Pág. 3`
    pub label: String,
    pub before: String,
    pub hit: String,
    pub after: String,
    /// The extraction warning of a PDF, or why the passage cannot be shown (then the three parts are empty).
    pub note: Option<String>,
}

#[derive(Clone)]
pub struct QuestionRow {
    pub n: u32,
    /// `normal`, `original`, `absent`, `deprecated`
    pub kind: String,
    /// `Opción múltiple`
    pub kind_label: String,
    pub prompt: String,
    pub unit: String,
    pub origin: String,
    /// At least one citation points to a source (an `absent` question does not).
    pub has_source: bool,
    pub citations: Vec<Citation>,
    /// The expected answer, with options or the worked example when the question has them.
    pub answer: String,
}

/// Notes Claude wrote for a unit, as the window shows them.
#[derive(Clone)]
pub struct NotesRow {
    pub file: PathBuf,
    pub title: String,
    /// Title of the unit the notes belong to (its id if the unit is gone).
    pub unit: String,
    /// `proposed`, `approved`, `rejected`
    pub status: String,
    /// (heading, text, slide bullets, the passages it cites)
    pub sections: Vec<(String, String, Vec<String>, Vec<Citation>)>,
    /// Why they cannot be approved right now, in Spanish.
    pub problem: Option<String>,
}

#[derive(Clone)]
pub struct ProposalRow {
    pub file: PathBuf,
    pub id: String,
    pub prompt: String,
    pub model: String,
    pub input: String,
    /// `proposed`, `approved`, `rejected`
    pub status: String,
    /// `pendiente`, `aprobada`, `rechazada`
    pub status_label: String,
    /// Why it cannot be approved right now, in Spanish.
    pub problem: Option<String>,
    /// The question as it would enter the course, with the passages it cites.
    /// `None` when the file cannot be read.
    pub question: Option<QuestionRow>,
}

#[derive(Default)]
pub struct QuestionFilter {
    pub unit: Option<String>,
    pub kind: Option<String>,
    /// Words of the statement, any case or accent.
    pub text: String,
}

/// One source as read from disk: its places (or the reason it cannot be read) and its note.
struct Loaded {
    id: String,
    places: Result<Vec<(String, String)>, String>,
    note: Option<String>,
}

pub struct BuildOutcome {
    pub mbz: PathBuf,
    pub report: PathBuf,
    pub report_text: String,
    pub warnings: usize,
    pub questions_without_source: usize,
}

pub struct Session {
    course_path: PathBuf,
    course: Course,
    issues: Vec<Issue>,
    loaded: OnceCell<Vec<Loaded>>,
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

/// Lower case, single spaces, vowels without accent: so «cuantos dias» finds «¿Cuántos días…?».
fn status_label(status: &str) -> String {
    match status {
        "proposed" => "pendiente",
        "approved" => "aprobada",
        "rejected" => "rechazada",
        other => other,
    }
    .into()
}

/// The text without audit codes such as `V003`: the professor does not need them.
fn without_codes(text: &str) -> String {
    let is_code = |w: &str| w.len() == 4 && w.starts_with(['V', 'P']) && w[1..].chars().all(|c| c.is_ascii_digit());
    text.split(' ').filter(|w| !is_code(w.trim_matches(|c: char| !c.is_alphanumeric()))).collect::<Vec<_>>().join(" ")
}

fn named(approver: &str) -> Result<&str, String> {
    let name = approver.trim();
    if name.is_empty() { Err("Escribe tu nombre para aprobar.".into()) } else { Ok(name) }
}

/// Write both files next to their final names, then move them into place.
fn write_both(folder: &Path, files: [(&PathBuf, &[u8]); 2]) -> Result<(), String> {
    let fail = |path: &Path, e: std::io::Error| format!("No se ha podido escribir {}: {e}", path.display());
    std::fs::create_dir_all(folder).map_err(|e| fail(folder, e))?;
    let temp = |path: &Path| {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(".tmp");
        path.with_file_name(name)
    };
    let mut written: Vec<PathBuf> = Vec::new();
    for (path, bytes) in files {
        let tmp = temp(path);
        if let Err(e) = std::fs::write(&tmp, bytes) {
            written.iter().chain([&tmp]).for_each(|t| drop(std::fs::remove_file(t)));
            return Err(fail(path, e));
        }
        written.push(tmp);
    }
    for (path, _) in files {
        std::fs::rename(temp(path), path).map_err(|e| fail(path, e))?;
    }
    Ok(())
}

fn kind_label(q: &Question) -> &'static str {
    match q.body {
        QuestionBody::Essay => "Desarrollo",
        QuestionBody::ShortAnswer { .. } => "Respuesta corta",
        QuestionBody::MultipleChoice { .. } => "Opción múltiple",
        QuestionBody::TrueFalse { .. } => "Verdadero o falso",
        QuestionBody::Numerical { .. } => "Numérica",
        QuestionBody::Calculated { .. } => "Calculada",
    }
}

fn origin_label(q: &Question) -> String {
    if q.model.is_empty() {
        return match q.origin.strip_prefix("proposal:") {
            _ if q.origin == "author" => "Autor".into(),
            Some(id) => format!("Propuesta {id}"),
            None => q.origin.clone(),
        };
    }
    if q.approved_by.is_empty() {
        format!("IA ({}), sin aprobar", q.model)
    } else {
        format!("IA ({}), aprobada por {} ({})", q.model, q.approved_by, q.approval_date)
    }
}

/// The expected answer as text, with what the answer alone does not say.
fn answer_text(q: &Question) -> String {
    let extra = match &q.body {
        QuestionBody::MultipleChoice { options, correct } => {
            let items: Vec<String> = options.iter().enumerate().map(|(i, o)| format!("{}) {o}", i + 1)).collect();
            Some(format!("Opciones: {}; correcta: {correct}", items.join(" · ")))
        }
        QuestionBody::TrueFalse { correct } => Some(format!("Correcta: {}", if *correct { "verdadero" } else { "falso" })),
        QuestionBody::Numerical { value, .. } => Some(format!("Valor correcto: {}", fmt_g(*value))),
        _ => worked_example(q),
    };
    match extra {
        Some(extra) => format!("{}\n{extra}", q.answer),
        None => q.answer.clone(),
    }
}

fn citation(loaded: &[Loaded], check: &moodle_craft_domain::Check) -> Citation {
    let label = capitalised(&place_label(&check.place));
    let broken = |note: String| Citation {
        source: check.source.clone(),
        label: label.clone(),
        before: String::new(),
        hit: String::new(),
        after: String::new(),
        note: Some(note),
    };
    let Some(source) = loaded.iter().find(|l| l.id == check.source) else {
        return broken(format!("La fuente «{}» no está declarada en el curso.", check.source));
    };
    let places = match &source.places {
        Ok(places) => places,
        Err(reason) => return broken(reason.clone()),
    };
    let Some((_, text)) = places.iter().find(|(p, _)| *p == check.place) else {
        return broken(format!("No se encuentra «{label}» en la fuente."));
    };
    let text = compose_accents(text);
    let (before, hit, after) = match locate(&text, &check.fragment) {
        Some(r) => (text[..r.start].to_string(), text[r.clone()].replace(['*', '_'], ""), text[r.end..].to_string()),
        None => (text, String::new(), String::new()),
    };
    Citation { source: check.source.clone(), label, before, hit, after, note: source.note.clone() }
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
            issues.extend(validate_quizzes(&course));
            issues
        };
        let session = Session { course_path: course_toml.to_path_buf(), course, issues, loaded: OnceCell::new() };
        if read_sources {
            session.loaded(); // read once now (the window does this on a worker thread), not on the first frame of Preguntas
        }
        Ok(session)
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
            text: i.message.clone(),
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

    /// Ids of the course units, for the filter.
    pub fn unit_ids(&self) -> Vec<String> {
        self.course.modules.iter().flat_map(|m| m.units.iter().map(|u| u.id.clone())).collect()
    }

    fn loaded(&self) -> &[Loaded] {
        self.loaded.get_or_init(|| {
            let reader = FileSources { base: self.base().to_path_buf() };
            self.course
                .sources
                .iter()
                .map(|s| Loaded { id: s.id.clone(), places: reader.read(&s.file).map_err(|e| e.0), note: reader.note(&s.file) })
                .collect()
        })
    }

    fn row(&self, q: &Question) -> QuestionRow {
        let citations: Vec<Citation> =
            q.checks.iter().filter(|c| c.source != ABSENT).map(|c| citation(self.loaded(), c)).collect();
        QuestionRow {
            n: q.n,
            kind: q.kind.clone(),
            kind_label: kind_label(q).into(),
            prompt: q.prompt.clone(),
            unit: q.unit.clone(),
            origin: origin_label(q),
            has_source: !citations.is_empty(),
            citations,
            answer: answer_text(q),
        }
    }

    /// The proposals in `proposals/`, read now (not cached): what a person edited outside shows up.
    pub fn proposals(&self) -> Vec<ProposalRow> {
        let folder = self.base().join("proposals");
        let Ok(entries) = std::fs::read_dir(&folder) else { return Vec::new() };
        let mut files: Vec<PathBuf> =
            entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
        files.sort();
        let course = load_course(&self.course_path);
        let reader = FileSources { base: self.base().to_path_buf() };
        files
            .into_iter()
            .map(|file| {
                let stem = file.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
                let proposal = match load_proposal(&file) {
                    Ok(p) => p,
                    Err(e) => {
                        return ProposalRow {
                            file,
                            id: stem,
                            prompt: String::new(),
                            model: String::new(),
                            input: String::new(),
                            status: "unreadable".into(),
                            status_label: "ilegible".into(),
                            problem: Some(without_codes(&e.0)),
                            question: None,
                        };
                    }
                };
                let problem = match &course {
                    Err(e) => Some(e.0.clone()),
                    Ok(course) => check_proposal(course, &proposal, "revisión", &today(), &reader).err().map(|e| without_codes(&e.0)),
                };
                ProposalRow {
                    file,
                    id: proposal.id.clone(),
                    prompt: proposal.question.prompt.clone(),
                    model: proposal.model.clone(),
                    input: proposal.input.clone(),
                    status_label: status_label(&proposal.status),
                    status: proposal.status.clone(),
                    problem,
                    question: Some(self.row(&proposal.question)),
                }
            })
            .collect()
    }

    /// The notes in `proposals/notes/`, read now: what a person edited outside shows up.
    pub fn notes(&self) -> Vec<NotesRow> {
        let reader = FileSources { base: self.base().to_path_buf() };
        list_notes(self.base())
            .into_iter()
            .filter_map(|file| {
                let notes = load_notes(&file).ok()?;
                let problem = moodle_craft_application::check_notes(&self.course, &notes, &reader).err().map(|e| without_codes(&e.0));
                let sections = notes.sections.iter().map(|s| (s.heading.clone(), s.body.clone(), s.bullets.clone(), s.cites.iter().map(|c| citation(self.loaded(), c)).collect())).collect();
                let unit = self.course.modules.iter().flat_map(|m| &m.units).find(|u| u.id == notes.unit).map_or(notes.unit, |u| u.title.clone());
                Some(NotesRow { file, title: notes.title, unit, status: notes.status, sections, problem })
            })
            .collect()
    }

    /// Publish the notes: the Word file enters the unit and the students see it. The session is re-opened.
    pub fn approve_notes(&mut self, file: &Path, approver: &str) -> Result<(), String> {
        let approver = named(approver)?;
        approve_notes(&self.course_path, file, approver, &today()).map_err(|e| e.0)?;
        *self = Session::open(&self.course_path, true)?;
        Ok(())
    }

    pub fn reject_notes(&mut self, file: &Path, approver: &str) -> Result<(), String> {
        named(approver)?;
        reject_notes(file).map_err(|e| e.0)
    }

    /// Add the proposed question to the course. Reads the files again first, so a proposal edited
    /// outside the window is judged as it is now. On success the session is re-opened.
    pub fn approve(&mut self, file: &Path, approver: &str) -> Result<(), String> {
        let approver = named(approver)?;
        approve(&self.course_path, file, approver, &today()).map_err(|e| e.0)?;
        *self = Session::open(&self.course_path, true)?;
        Ok(())
    }

    /// Mark the proposal rejected; the course is not touched.
    pub fn reject(&mut self, file: &Path, approver: &str) -> Result<(), String> {
        named(approver)?;
        reject_proposal(file).map_err(|e| e.0)
    }

    /// Check the course as it is on disk now and write `build/course.mbz` and `build/report.md`.
    /// With errors nothing is written. Both new files are complete before either replaces an older one.
    pub fn build(&mut self) -> Result<BuildOutcome, String> {
        *self = Session::open(&self.course_path, true)?;
        let errors = self.issues.iter().filter(|i| i.level == Level::Error).count();
        if errors > 0 {
            return Err(format!("El curso tiene {errors} error(es); corrígelos antes de construir."));
        }
        let reader = FileSources { base: self.base().to_path_buf() };
        let report_text = audit_report(&self.course, &self.issues, &coverage(&self.course, &reader), &reader);
        let mbz = mbz_bytes_in(&plan_course(&self.course), self.base()).map_err(|e| e.to_string())?;
        let folder = self.base().join("build");
        let (mbz_path, report_path) = (folder.join("course.mbz"), folder.join("report.md"));
        write_both(&folder, [(&mbz_path, &mbz[..]), (&report_path, report_text.as_bytes())])?;
        let without_source =
            self.course.questions.iter().filter(|q| q.kind != "absent" && q.checks.iter().all(|c| c.source == ABSENT)).count();
        Ok(BuildOutcome {
            mbz: mbz_path,
            report: report_path,
            report_text,
            warnings: self.issues.len(),
            questions_without_source: without_source,
        })
    }

    /// The questions that pass the filter, each with the passages it cites. Sources are read once per session.
    /// Questions already in the course (approved ones).
    pub fn question_count(&self) -> usize {
        self.course.questions.len()
    }

    pub fn questions(&self, filter: &QuestionFilter) -> Vec<QuestionRow> {
        let words = fold(&filter.text);
        self.course
            .questions
            .iter()
            .filter(|q| filter.unit.as_ref().is_none_or(|u| *u == q.unit))
            .filter(|q| filter.kind.as_ref().is_none_or(|k| *k == q.kind))
            .filter(|q| fold(&q.prompt).contains(&words))
            .map(|q| self.row(q))
            .collect()
    }
}
