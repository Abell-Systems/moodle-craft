//! Drawing only: everything shown comes from `model`.

use std::path::PathBuf;

use eframe::egui;

use crate::model::{Level, Session};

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
}

impl App {
    pub fn new(course: Option<PathBuf>) -> App {
        let mut app = App { session: None, error: None, tab: Tab::Curso };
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
