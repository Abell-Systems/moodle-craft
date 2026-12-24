//! Drawing only: everything shown comes from `model`.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use eframe::egui;

use crate::ai::{self, DraftRow, Stamp};
use crate::guide::{self, Facts, Step};
use crate::updates::{UpdateState, Updates};

mod guide_view;
use crate::model::{BuildOutcome, Citation, Level, ProposalRow, QuestionFilter, QuestionRow, Session, SourceRow};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Curso,
    Fuentes,
    Preguntas,
    Revision,
    Construir,
}

impl Tab {
    const ALL: [(Tab, &'static str); 5] = [
        (Tab::Curso, "Curso"),
        (Tab::Fuentes, "Fuentes"),
        (Tab::Preguntas, "Preguntas"),
        (Tab::Revision, "Revisión"),
        (Tab::Construir, "Construir"),
    ];
}

pub struct App {
    session: Option<Session>,
    error: Option<String>,
    tab: Tab,
    sources: Option<Vec<SourceRow>>,
    sources_pending: Option<Receiver<Vec<SourceRow>>>,
    filter: QuestionFilter,
    selected: Option<u32>,
    review: Review,
    built: Option<Result<BuildOutcome, String>>,
    /// The session with the source checks done, being computed on a worker thread.
    full_session: Option<Receiver<Result<Session, String>>>,
    config_dir: Option<PathBuf>,
    /// The boxes for a new link and the reason the last one was refused.
    link_title: String,
    link_url: String,
    link_message: Option<String>,
    /// When the window opened: signs of Claude older than this are from a previous session.
    started: std::time::SystemTime,
    /// The course folder, also when it has no `course.toml` yet (an AI is about to draft it).
    folder: Option<PathBuf>,
    /// The AI's course draft read from disk: `None` = not read yet, `Some(None)` = no draft.
    draft: Option<Option<Result<DraftRow, String>>>,
    stamp: Stamp,
    last_poll: std::time::Instant,
    updates: Updates,
    /// The "look for updates" setting as the professor left it.
    updates_on: bool,
    /// Where and against which version a hand-made check looks (set by `main`).
    update_source: Option<(String, String)>,
    manual_check: bool,
    /// What a hand-made check found when there is nothing to offer.
    update_note: Option<String>,
    about_open: bool,
    connect_open: bool,
    /// Claude Desktop's settings file, or `None` when it is not installed.
    claude_config: Option<PathBuf>,
    connect_message: Option<Result<String, String>>,
    /// The step-by-step guide (true) or the detailed tabs (false).
    guide_view: bool,
    new_course_name: String,
    /// Something to tell the person on the guide screens (a course that could not be created…).
    guide_message: Option<String>,
    skipped_connect: bool,
    documents_base: PathBuf,
    documents_confirmed: bool,
    /// When the step Claude has to answer started, to say something if it takes long.
    waiting_since: Option<(Step, std::time::Instant)>,
}

/// Everything the menu bar can ask for; `App::perform` does it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    OpenCourse,
    NewCourse,
    OpenFolder,
    Quit,
    OpenTab(&'static str),
    ConnectAi,
    ConnectClaude,
    SkipConnect,
    ShowGuide,
    Home,
    CheckUpdates,
    ToggleUpdates,
    About,
    Guide,
    Downloads,
}

const GUIDE_URL: &str = "https://github.com/Abell-Systems/moodle-craft/blob/main/docs/INSTALL.md";
const DOWNLOADS_URL: &str = "https://github.com/Abell-Systems/moodle-craft/releases/latest";

/// What the Revisión tab remembers: the proposals read from disk (refreshed on entering the tab and after each action).
#[derive(Default)]
struct Review {
    proposals: Option<Vec<ProposalRow>>,
    /// The notes read from disk, refreshed like `proposals`.
    notes: Option<Vec<crate::model::NotesRow>>,
    selected: Option<std::path::PathBuf>,
    name: String,
    /// Guide: what is being typed in the name box (it becomes `name` only on «Empezar»).
    name_input: String,
    /// Guide: the person pressed «Descartar» and has to confirm.
    confirm_discard: bool,
    /// Guide: the id of a question she asked Claude to change and that has not come back yet.
    waiting_change: Option<String>,
    message: Option<Result<String, String>>,
    /// Guide: questions left for later, how many were settled in this session, and the "ask for a change" box.
    later: Vec<PathBuf>,
    reviewed: usize,
    change: Option<String>,
}

impl App {
    pub fn new(course: Option<PathBuf>) -> App {
        let mut app = App { session: None, error: None, tab: Tab::Curso, sources: None, sources_pending: None, filter: QuestionFilter::default(), selected: None, review: Review::default(), built: None, full_session: None, config_dir: None, link_title: String::new(), link_url: String::new(), link_message: None, started: std::time::SystemTime::now(), folder: None, draft: None, stamp: Vec::new(), last_poll: std::time::Instant::now(), updates: Updates::off(), updates_on: true, update_source: None, manual_check: false, update_note: None, about_open: false, connect_open: false, claude_config: None, connect_message: None, guide_view: true, new_course_name: String::new(), guide_message: None, skipped_connect: false, documents_base: guide::documents_base(), waiting_since: None, documents_confirmed: false };
        if let Some(path) = course {
            app.open(&path);
        }
        app
    }

    /// Remember the opened course in `dir` (the current one too).
    /// What the window has noticed of Claude since it opened.
    pub fn claude_seen(&self) -> guide::ClaudeSeen {
        let Some(dir) = &self.config_dir else { return guide::ClaudeSeen::Nothing };
        guide::claude_seen(&moodle_craft_infrastructure::claude_activity(dir), self.started, std::time::SystemTime::now())
    }

    pub fn with_config_dir(mut self, dir: PathBuf) -> App {
        if let Some(session) = &self.session {
            crate::settings::save_last_course(&dir, session.course_path());
        }
        self.updates_on = crate::settings::updates_enabled(&dir);
        if let Some(folder) = &self.folder {
            moodle_craft_infrastructure::save_current_course(&dir, &folder.join("course.toml"));
        }
        self.config_dir = Some(dir);
        self
    }

    /// Look for new versions with this checker (the app starts without one, so tests never touch the network).
    pub fn with_updates(mut self, updates: Updates) -> App {
        self.updates = updates;
        self
    }

    /// Where "Buscar actualizaciones ahora" asks, and the running version to compare with.
    pub fn with_update_source(mut self, api_url: String, current: String) -> App {
        self.update_source = Some((api_url, current));
        self
    }

    /// Where Claude Desktop keeps its settings (the default is looked up on this computer; tests give their own).
    pub fn with_claude_config(mut self, file: Option<PathBuf>) -> App {
        self.claude_config = file;
        self
    }

    /// Where new courses are created (the default is the person's Documents folder).
    pub fn with_documents_base(mut self, base: PathBuf) -> App {
        self.documents_base = base;
        self
    }

    /// Create `Moodle Craft/<name>` in the documents folder and open it.
    pub fn create_course(&mut self, name: &str) -> Result<(), String> {
        let folder = guide::new_course_folder(&self.documents_base, name)?;
        self.guide_view = true;
        self.session = None;
        self.open(&folder.join("course.toml"));
        Ok(())
    }

    /// Copy documents into the open course; returns how many were taken.
    pub fn add_documents(&mut self, files: &[PathBuf]) -> usize {
        self.folder.as_deref().map_or(0, |folder| guide::add_documents(folder, files))
    }

    /// «Continuar» in the documents step.
    pub fn confirm_documents(&mut self) {
        self.documents_confirmed = true;
    }

    /// «Quitar» next to a document.
    pub fn remove_document(&mut self, file: &std::path::Path) -> bool {
        let removed = self.folder.as_deref().is_some_and(|folder| guide::remove_document(folder, file));
        if let (true, Some(folder), Some(name)) = (removed, self.folder.as_deref(), file.file_name()) {
            let name = name.to_string_lossy();
            moodle_craft_infrastructure::set_visible(folder, &format!("sources/{name}"), false);
            if self.is_syllabus(&name) {
                moodle_craft_infrastructure::set_syllabus(folder, None);
            }
        }
        removed
    }

    fn course_folder(&self) -> Option<std::path::PathBuf> {
        self.session.as_ref().and_then(|s| s.course_path().parent().map(std::path::Path::to_path_buf)).or_else(|| self.folder.clone())
    }

    /// The video links and web pages of the course.
    pub fn links(&self) -> Vec<moodle_craft_domain::Link> {
        self.course_folder().map(|f| moodle_craft_infrastructure::read_links(&f)).unwrap_or_default()
    }

    /// The error is the Spanish sentence to show.
    pub fn add_link(&mut self, title: &str, url: &str) -> Result<(), String> {
        let folder = self.course_folder().ok_or("Primero crea o abre un curso.")?;
        moodle_craft_infrastructure::add_link(&folder, title, url)
    }

    pub fn remove_link(&mut self, url: &str) {
        if let Some(folder) = self.course_folder() {
            moodle_craft_infrastructure::remove_link(&folder, url);
        }
    }

    /// The documents of the course folder (`sources/`), by name.
    pub fn documents(&self) -> Vec<std::path::PathBuf> {
        self.course_folder().map(|f| guide::list_documents(&f)).unwrap_or_default()
    }

    /// Does the teacher show this document (a file of `sources/`) to the students?
    pub fn is_visible(&self, file_name: &str) -> bool {
        self.course_folder().is_some_and(|f| moodle_craft_infrastructure::visible_files(&f).contains(&format!("sources/{file_name}")))
    }

    pub fn toggle_visible(&mut self, file_name: &str) {
        if let Some(folder) = self.course_folder() {
            moodle_craft_infrastructure::set_visible(&folder, &format!("sources/{file_name}"), !self.is_visible(file_name));
        }
    }

    /// Is this document (a file of `sources/`) the official syllabus (guía docente)?
    pub fn is_syllabus(&self, file_name: &str) -> bool {
        self.course_folder().and_then(|f| moodle_craft_infrastructure::syllabus_file(&f)).is_some_and(|s| s == format!("sources/{file_name}"))
    }

    /// Marks the document as the syllabus (replacing any other), or clears the mark if it already was.
    pub fn toggle_syllabus(&mut self, file_name: &str) {
        if let Some(folder) = self.course_folder() {
            let file = format!("sources/{file_name}");
            moodle_craft_infrastructure::set_syllabus(&folder, if self.is_syllabus(file_name) { None } else { Some(&file) });
        }
    }

    /// How many documents the teacher shows to the students (only files that exist).
    pub fn visible_count(&self) -> usize {
        let Some(folder) = self.course_folder() else { return 0 };
        moodle_craft_infrastructure::visible_files(&folder).iter().filter(|f| folder.join(f).is_file()).count()
    }

    /// Who approves; the guide asks once.
    pub fn set_reviewer(&mut self, name: &str) {
        self.review.name = name.to_string();
    }

    /// What the person is typing in the guide's name box; it counts only after `confirm_reviewer`.
    pub fn type_reviewer(&mut self, typed: &str) {
        self.review.name_input = typed.to_string();
    }

    /// «Empezar»: the typed name becomes the approver.
    pub fn confirm_reviewer(&mut self) {
        let name = self.review.name_input.trim().to_string();
        if !name.is_empty() {
            self.review.name = name;
        }
    }

    /// The waiting question the guide shows now.
    fn current_proposal(&mut self) -> Option<crate::model::ProposalRow> {
        let session = self.session.as_ref()?;
        let rows = self.review.proposals.get_or_insert_with(|| session.proposals());
        let waiting: Vec<PathBuf> = rows.iter().filter(|p| p.status == "proposed").map(|p| p.file.clone()).collect();
        let file = guide::next_to_review(&waiting, &self.review.later)?.clone();
        rows.iter().find(|p| p.file == file).cloned()
    }

    /// The waiting notes the guide shows now.
    pub(crate) fn current_notes(&mut self) -> Option<crate::model::NotesRow> {
        let session = self.session.as_ref()?;
        self.review.notes.get_or_insert_with(|| session.notes()).iter().find(|n| n.status == "proposed").cloned()
    }

    fn settle_notes(&mut self, approve: bool) {
        let Some(current) = self.current_notes() else { return };
        let Some(session) = &mut self.session else { return };
        let result = if approve { session.approve_notes(&current.file, &self.review.name) } else { session.reject_notes(&current.file, &self.review.name) };
        self.review.message = Some(result.map(|()| if approve { "Apuntes publicados: tus alumnos ya los ven en el curso.".into() } else { "Apuntes descartados.".into() }));
        self.review.confirm_discard = false;
        self.review.notes = None;
    }

    /// «Está bien» on notes: the Word file enters the unit and the students see it.
    pub fn approve_current_notes(&mut self) {
        self.settle_notes(true);
    }

    /// «Descartar» on notes.
    pub fn discard_current_notes(&mut self) {
        self.settle_notes(false);
    }

    fn settle_current(&mut self, approve: bool) -> bool {
        let Some(current) = self.current_proposal() else { return false };
        let Some(session) = &mut self.session else { return false };
        let result = if approve { session.approve(&current.file, &self.review.name) } else { session.reject(&current.file, &self.review.name) };
        let done = result.is_ok();
        self.review.message = Some(result.map(|()| if approve { "Pregunta añadida al curso.".into() } else { "Pregunta descartada.".into() }));
        if done {
            self.review.reviewed += 1;
            self.review.change = None;
            self.review.confirm_discard = false;
        }
        self.review.proposals = None;
        self.sources = None;
        done
    }

    /// «Está bien»: the question enters the course.
    pub fn approve_current(&mut self) {
        self.settle_current(true);
    }

    /// «Descartar».
    pub fn discard_current(&mut self) {
        self.settle_current(false);
    }

    /// «Dejar para luego».
    pub fn later_current(&mut self) {
        if let Some(current) = self.current_proposal() {
            self.review.later.push(current.file);
            self.review.change = None;
            self.review.confirm_discard = false;
        }
    }

    /// «Pedir un cambio»: the question is discarded and the message to give Claude comes back.
    pub fn request_change(&mut self, wanted: &str) -> Option<String> {
        let current = self.current_proposal()?;
        let done = self.settle_current(false);
        if done {
            self.review.waiting_change = Some(current.id.clone());
        }
        done.then(|| guide::change_request(&current.id, wanted))
    }

    /// What is true about the open course right now.
    fn facts(&mut self) -> Facts {
        let Some(folder) = self.folder.clone() else { return Facts::default() };
        let draft = self.draft.get_or_insert_with(|| ai::read_draft(&folder)).is_some();
        let (approved, pending, notes_pending) = match &self.session {
            Some(session) => (
                session.question_count(),
                self.review.proposals.get_or_insert_with(|| session.proposals()).iter().filter(|p| p.status == "proposed").count(),
                self.review.notes.get_or_insert_with(|| session.notes()).iter().filter(|n| n.status == "proposed").count(),
            ),
            None => (0, 0, 0),
        };
        Facts {
            documents: guide::count_documents(&folder),
            documents_confirmed: self.documents_confirmed,
            connected: self.claude_config.as_deref().is_some_and(ai::claude_connected),
            skipped_connect: self.skipped_connect,
            draft,
            course: self.session.is_some(),
            approved,
            pending,
            notes_pending,
            built: matches!(self.built, Some(Ok(_))),
        }
    }

    /// The step the guide is on.
    pub fn step(&mut self) -> Step {
        let facts = self.facts();
        guide::next_step(&facts)
    }

    /// Do what a menu entry says.
    pub fn perform(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::OpenCourse => self.choose_course(),
            Action::NewCourse => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.open(&folder.join("course.toml"));
                }
            }
            Action::OpenFolder => {
                if let Some(folder) = &self.folder {
                    open_path(folder);
                }
            }
            Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Action::OpenTab(label) => {
                self.open_tab(label);
                if label == "Revisión" {
                    self.review.proposals = None;
                }
            }
            Action::ConnectAi => self.connect_open = true,
            Action::SkipConnect => self.skipped_connect = true,
            Action::ShowGuide => self.guide_view = true,
            Action::Home => {
                self.session = None;
                self.folder = None;
                self.draft = None;
                self.error = None;
                self.review = Review::default();
                self.built = None;
                self.guide_view = true;
                self.skipped_connect = false;
                self.guide_message = None;
            }
            Action::ConnectClaude => {
                self.connect_message = Some(match &self.claude_config {
                    Some(file) => ai::connect_claude_desktop(file, &ai::mcp_program()),
                    None => Err("No encuentro Claude Desktop en este equipo. Instálalo desde claude.com/download, ábrelo una vez y vuelve a pulsar el botón.".into()),
                });
            }
            Action::CheckUpdates => {
                if let Some((url, current)) = self.update_source.clone() {
                    self.updates = Updates::check(url, current);
                    self.manual_check = true;
                    self.update_note = None;
                }
            }
            Action::ToggleUpdates => {
                self.updates_on = !self.updates_on;
                if let Some(dir) = &self.config_dir {
                    crate::settings::set_updates_enabled(dir, self.updates_on);
                }
            }
            Action::About => self.about_open = true,
            Action::Guide => ctx.open_url(egui::OpenUrl::new_tab(GUIDE_URL)),
            Action::Downloads => ctx.open_url(egui::OpenUrl::new_tab(DOWNLOADS_URL)),
        }
    }

    /// Whether the professor allows looking for updates.
    pub fn updates_enabled(&self) -> bool {
        self.updates_on
    }

    /// True when a course folder is open but has no `course.toml` yet.
    pub fn waiting_for_course(&self) -> bool {
        self.session.is_none() && self.folder.is_some()
    }

    /// Look at the files now instead of waiting for the next two-second check.
    pub fn force_poll(&mut self) {
        self.last_poll = std::time::Instant::now() - std::time::Duration::from_secs(3);
        self.poll_files();
    }

    /// The error banner, if any.
    pub fn error_text(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Check and build the open course; the result shows in the Construir tab.
    pub fn build_course(&mut self) {
        self.built = self.session.as_mut().map(Session::build);
    }

    fn choose_course(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("Curso", &["toml"]).pick_file() {
            self.open(&path);
        }
    }

    /// Go to the Preguntas tab with question `n` selected.
    pub fn open_question(&mut self, n: u32) {
        self.guide_view = false;
        self.tab = Tab::Preguntas;
        self.selected = Some(n);
    }

    /// Go to the tab with this label (`Revisión`, `Construir`…); unknown labels change nothing.
    pub fn open_tab(&mut self, label: &str) {
        if let Some((tab, _)) = Tab::ALL.iter().find(|(_, l)| *l == label) {
            self.guide_view = false;
            self.tab = *tab;
        }
    }

    /// A folder with no `course.toml`: nothing to review yet, but an AI can draft the course there.
    fn open_without_course(&mut self, folder: &std::path::Path) {
        self.session = None;
        self.full_session = None;
        self.error = None;
        self.sources = None;
        self.sources_pending = None;
        self.review = Review::default();
        self.built = None;
        self.watch(folder);
    }

    fn watch(&mut self, folder: &std::path::Path) {
        self.folder = Some(folder.to_path_buf());
        self.documents_confirmed = guide::count_documents(folder) > 0;
        if let Some(dir) = &self.config_dir {
            moodle_craft_infrastructure::save_current_course(dir, &folder.join("course.toml"));
        }
        self.draft = None;
        self.stamp = ai::stamp(folder);
        self.last_poll = std::time::Instant::now();
    }

    /// Every two seconds: did an AI (or anyone) change the course, the draft or the proposals?
    fn poll_files(&mut self) {
        let Some(folder) = self.folder.clone() else { return };
        if self.last_poll.elapsed() < std::time::Duration::from_secs(2) {
            return;
        }
        self.last_poll = std::time::Instant::now();
        let course_toml = folder.join("course.toml");
        // a document she just added is a source of the course from now on, with no new draft to accept
        if !moodle_craft_infrastructure::register_new_sources(&course_toml, &moodle_craft_infrastructure::today()).is_empty() && self.session.is_some() {
            return self.open(&course_toml);
        }
        let now = ai::stamp(&folder);
        if now == self.stamp {
            return;
        }
        self.stamp = now;
        self.draft = None;
        self.review.proposals = None;
        self.review.notes = None;
        if self.session.is_none() && folder.join("course.toml").is_file() {
            self.open(&folder.join("course.toml"));
        }
    }

    fn open(&mut self, path: &std::path::Path) {
        let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
        if !path.is_file() && path.file_name().is_some_and(|n| n == "course.toml") && folder.is_dir() {
            return self.open_without_course(folder);
        }
        match Session::open(path, false) {
            Ok(session) => {
                let (sender, receiver) = std::sync::mpsc::channel();
                let worker_path = path.to_path_buf();
                std::thread::spawn(move || {
                    let _ = sender.send(Session::open(&worker_path, true));
                });
                self.full_session = Some(receiver);
                if let Some(dir) = &self.config_dir {
                    crate::settings::save_last_course(dir, path);
                }
                self.session = Some(session);
                self.watch(folder);
                self.error = None;
                self.sources = None;
                self.sources_pending = None;
                self.filter = QuestionFilter::default();
                self.selected = None;
                self.review = Review::default();
                self.built = None;
            }
            Err(e) => self.error = Some(e),
        }
    }
}

fn green(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode { egui::Color32::from_rgb(90, 200, 110) } else { egui::Color32::from_rgb(20, 110, 40) }
}

fn red(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode { egui::Color32::from_rgb(255, 120, 110) } else { egui::Color32::from_rgb(180, 30, 30) }
}

fn amber(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode { egui::Color32::from_rgb(240, 180, 60) } else { egui::Color32::from_rgb(140, 85, 0) }
}

fn title(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(egui::RichText::new(text.into()).heading().strong());
}

/// The folder a person drops or picks: a folder means the `course.toml` inside it.
pub fn course_file(path: &std::path::Path) -> PathBuf {
    if path.is_dir() { path.join("course.toml") } else { path.to_path_buf() }
}

/// Sizes and contrast for a professor reading for hours: body 15, titles 22, text at least 7:1 in both themes.
pub fn apply_style(ctx: &egui::Context) {
    use egui::{FontFamily::Proportional, FontId, TextStyle};
    let sizes = [(TextStyle::Body, 15.0), (TextStyle::Button, 15.0), (TextStyle::Heading, 22.0), (TextStyle::Small, 13.0)];
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.style_mut_of(theme, |style| {
            for (text_style, size) in &sizes {
                style.text_styles.insert(text_style.clone(), FontId::new(*size, Proportional));
            }
            let text = if theme == egui::Theme::Dark { egui::Color32::from_gray(225) } else { egui::Color32::from_gray(25) };
            style.visuals.widgets.noninteractive.fg_stroke.color = text;
            // Calmer shape: more air, rounder corners, one blue accent whose white text has more than 7:1.
            style.spacing.item_spacing = egui::vec2(10.0, 8.0);
            style.spacing.button_padding = egui::vec2(12.0, 6.0);
            style.spacing.interact_size.y = 30.0;
            style.spacing.menu_margin = egui::Margin::same(8);
            let corners = egui::CornerRadius::same(6);
            let widgets = &mut style.visuals.widgets;
            for w in [&mut widgets.noninteractive, &mut widgets.inactive, &mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
                w.corner_radius = corners;
            }
            style.visuals.menu_corner_radius = corners;
            style.visuals.selection.bg_fill = egui::Color32::from_rgb(30, 80, 190);
            style.visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
            style.visuals.hyperlink_color = if theme == egui::Theme::Dark { egui::Color32::from_rgb(140, 180, 255) } else { egui::Color32::from_rgb(20, 70, 180) };
        });
    }
}

pub fn draw(app: &mut App, ui: &mut egui::Ui) {
    let dropped: Vec<PathBuf> = ui.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
    match dropped.as_slice() {
        [] => {}
        // A folder or a course file: open that course.
        [one] if one.is_dir() || one.extension().is_some_and(|e| e == "toml") => app.open(&course_file(one)),
        // Documents: into the open course.
        files => {
            if app.add_documents(files) == 0 && app.folder.is_none() {
                app.guide_message = Some("Primero crea un curso o abre uno que ya tengas; después suelta aquí tus documentos.".into());
            } else if let Some(why) = guide::rejection_message(files) {
                app.guide_message = Some(why);
            }
        }
    }
    let mut action: Option<Action> = None;
    if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O)) {
        action = Some(Action::OpenCourse);
    }
    if app.session.is_some() {
        let keys = [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5];
        for (key, (_, label)) in keys.into_iter().zip(Tab::ALL) {
            if ui.input(|i| i.modifiers.command && i.key_pressed(key)) {
                action = Some(Action::OpenTab(label));
            }
        }
    }
    if let Some(receiver) = &app.full_session {
        match receiver.try_recv() {
            Ok(full) => {
                app.full_session = None;
                match full {
                    Ok(session) => app.session = Some(session),
                    Err(e) => app.error = Some(e),
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                app.full_session = None;
                app.error = Some("No se han podido leer las fuentes del curso.".into());
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }
    if app.full_session.is_some() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    app.updates.poll();
    if app.updates.busy() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
    }
    if *app.updates.poll() == UpdateState::Closing {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
    if app.manual_check && !app.updates.busy() {
        app.manual_check = false;
        if *app.updates.poll() == UpdateState::Idle {
            app.update_note = Some("No hay una versión nueva (o no he podido consultar GitHub).".into());
        }
    }
    app.poll_files();
    if app.folder.is_some() {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
    }
    egui::Panel::top("menu").show(ui, |ui| {
        if let Some(chosen) = menu_bar(ui, app.session.is_some(), app.folder.is_some(), app.updates_on) {
            action = Some(chosen);
        }
    });
    if app.session.is_some() && !app.guide_view {
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                for (tab, label) in Tab::ALL {
                    if ui.selectable_value(&mut app.tab, tab, egui::RichText::new(label).size(16.0)).clicked() && tab == Tab::Revision {
                        app.review.proposals = None;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("← Volver a la guía").clicked() {
                        action = Some(Action::ShowGuide);
                    }
                });
            });
        });
    }
    egui::Panel::bottom("status").show(ui, |ui| {
        ui.horizontal(|ui| {
            if let Some(note) = &app.update_note {
                ui.label(note);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak(format!("Moodle Craft {}", env!("CARGO_PKG_VERSION")));
            });
        });
    });
    update_banner(ui, &mut app.updates);
    if app.session.is_some() && app.guide_view && !app.review.name.trim().is_empty() && matches!(app.step(), Step::ReviewQuestions(_) | Step::ReviewNotes(_)) {
        egui::Panel::bottom("review_actions").show(ui, |ui| guide_view::review_actions(ui, app));
    }
    let mut build_clicked = false;
    let mut reopen: Option<PathBuf> = None;
    egui::CentralPanel::default().show(ui, |ui| {
        if let Some(error) = &app.error {
            ui.colored_label(red(ui), error);
        }
        if app.session.is_none() || app.guide_view {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let out = guide_view::show(ui, app);
                if out.action.is_some() {
                    action = out.action;
                }
                reopen = out.reopen;
                build_clicked = out.build;
            });
            return;
        }
        let Some(session) = &mut app.session else { return };
        match app.tab {
            Tab::Curso => {
                course_tab(ui, session, app.full_session.is_some(), matches!(app.draft, Some(Some(_))));
            }
            Tab::Construir => build_clicked = build_tab(ui, &app.built),
            Tab::Revision => {
                if let Some(folder) = app.folder.clone()
                    && let Some(done) = draft_block(ui, &folder, &mut app.draft, &mut app.review)
                {
                    app.draft = None;
                    if done {
                        reopen = Some(folder.join("course.toml"));
                    }
                }
                review_tab(ui, session, &mut app.review, &mut app.sources)
            }
            Tab::Preguntas => questions_tab(ui, session, &mut app.filter, &mut app.selected),
            Tab::Fuentes => sources_tab(ui, session, &mut app.sources, &mut app.sources_pending),
        }
    });
    about_window(ui.ctx(), &mut app.about_open);
    if connect_window(ui.ctx(), &mut app.connect_open, &app.connect_message) {
        action = Some(Action::ConnectClaude);
    }
    if let Some(action) = action {
        let ctx = ui.ctx().clone();
        app.perform(&ctx, action);
    }
    if let Some(path) = reopen {
        app.open(&path);
    }
    if build_clicked {
        app.build_course();
    }
}

fn course_tab(ui: &mut egui::Ui, session: &Session, reading: bool, draft_waiting: bool) {
    let summary = session.summary();
    title(ui, summary.name.clone());
    let (mark, color) = if summary.errors == 0 { ("Correcto", green(ui)) } else { ("Con errores", red(ui)) };
    ui.horizontal(|ui| {
        ui.colored_label(color, egui::RichText::new(mark).strong());
        ui.label(format!("{} puntos en total", summary.total_points));
        ui.label(format!("· {} error(es) · {} aviso(s)", summary.errors, summary.warnings));
    });
    if draft_waiting {
        ui.colored_label(amber(ui), "Hay un borrador del curso pendiente de revisión (pestaña Revisión).");
    }
    if reading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Leyendo fuentes para completar la revisión…");
        });
    }
    ui.add_space(8.0);
    egui::Grid::new("modules").striped(true).show(ui, |ui| {
        for head in ["Módulo", "Puntos", "Horas", "Unidades"] {
            ui.strong(head);
        }
        ui.end_row();
        for m in &summary.modules {
            ui.label(&m.name);
            ui.label(&m.points);
            ui.label(&m.hours);
            ui.label(m.units.to_string());
            ui.end_row();
        }
    });
    egui::ScrollArea::vertical().show(ui, |ui| {
        for issue in session.issues() {
            let color = if issue.level == Level::Error { red(ui) } else { amber(ui) };
            ui.colored_label(color, issue.text);
        }
    });
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        draw(self, ui);
    }
}

/// «Hay una versión nueva» with its button; nothing at all while there is none.
fn update_banner(ui: &mut egui::Ui, updates: &mut Updates) {
    let state = updates.poll().clone();
    let (text, release) = match &state {
        UpdateState::Available(r) => (format!("Hay una versión nueva ({}).", r.version), Some(r.clone())),
        UpdateState::Downloading => ("Descargando la versión nueva…".to_string(), None),
        UpdateState::Failed(reason) => (reason.clone(), None),
        _ => return,
    };
    let failed = matches!(state, UpdateState::Failed(_));
    egui::Panel::top("update").show(ui, |ui| {
        ui.horizontal(|ui| {
            if failed {
                ui.colored_label(red(ui), text);
            } else {
                ui.colored_label(amber(ui), text);
            }
            if let Some(release) = release {
                if cfg!(windows) && release.asset_url.is_some() {
                    if ui.button("Actualizar ahora").on_hover_text("Descarga el instalador, lo comprueba y lo ejecuta").clicked() {
                        updates.install();
                    }
                } else if ui.button("Abrir la página de descarga").clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(release.url));
                }
            } else if matches!(state, UpdateState::Downloading) {
                ui.spinner();
            }
        });
    });
}

fn app_error_row(ui: &mut egui::Ui) {
    ui.colored_label(red(ui), "No se han podido leer las fuentes. Cierra y vuelve a abrir el curso.");
}

fn sources_tab(
    ui: &mut egui::Ui,
    session: &Session,
    sources: &mut Option<Vec<SourceRow>>,
    pending: &mut Option<Receiver<Vec<SourceRow>>>,
) {
    if sources.is_none() {
        let receiver = pending.get_or_insert_with(|| session.sources_in_background());
        match receiver.try_recv() {
            Ok(rows) => {
                *sources = Some(rows);
                *pending = None;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                // the worker died: say so instead of spinning forever
                *pending = None;
                *sources = Some(Vec::new());
                app_error_row(ui);
                return;
            }
            Err(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Leyendo fuentes…");
                });
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                return;
            }
        }
    }
    let Some(rows) = sources.as_ref() else { return };
    egui::ScrollArea::vertical().show(ui, |ui| {
        for row in rows {
            let title = format!("{} · {} ({})", row.id, row.file, row.status);
            egui::CollapsingHeader::new(title).id_salt(&row.id).show(ui, |ui| {
                if let Some(note) = &row.note {
                    ui.label(note);
                }
                match &row.outcome {
                    Err(reason) => {
                        ui.colored_label(red(ui), reason);
                    }
                    Ok(places) => {
                        for place in places {
                            ui.horizontal_wrapped(|ui| {
                                ui.strong(&place.label);
                                ui.label(&place.preview);
                            });
                        }
                    }
                }
            });
        }
    });
}

const YELLOW: egui::Color32 = egui::Color32::from_rgb(250, 220, 90);

fn questions_tab(ui: &mut egui::Ui, session: &Session, filter: &mut QuestionFilter, selected: &mut Option<u32>) {
    let rows = session.questions(filter);
    egui::Panel::left("question_list").default_size(340.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("Buscar");
            ui.text_edit_singleline(&mut filter.text);
        });
        ui.horizontal(|ui| {
            choice(ui, "Unidad", &mut filter.unit, session.unit_ids().into_iter().map(|u| (u.clone(), u)).collect());
            let kinds = [("normal", "Con fuente"), ("original", "Original"), ("absent", "Ausente"), ("deprecated", "Derogada")];
            choice(ui, "Tipo", &mut filter.kind, kinds.iter().map(|(k, l)| (k.to_string(), l.to_string())).collect());
        });
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for q in &rows {
                let sourceless = !q.has_source && q.kind != "absent";
                let text = egui::RichText::new(format!("{}. {}", q.n, short(&q.prompt)));
                let text = if sourceless { text.color(red(ui)) } else { text };
                if ui.selectable_label(*selected == Some(q.n), text).clicked() {
                    *selected = Some(q.n);
                }
            }
            if rows.is_empty() {
                ui.label("Ninguna pregunta coincide.");
            }
        });
    });
    egui::CentralPanel::default().show(ui, |ui| match rows.iter().find(|q| Some(q.n) == *selected) {
        Some(q) => question_detail(ui, q),
        None => {
            ui.label("Elige una pregunta de la lista.");
        }
    });
}

fn short(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > 60 { format!("{}…", line.chars().take(60).collect::<String>()) } else { line }
}

fn choice(ui: &mut egui::Ui, label: &str, value: &mut Option<String>, options: Vec<(String, String)>) {
    let shown = options.iter().find(|(k, _)| Some(k) == value.as_ref()).map_or("Todas", |(_, l)| l.as_str()).to_string();
    egui::ComboBox::from_label(label).selected_text(shown).show_ui(ui, |ui| {
        ui.selectable_value(value, None, "Todas");
        for (key, text) in options {
            ui.selectable_value(value, Some(key), text);
        }
    });
}

pub(crate) fn question_detail(ui: &mut egui::Ui, q: &QuestionRow) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        title(ui, format!("Pregunta {} · {}", q.n, q.kind_label));
        ui.label(format!("Unidad {} · {}", q.unit, q.origin));
        if !q.has_source {
            let why = if q.kind == "absent" {
                "La respuesta no está en las fuentes (así se ha declarado)."
            } else {
                "Sin fuente: la respuesta la revisa una persona, no una cita."
            };
            ui.colored_label(if q.kind == "absent" { amber(ui) } else { red(ui) }, egui::RichText::new(why).strong());
        }
        ui.add_space(6.0);
        ui.label(&q.prompt);
        ui.add_space(6.0);
        ui.strong("Respuesta esperada");
        ui.label(&q.answer);
        for c in &q.citations {
            ui.add_space(8.0);
            citation_view(ui, c);
        }
    });
}

pub(crate) fn citation_view(ui: &mut egui::Ui, c: &Citation) {
    ui.strong(format!("{} de {}", c.label, c.source));
    if c.hit.is_empty() && c.before.is_empty() {
        if let Some(note) = &c.note {
            ui.colored_label(red(ui), note);
        }
        return;
    }
    let mut job = egui::text::LayoutJob::default();
    let normal = egui::TextFormat { color: ui.visuals().text_color(), ..Default::default() };
    let hit = egui::TextFormat { color: egui::Color32::BLACK, background: YELLOW, ..Default::default() };
    job.append(&c.before, 0.0, normal.clone());
    job.append(&c.hit, 0.0, hit);
    job.append(&c.after, 0.0, normal);
    job.wrap.max_width = ui.available_width();
    ui.label(job);
    if c.hit.is_empty() {
        ui.colored_label(amber(ui), "El fragmento citado no aparece en este apartado.");
    }
    if let Some(note) = &c.note {
        ui.label(note);
    }
}

fn review_tab(ui: &mut egui::Ui, session: &mut Session, review: &mut Review, sources: &mut Option<Vec<SourceRow>>) {
    if review.proposals.is_none() {
        review.proposals = Some(session.proposals());
    }
    let rows = review.proposals.take().unwrap_or_default();
    let mut act: Option<(std::path::PathBuf, bool)> = None;
    let mut refresh = false;
    egui::Panel::left("proposal_list").default_size(300.0).show(ui, |ui| {
        refresh = ui.button("Actualizar").clicked();
        ui.separator();
        if rows.is_empty() {
            ui.label("No hay propuestas en la carpeta «proposals» del curso.");
        }
        for p in &rows {
            let label = format!("{} · {}", p.id, p.status_label);
            if ui.selectable_label(review.selected.as_ref() == Some(&p.file), label).clicked() {
                review.selected = Some(p.file.clone());
                review.message = None;
            }
        }
    });
    egui::CentralPanel::default().show(ui, |ui| {
        let Some(p) = rows.iter().find(|p| review.selected.as_ref() == Some(&p.file)) else {
            ui.label("Elige una propuesta de la lista.");
            return;
        };
        ui.label(format!("Propuesta {} · redactada por {} · entrada: {}", p.id, p.model, p.input));
        ui.horizontal(|ui| {
            ui.label("Tu nombre");
            ui.text_edit_singleline(&mut review.name);
        });
        let waiting = p.status == "proposed";
        let named = !review.name.trim().is_empty();
        ui.horizontal(|ui| {
            if ui.add_enabled(waiting && named && p.problem.is_none(), egui::Button::new("Aprobar")).clicked() {
                act = Some((p.file.clone(), true));
            }
            if ui.add_enabled(waiting && named, egui::Button::new("Rechazar")).clicked() {
                act = Some((p.file.clone(), false));
            }
        });
        if waiting && !named {
            ui.label("Escribe tu nombre para poder aprobar o rechazar.");
        }
        if let Some(problem) = &p.problem {
            ui.colored_label(red(ui), problem);
        }
        match &review.message {
            Some(Ok(text)) => ui.colored_label(green(ui), text),
            Some(Err(text)) => ui.colored_label(red(ui), text),
            None => ui.label(""),
        };
        ui.separator();
        match &p.question {
            Some(q) => question_detail(ui, q),
            None => {
                ui.label("No se puede mostrar esta propuesta.");
            }
        }
    });
    review.proposals = if refresh { None } else { Some(rows) };
    if let Some((file, approve)) = act {
        let result = if approve { session.approve(&file, &review.name) } else { session.reject(&file, &review.name) };
        review.message = Some(result.map(|()| if approve { "Pregunta añadida al curso.".into() } else { "Propuesta rechazada.".into() }));
        review.proposals = None;
        *sources = None;
    }
}

fn open_path(path: &std::path::Path) {
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let _ = std::process::Command::new(program).arg(path).spawn();
}

/// Draws the Construir tab; true when the button asks to build.
fn build_tab(ui: &mut egui::Ui, built: &Option<Result<BuildOutcome, String>>) -> bool {
    let clicked = ui.button(egui::RichText::new("Construir curso").size(20.0)).clicked();
    ui.add_space(8.0);
    match built {
        None => {
            ui.label("Comprueba el curso y crea el archivo para Moodle y el informe de revisión.");
        }
        Some(Err(error)) => {
            ui.colored_label(red(ui), error.as_str());
        }
        Some(Ok(done)) => {
            ui.colored_label(green(ui), egui::RichText::new("Curso construido.").strong());
            ui.label(format!("{} aviso(s) · {} pregunta(s) sin fuente", done.warnings, done.questions_without_source));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if let Some(folder) = done.mbz.parent()
                    && ui.button("Abrir carpeta").clicked()
                {
                    open_path(folder);
                }
                if ui.button("Abrir informe").clicked() {
                    open_path(&done.report);
                }
            });
            ui.add_space(6.0);
            ui.group(|ui| {
                ui.strong("Para cargarlo en Moodle");
                ui.label("En Moodle: Más > Reutilización de curso > Restaurar, y sube el archivo course.mbz.");
            });
            ui.add_space(6.0);
            ui.label(format!("course.mbz: {}", done.mbz.display()));
            ui.label(format!("report.md: {}", done.report.display()));
        }
    }
    clicked
}

/// The draft block: summary, findings and the buttons. `Some(true)` = accepted, `Some(false)` = discarded or failed (re-read).
fn draft_block(ui: &mut egui::Ui, folder: &std::path::Path, draft: &mut Option<Option<Result<DraftRow, String>>>, review: &mut Review) -> Option<bool> {
    let state = draft.get_or_insert_with(|| ai::read_draft(folder));
    let Some(read) = state else { return None };
    let mut outcome = None;
    ui.group(|ui| {
        ui.strong("Estructura del curso propuesta por Claude");
        match read {
            Err(reason) => {
                ui.colored_label(red(ui), reason.as_str());
            }
            Ok(row) => {
                ui.label(format!("{} · {} puntos", row.name, row.total_points));
                for m in &row.modules {
                    ui.label(format!("  {} · {} puntos · {} h · {} unidades", m.name, m.points, m.hours, m.units));
                }
                for issue in &row.issues {
                    ui.colored_label(if issue.level == Level::Error { red(ui) } else { amber(ui) }, &issue.text);
                }
                ui.horizontal(|ui| {
                    ui.label("Tu nombre");
                    ui.text_edit_singleline(&mut review.name);
                });
                let named = !review.name.trim().is_empty();
                ui.horizontal(|ui| {
                    if ui.add_enabled(named && row.errors == 0, egui::Button::new("Aceptar la estructura")).clicked() {
                        let result = ai::accept_draft(folder, &review.name);
                        outcome = Some(result.is_ok());
                        review.message = Some(result);
                    }
                    if ui.add_enabled(named, egui::Button::new("Descartar")).clicked() {
                        review.message = Some(ai::discard_draft(folder));
                        outcome = Some(false);
                    }
                });
                if !named {
                    ui.label("Escribe tu nombre para poder aceptar o descartar.");
                } else if row.errors > 0 {
                    ui.label("Hay errores: Claude debe corregirlos antes de que puedas aceptarla.");
                }
            }
        }
        match &review.message {
            Some(Ok(text)) => ui.colored_label(green(ui), text.as_str()),
            Some(Err(text)) => ui.colored_label(red(ui), text.as_str()),
            None => ui.label(""),
        };
    });
    outcome
}

/// Plain steps for a professor; the JSON for other AI clients stays folded away.
fn connect_block(ui: &mut egui::Ui, message: &Option<Result<String, String>>) -> bool {
    let mut connect = false;
    ui.group(|ui| {
        ui.strong("Conectar una IA");
        ui.label("Una IA (Claude) puede leer tus documentos y preparar el curso por ti. Tú lo revisas y lo apruebas todo.");
        ui.add_space(4.0);
        ui.label("1. Instala Claude Desktop si no lo tienes y ábrelo una vez.");
        ui.horizontal(|ui| {
            ui.label("2. Solo la primera vez:");
            connect = ui.button("Conectar con Claude").clicked();
        });
        match message {
            Some(Ok(text)) => {
                ui.colored_label(green(ui), text);
            }
            Some(Err(text)) => {
                ui.colored_label(red(ui), text);
            }
            None => {}
        }
        ui.label("3. En Claude escribe: «Lee los documentos de la carpeta sources y prepara el curso».");
        ui.collapsing("Otros programas de IA (para técnicos)", |ui| {
            let program = ai::mcp_program();
            ui.label("Configuración para cualquier cliente MCP. El servidor trabaja con el curso que tengas abierto en esta ventana.");
            let mut snippet = ai::connect_snippet(&program);
            ui.add(egui::TextEdit::multiline(&mut snippet).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY).desired_rows(8));
            if ui.button("Copiar configuración").clicked() {
                ui.ctx().copy_text(snippet);
            }
        });
        if !ai::mcp_program().is_file() {
            ui.colored_label(amber(ui), format!("No encuentro {}; reinstala Moodle Craft.", ai::mcp_program().display()));
        }
    });
    connect
}

fn connect_window(ctx: &egui::Context, open: &mut bool, message: &Option<Result<String, String>>) -> bool {
    let mut connect = false;
    egui::Window::new("Conectar una IA").open(open).collapsible(false).default_width(520.0).show(ctx, |ui| connect = connect_block(ui, message));
    connect
}

fn about_window(ctx: &egui::Context, open: &mut bool) {
    egui::Window::new("Acerca de Moodle Craft").open(open).collapsible(false).resizable(false).show(ctx, |ui| {
        ui.label(egui::RichText::new(format!("Moodle Craft {}", env!("CARGO_PKG_VERSION"))).heading().strong());
        ui.label("Prepara cursos de Moodle con un banco de preguntas verificable contra los documentos del curso.");
        ui.add_space(6.0);
        ui.label("Moodle Craft no envía nada del curso a ningún sitio. Lo único que consulta en internet, si lo permites, es cuál es la última versión (a github.com).");
        ui.add_space(6.0);
        ui.hyperlink_to("Código y descargas", DOWNLOADS_URL);
    });
}

/// The menu bar; the entry the person chose, if any.
fn menu_bar(ui: &mut egui::Ui, has_course: bool, has_folder: bool, updates_on: bool) -> Option<Action> {
    let mut chosen = None;
    let mut entry = |ui: &mut egui::Ui, text: &str, shortcut: &str, enabled: bool, action: Action| {
        let button = egui::Button::new(text).shortcut_text(shortcut);
        if ui.add_enabled(enabled, button).clicked() {
            chosen = Some(action);
            ui.close();
        }
    };
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("Archivo", |ui| {
            entry(ui, "Inicio", "", true, Action::Home);
            ui.separator();
            entry(ui, "Abrir curso…", "Ctrl+O", true, Action::OpenCourse);
            entry(ui, "Curso nuevo…", "", true, Action::NewCourse);
            entry(ui, "Abrir la carpeta del curso", "", has_folder, Action::OpenFolder);
            ui.separator();
            entry(ui, "Salir", "Alt+F4", true, Action::Quit);
        });
        ui.menu_button("Ver", |ui| {
            entry(ui, "Guía paso a paso", "", true, Action::ShowGuide);
            ui.separator();
            ui.weak("Vista detallada");
            for (n, (_, label)) in Tab::ALL.iter().enumerate() {
                entry(ui, label, &format!("Ctrl+{}", n + 1), has_course, Action::OpenTab(label));
            }
        });
        ui.menu_button("Herramientas", |ui| {
            entry(ui, "Conectar una IA…", "", true, Action::ConnectAi);
            ui.separator();
            entry(ui, "Buscar actualizaciones ahora", "", true, Action::CheckUpdates);
            let mark = if updates_on { "✔ Buscar actualizaciones al abrir" } else { "    Buscar actualizaciones al abrir" };
            entry(ui, mark, "", true, Action::ToggleUpdates);
        });
        ui.menu_button("Ayuda", |ui| {
            entry(ui, "Cómo se usa", "", true, Action::Guide);
            entry(ui, "Página de descargas", "", true, Action::Downloads);
            ui.separator();
            entry(ui, "Acerca de Moodle Craft", "", true, Action::About);
        });
    });
    chosen
}
