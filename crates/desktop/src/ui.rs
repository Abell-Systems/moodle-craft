//! Drawing only: everything shown comes from `model`.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use eframe::egui;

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
}

/// What the Revisión tab remembers: the proposals read from disk (refreshed on entering the tab and after each action).
#[derive(Default)]
struct Review {
    proposals: Option<Vec<ProposalRow>>,
    selected: Option<std::path::PathBuf>,
    name: String,
    message: Option<Result<String, String>>,
}

impl App {
    pub fn new(course: Option<PathBuf>) -> App {
        let mut app = App { session: None, error: None, tab: Tab::Curso, sources: None, sources_pending: None, filter: QuestionFilter::default(), selected: None, review: Review::default(), built: None, full_session: None };
        if let Some(path) = course {
            app.open(&path);
        }
        app
    }

    /// Go to the Preguntas tab with question `n` selected.
    pub fn open_question(&mut self, n: u32) {
        self.tab = Tab::Preguntas;
        self.selected = Some(n);
    }

    /// Go to the tab with this label (`Revisión`, `Construir`…); unknown labels change nothing.
    pub fn open_tab(&mut self, label: &str) {
        if let Some((tab, _)) = Tab::ALL.iter().find(|(_, l)| *l == label) {
            self.tab = *tab;
        }
    }

    fn open(&mut self, path: &std::path::Path) {
        match Session::open(path, false) {
            Ok(session) => {
                let (sender, receiver) = std::sync::mpsc::channel();
                let path = path.to_path_buf();
                std::thread::spawn(move || {
                    let _ = sender.send(Session::open(&path, true));
                });
                self.full_session = Some(receiver);
                self.session = Some(session);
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

const GREEN: egui::Color32 = egui::Color32::from_rgb(46, 160, 67);
const RED: egui::Color32 = egui::Color32::from_rgb(220, 70, 60);
const AMBER: egui::Color32 = egui::Color32::from_rgb(210, 150, 30);

pub fn draw(app: &mut App, ui: &mut egui::Ui) {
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
    egui::Panel::top("top").show(ui, |ui| {
        ui.horizontal(|ui| {
            if ui.button("Abrir curso…").clicked()
                && let Some(path) = rfd::FileDialog::new().add_filter("Curso", &["toml"]).pick_file()
            {
                app.open(&path);
            }
            ui.separator();
            for (tab, label) in Tab::ALL {
                if ui.selectable_value(&mut app.tab, tab, label).clicked() && tab == Tab::Revision {
                    app.review.proposals = None;
                }
            }
        });
    });
    egui::CentralPanel::default().show(ui, |ui| {
        if let Some(error) = &app.error {
            ui.colored_label(RED, error);
        }
        let Some(session) = &mut app.session else {
            ui.heading("Moodle Craft");
            ui.label("Pulsa «Abrir curso…» y elige el archivo course.toml de tu curso.");
            return;
        };
        match app.tab {
            Tab::Curso => course_tab(ui, session, app.full_session.is_some()),
            Tab::Construir => build_tab(ui, session, &mut app.built),
            Tab::Revision => review_tab(ui, session, &mut app.review, &mut app.sources),
            Tab::Preguntas => questions_tab(ui, session, &mut app.filter, &mut app.selected),
            Tab::Fuentes => sources_tab(ui, session, &mut app.sources, &mut app.sources_pending),
        }
    });
}

fn course_tab(ui: &mut egui::Ui, session: &Session, reading: bool) {
    let summary = session.summary();
    ui.heading(&summary.name);
    let (mark, color) = if summary.errors == 0 { ("Correcto", GREEN) } else { ("Con errores", RED) };
    ui.horizontal(|ui| {
        ui.colored_label(color, egui::RichText::new(mark).strong());
        ui.label(format!("{} puntos en total", summary.total_points));
        ui.label(format!("· {} error(es) · {} aviso(s)", summary.errors, summary.warnings));
    });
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
    ui.add_space(8.0);
    egui::ScrollArea::vertical().show(ui, |ui| {
        for issue in session.issues() {
            let color = if issue.level == Level::Error { RED } else { AMBER };
            ui.colored_label(color, issue.text);
        }
    });
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        draw(self, ui);
    }
}

fn app_error_row(ui: &mut egui::Ui) {
    ui.colored_label(RED, "No se han podido leer las fuentes. Cierra y vuelve a abrir el curso.");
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
                    ui.colored_label(egui::Color32::GRAY, note);
                }
                match &row.outcome {
                    Err(reason) => {
                        ui.colored_label(RED, reason);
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
                let text = if sourceless { text.color(RED) } else { text };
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
        ui.heading(format!("Pregunta {} · {}", q.n, q.kind_label));
        ui.label(format!("Unidad {} · {}", q.unit, q.origin));
        if !q.has_source {
            let why = if q.kind == "absent" {
                "La respuesta no está en las fuentes (así se ha declarado)."
            } else {
                "Sin fuente: la respuesta la revisa una persona, no una cita."
            };
            ui.colored_label(if q.kind == "absent" { AMBER } else { RED }, egui::RichText::new(why).strong());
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
            ui.colored_label(RED, note);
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
        ui.colored_label(AMBER, "El fragmento citado no aparece en este apartado.");
    }
    if let Some(note) = &c.note {
        ui.colored_label(egui::Color32::GRAY, note);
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
            let label = format!("{} · {}", p.id, p.status);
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
        ui.horizontal(|ui| {
            if ui.add_enabled(waiting && p.problem.is_none(), egui::Button::new("Aprobar")).clicked() {
                act = Some((p.file.clone(), true));
            }
            if ui.add_enabled(waiting, egui::Button::new("Rechazar")).clicked() {
                act = Some((p.file.clone(), false));
            }
        });
        if let Some(problem) = &p.problem {
            ui.colored_label(RED, problem);
        }
        match &review.message {
            Some(Ok(text)) => ui.colored_label(GREEN, text),
            Some(Err(text)) => ui.colored_label(RED, text),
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

fn open_folder(path: &std::path::Path) {
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let _ = std::process::Command::new(program).arg(path).spawn();
}

fn build_tab(ui: &mut egui::Ui, session: &mut Session, built: &mut Option<Result<BuildOutcome, String>>) {
    if ui.button(egui::RichText::new("Construir curso").size(20.0)).clicked() {
        *built = Some(session.build());
    }
    ui.add_space(8.0);
    match built {
        None => {
            ui.label("Comprueba el curso y crea el archivo para Moodle y el informe de revisión.");
        }
        Some(Err(error)) => {
            ui.colored_label(RED, error.as_str());
        }
        Some(Ok(done)) => {
            ui.colored_label(GREEN, egui::RichText::new("Curso construido.").strong());
            ui.label(format!("Archivo para Moodle: {}", done.mbz.display()));
            ui.label(format!("Informe: {}", done.report.display()));
            if done.questions_without_source > 0 {
                ui.colored_label(AMBER, format!("{} pregunta(s) sin fuente: las revisa una persona.", done.questions_without_source));
            }
            if done.warnings > 0 {
                ui.colored_label(AMBER, format!("{} aviso(s) en el informe.", done.warnings));
            }
            if let Some(folder) = done.mbz.parent()
                && ui.button("Abrir carpeta").clicked()
            {
                open_folder(folder);
            }
            ui.label("Para cargarlo en Moodle: Administración del curso > Restaurar > sube course.mbz.");
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(&done.report_text);
            });
        }
    }
}
