//! The step-by-step guide: what to do next, in a professor's words. Headless, like `model`.

use std::path::{Path, PathBuf};

pub const STEPS: u8 = 5;

/// Where the person is in making a course.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Documents,
    Connect,
    AskCourse,
    ReviewDraft,
    AskQuestions,
    ReviewQuestions(usize),
    ReviewNotes(usize),
    Build,
    Done,
}

/// What is true about the course right now; `next_step` reads only this.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    pub documents: usize,
    /// She pressed «Continuar» after adding documents (or the course already had some when opened).
    pub documents_confirmed: bool,
    pub connected: bool,
    pub skipped_connect: bool,
    pub draft: bool,
    pub course: bool,
    pub approved: usize,
    pub pending: usize,
    /// Notes Claude wrote that wait for her approval.
    pub notes_pending: usize,
    pub built: bool,
}

pub fn next_step(f: &Facts) -> Step {
    if f.draft {
        Step::ReviewDraft
    } else if !f.course && (f.documents == 0 || !f.documents_confirmed) {
        Step::Documents
    } else if !f.course && !f.connected && !f.skipped_connect {
        Step::Connect
    } else if !f.course {
        Step::AskCourse
    } else if f.pending > 0 {
        Step::ReviewQuestions(f.pending)
    } else if f.notes_pending > 0 {
        Step::ReviewNotes(f.notes_pending)
    } else if f.approved == 0 {
        Step::AskQuestions
    } else if f.built {
        Step::Done
    } else {
        Step::Build
    }
}

impl Step {
    pub fn number(self) -> u8 {
        match self {
            Step::Documents => 1,
            Step::Connect => 2,
            Step::AskCourse | Step::ReviewDraft => 3,
            Step::AskQuestions | Step::ReviewQuestions(_) | Step::ReviewNotes(_) => 4,
            Step::Build | Step::Done => 5,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Step::Documents => "Tus documentos",
            Step::Connect => "Conecta Claude",
            Step::AskCourse => "Pídele a Claude el curso",
            Step::ReviewDraft => "Revisa la estructura del curso",
            Step::AskQuestions => "Pídele a Claude las preguntas",
            Step::ReviewQuestions(_) => "Revisa las preguntas",
            Step::ReviewNotes(_) => "Revisa los apuntes",
            Step::Build => "Crea el archivo para Moodle",
            Step::Done => "Tu curso está listo",
        }
    }

    pub fn instruction(self) -> String {
        match self {
            Step::Documents => "Arrastra aquí los documentos de tu asignatura (PDF, Word, PowerPoint o Excel; de un vídeo, su transcripción), o elígelos con el botón.".into(),
            Step::Connect => "Claude es la inteligencia artificial que leerá tus documentos y escribirá el curso. Hay que conectarla con esta aplicación; se hace una sola vez.".into(),
            Step::AskCourse => "Abre Claude y escríbele esta frase. Después espera: esta pantalla cambiará sola cuando Claude termine.".into(),
            Step::ReviewDraft => "Claude ha preparado la estructura de tu curso: módulos, unidades y puntos. Léela y, si te parece bien, acéptala.".into(),
            Step::AskQuestions => "La estructura está aceptada. Ahora escríbele a Claude esta frase para que redacte las preguntas.".into(),
            Step::ReviewQuestions(n) => format!("Claude ha escrito preguntas y te quedan {n} por revisar. Cada una enseña el texto de tu documento en el que se apoya. Nada llega a tus alumnos hasta que tú la apruebes."),
            Step::ReviewNotes(n) => format!("Claude ha escrito apuntes y te quedan {n} por revisar. Cada apartado enseña el texto de tu documento en el que se apoya. Tus alumnos no los ven hasta que los apruebes."),
            Step::Build => "Todas las preguntas están revisadas. Crea el archivo que se sube a Moodle.".into(),
            Step::Done => "El archivo para Moodle está creado. Solo falta subirlo.".into(),
        }
    }
}

impl Step {
    /// What to tell Claude in this step, when it is Claude's turn.
    pub fn phrase(self) -> Option<&'static str> {
        match self {
            Step::AskCourse => Some("Prepara el curso con los documentos que he añadido en Moodle Craft."),
            Step::AskQuestions => Some("Escribe las preguntas del curso en Moodle Craft."),
            _ => None,
        }
    }
}

const DOCUMENT_EXTENSIONS: [&str; 8] = ["pdf", "docx", "pptx", "xlsx", "srt", "vtt", "md", "txt"];

fn is_document(path: &Path) -> bool {
    path.extension().is_some_and(|e| DOCUMENT_EXTENSIONS.iter().any(|d| e.eq_ignore_ascii_case(d)))
}

/// Documents already in the course's documents folder.
pub fn count_documents(course_folder: &Path) -> usize {
    std::fs::read_dir(course_folder.join("sources")).map(|entries| entries.filter_map(Result::ok).filter(|e| e.path().is_file() && is_document(&e.path())).count()).unwrap_or(0)
}

/// The documents in the course's documents folder, by name.
pub fn list_documents(course_folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(course_folder.join("sources")).map(|entries| entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.is_file() && is_document(p)).collect()).unwrap_or_default();
    files.sort();
    files
}

/// Remove one document of the course (only inside its documents folder).
pub fn remove_document(course_folder: &Path, file: &Path) -> bool {
    file.parent() == Some(course_folder.join("sources").as_path()) && is_document(file) && std::fs::remove_file(file).is_ok()
}

/// Why files that cannot be added were left out, in words a teacher can act on; `None` when all can be added.
pub fn rejection_message(files: &[PathBuf]) -> Option<String> {
    let reasons: Vec<String> = files
        .iter()
        .filter(|f| !is_document(f))
        .take(3)
        .map(|f| {
            let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let ext = f.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            match ext.as_str() {
                "mp4" | "mov" | "avi" | "mkv" | "webm" | "m4v" | "mp3" | "wav" => format!("«{name}» es un vídeo o un audio y no se puede leer: añade su transcripción (.srt o .vtt) y pega su dirección en «Enlaces de vídeo»."),
                "doc" | "xls" | "ppt" => format!("«{name}» es un formato antiguo: ábrelo y guárdalo como .docx, .xlsx o .pptx."),
                _ => format!("«{name}» no es un tipo de archivo que sirva."),
            }
        })
        .collect();
    (!reasons.is_empty()).then(|| format!("No he añadido: {}", reasons.join(" ")))
}

/// Copy the documents among `files` into the course; never overwrites (`name (2).pdf`). Returns how many were copied.
pub fn add_documents(course_folder: &Path, files: &[PathBuf]) -> usize {
    let target = course_folder.join("sources");
    if std::fs::create_dir_all(&target).is_err() {
        return 0;
    }
    files
        .iter()
        .filter(|f| f.is_file() && is_document(f))
        .filter(|f| {
            let stem = f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let ext = f.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
            let free = (1..).map(|n| if n == 1 { format!("{stem}.{ext}") } else { format!("{stem} ({n}).{ext}") }).map(|name| target.join(name)).find(|p| !p.exists());
            free.is_some_and(|to| std::fs::copy(f, to).is_ok())
        })
        .count()
}

/// `Moodle Craft/<name>` under `base`, with its documents folder; an existing course of that name is reused.
pub fn new_course_folder(base: &Path, name: &str) -> Result<PathBuf, String> {
    let clean: String = name.chars().filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') && !c.is_control()).collect();
    let clean = clean.trim().trim_end_matches('.').trim();
    if clean.is_empty() {
        return Err("Escribe un nombre para el curso (por ejemplo, el de la asignatura).".into());
    }
    let folder = base.join("Moodle Craft").join(clean);
    std::fs::create_dir_all(folder.join("sources")).map_err(|e| format!("No he podido crear la carpeta del curso: {e}"))?;
    Ok(folder)
}

/// Where new courses go: the person's Documents folder (their home when there is none).
pub fn documents_base() -> PathBuf {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = if cfg!(windows) { var("USERPROFILE") } else { var("HOME") }.unwrap_or_else(|| PathBuf::from("."));
    ["Documents", "Documentos"].iter().map(|d| home.join(d)).find(|d| d.is_dir()).unwrap_or(home)
}

/// The next question to show: the first waiting one not left for later; when only those are left, they come back.
pub fn next_to_review<'a>(pending: &'a [PathBuf], later: &[PathBuf]) -> Option<&'a PathBuf> {
    pending.iter().find(|p| !later.contains(p)).or_else(|| pending.first())
}

/// What to tell Claude to get another version of a question.
pub fn change_request(id: &str, wanted: &str) -> String {
    format!("En Moodle Craft, cambia la pregunta «{id}»: {}. Escribe una versión nueva y propónla.", wanted.trim().trim_end_matches('.'))
}

/// What the window has noticed of Claude since it was opened.
#[derive(Debug, PartialEq)]
pub enum ClaudeSeen {
    Nothing,
    Connected,
    Working,
    /// Called us this many minutes ago and has not delivered yet.
    Quiet(u64),
}

/// Only signs left after `since` count: older ones belong to a previous session.
pub fn claude_seen(activity: &moodle_craft_infrastructure::ClaudeActivity, since: std::time::SystemTime, now: std::time::SystemTime) -> ClaudeSeen {
    let fresh = |t: Option<std::time::SystemTime>| t.filter(|t| *t >= since);
    if let Some(called) = fresh(activity.called) {
        let age = now.duration_since(called).unwrap_or_default().as_secs();
        return if age < 120 { ClaudeSeen::Working } else { ClaudeSeen::Quiet(age / 60) };
    }
    if fresh(activity.connected).is_some() { ClaudeSeen::Connected } else { ClaudeSeen::Nothing }
}
