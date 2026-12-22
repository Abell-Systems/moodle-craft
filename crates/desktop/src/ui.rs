//! Drawing only: everything shown comes from `model`.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use eframe::egui;

use crate::model::{Level, Session, SourceRow};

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
}

impl App {
    pub fn new(course: Option<PathBuf>) -> App {
        let mut app = App { session: None, error: None, tab: Tab::Curso, sources: None, sources_pending: None };
        if let Some(path) = course {
            app.open(&path);
        }
        app
    }

    fn open(&mut self, path: &std::path::Path) {
        match Session::open(path, true) {
            Ok(session) => {
                self.session = Some(session);
                self.error = None;
                self.sources = None;
                self.sources_pending = None;
            }
            Err(e) => self.error = Some(e),
        }
    }
}

const GREEN: egui::Color32 = egui::Color32::from_rgb(46, 160, 67);
const RED: egui::Color32 = egui::Color32::from_rgb(220, 70, 60);
const AMBER: egui::Color32 = egui::Color32::from_rgb(210, 150, 30);

pub fn draw(app: &mut App, ui: &mut egui::Ui) {
    egui::Panel::top("top").show(ui, |ui| {
        ui.horizontal(|ui| {
            if ui.button("Abrir curso…").clicked()
                && let Some(path) = rfd::FileDialog::new().add_filter("Curso", &["toml"]).pick_file()
            {
                app.open(&path);
            }
            ui.separator();
            for (tab, label) in Tab::ALL {
                ui.selectable_value(&mut app.tab, tab, label);
            }
        });
    });
    egui::CentralPanel::default().show(ui, |ui| {
        if let Some(error) = &app.error {
            ui.colored_label(RED, error);
        }
        let Some(session) = &app.session else {
            ui.heading("Moodle Craft");
            ui.label("Pulsa «Abrir curso…» y elige el archivo course.toml de tu curso.");
            return;
        };
        match app.tab {
            Tab::Curso => course_tab(ui, session),
            Tab::Fuentes => sources_tab(ui, session, &mut app.sources, &mut app.sources_pending),
            _ => {
                ui.label("Próximamente.");
            }
        }
    });
}

fn course_tab(ui: &mut egui::Ui, session: &Session) {
    let summary = session.summary();
    ui.heading(&summary.name);
    let (mark, color) = if summary.errors == 0 { ("Correcto", GREEN) } else { ("Con errores", RED) };
    ui.horizontal(|ui| {
        ui.colored_label(color, egui::RichText::new(mark).strong());
        ui.label(format!("{} puntos en total", summary.total_points));
        ui.label(format!("· {} error(es) · {} aviso(s)", summary.errors, summary.warnings));
    });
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
