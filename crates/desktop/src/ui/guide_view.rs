//! The step-by-step screens: one task at a time, big text, one main button.

use eframe::egui;

use super::{amber, green, open_path, red, Action, App, Step};
use crate::guide;

const GUIDE_WIDTH: f32 = 760.0;
const SLOW_AFTER: std::time::Duration = std::time::Duration::from_secs(120);

#[derive(Default)]
pub(super) struct Out {
    pub action: Option<Action>,
    pub reopen: Option<std::path::PathBuf>,
    pub build: bool,
}

fn text(ui: &mut egui::Ui, t: impl Into<String>) {
    ui.label(egui::RichText::new(t.into()).size(18.0));
}

fn big_button(ui: &mut egui::Ui, label: &str) -> bool {
    ui.add(egui::Button::new(egui::RichText::new(label).size(20.0).strong()).min_size(egui::vec2(280.0, 46.0))).clicked()
}

pub(super) fn show(ui: &mut egui::Ui, app: &mut App) -> Out {
    let mut out = Out::default();
    ui.set_max_width(GUIDE_WIDTH);
    ui.add_space(12.0);
    let Some(folder) = app.folder.clone() else {
        home(ui, app, &mut out);
        return out;
    };
    let step = app.step();
    header(ui, app, step);
    match step {
        Step::Documents => documents(ui, app),
        Step::Connect => connect(ui, app, &mut out),
        Step::AskCourse | Step::AskQuestions => ask_claude(ui, app, step),
        Step::ReviewDraft => {
            text(ui, step.instruction());
            ui.add_space(8.0);
            if let Some(accepted) = super::draft_block(ui, &folder, &mut app.draft, &mut app.review) {
                out.reopen = accepted.then(|| folder.join("course.toml"));
                app.draft = None;
            }
        }
        Step::ReviewQuestions(waiting) => review_questions(ui, app, waiting),
        Step::ReviewNotes(waiting) => review_notes(ui, app, waiting),
        Step::Build => {
            text(ui, step.instruction());
            ui.add_space(12.0);
            if let Some(id) = &app.review.waiting_change {
                ui.add_space(8.0);
                ui.colored_label(amber(ui), format!("Has pedido un cambio de «{id}». Pégale a Claude el mensaje que he copiado; cuando te mande la nueva versión, aparecerá aquí para revisarla. Si no quieres esperar, crea el archivo ya."));
            }
            student_documents(ui, app);
            links_section(ui, app);
            ui.weak("¿Quieres apuntes de una unidad? Pídeselos a Claude con tus palabras, por ejemplo: «Escribe los apuntes de la unidad 1». Los revisarás aquí antes de que los vean tus alumnos.");
            out.build = big_button(ui, "Crear el archivo para Moodle");
            if let Some(Err(error)) = &app.built {
                ui.colored_label(red(ui), error.as_str());
            }
        }
        Step::Done => done(ui, app),
    }
    out
}

fn home(ui: &mut egui::Ui, app: &mut App, out: &mut Out) {
    ui.label(egui::RichText::new("Moodle Craft").size(34.0).strong());
    ui.add_space(6.0);
    text(ui, "Prepara tu curso de Moodle a partir de tus documentos. Una inteligencia artificial redacta el curso y las preguntas; tú lo revisas todo antes de que llegue a tus alumnos.");
    ui.add_space(6.0);
    ui.weak("Tus documentos se los enseñas a Claude desde tu propia cuenta de Claude. Esta aplicación no envía nada a ningún sitio (solo pregunta, sin datos tuyos, si hay una versión nueva) y no usa datos de alumnos.");
    ui.add_space(22.0);
    ui.label(egui::RichText::new("Nombre de tu curso").size(17.0));
    ui.add(egui::TextEdit::singleline(&mut app.new_course_name).font(egui::FontId::proportional(20.0)).desired_width(420.0).hint_text("Por ejemplo: Microeconomía"));
    ui.add_space(8.0);
    let named = !app.new_course_name.trim().is_empty();
    let create = ui.add_enabled(named, egui::Button::new(egui::RichText::new("Crear un curso a partir de mis documentos").size(20.0).strong()).min_size(egui::vec2(420.0, 52.0))).clicked();
    if create {
        let name = app.new_course_name.clone();
        match app.create_course(&name) {
            Ok(()) => {
                app.new_course_name.clear();
                app.guide_message = None;
            }
            Err(e) => app.guide_message = Some(e),
        }
    }
    if let Some(message) = &app.guide_message {
        ui.colored_label(red(ui), message.as_str());
    }
    ui.add_space(26.0);
    ui.separator();
    ui.add_space(6.0);
    if ui.button(egui::RichText::new("Abrir un curso que ya tengo").size(16.0)).clicked() {
        out.action = Some(Action::OpenCourse);
    }
}

fn header(ui: &mut egui::Ui, app: &mut App, step: Step) {
    let name = app.session.as_ref().map(|s| s.summary().name).or_else(|| app.folder.as_ref().and_then(|f| f.file_name()).map(|n| n.to_string_lossy().into_owned()));
    if let Some(name) = name {
        ui.weak(format!("Curso: {name}"));
    }
    ui.add(egui::ProgressBar::new(f32::from(step.number()) / f32::from(guide::STEPS)).desired_width(ui.available_width().min(GUIDE_WIDTH)).text(format!("Paso {} de {}", step.number(), guide::STEPS)));
    ui.add_space(6.0);
    ui.label(egui::RichText::new(step.title()).size(30.0).strong());
    ui.add_space(4.0);
    if step != Step::Documents
        && app.session.is_none()
        && let Some(folder) = app.folder.clone()
    {
        ui.horizontal(|ui| {
            ui.weak(format!("Documentos añadidos: {}", guide::count_documents(&folder)));
            if ui.small_button("Añadir más…").clicked() {
                pick_documents(app);
            }
        });
    }
    ui.add_space(8.0);
}

fn pick_documents(app: &mut App) {
    if let Some(files) = rfd::FileDialog::new().add_filter("Documentos", &["pdf", "docx", "pptx", "xlsx", "srt", "vtt", "md", "txt"]).pick_files() {
        let added = app.add_documents(&files);
        app.guide_message = Some(if added == 0 { "No he podido añadir esos archivos. Sirven PDF, Word, PowerPoint, Excel y transcripciones de vídeo.".into() } else { format!("He añadido {added} documento(s).") });
    }
}

fn documents(ui: &mut egui::Ui, app: &mut App) {
    text(ui, Step::Documents.instruction());
    ui.add_space(12.0);
    ui.group(|ui| {
        let height = if app.documents().is_empty() { 110.0 } else { 56.0 };
        ui.set_min_size(egui::vec2(ui.available_width().min(GUIDE_WIDTH - 20.0), height));
        ui.vertical_centered(|ui| {
            ui.add_space(if app.documents().is_empty() { 24.0 } else { 8.0 });
            let over = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
            let label = if over { "Suéltalos ahora" } else { "Suelta aquí tus documentos" };
            ui.label(egui::RichText::new(label).size(22.0).strong());
        });
    });
    ui.add_space(10.0);
    if big_button(ui, "Elegir documentos…") {
        pick_documents(app);
    }
    if let Some(message) = &app.guide_message {
        ui.add_space(6.0);
        ui.colored_label(amber(ui), message.as_str());
    }
    let files = app.folder.as_deref().map(guide::list_documents).unwrap_or_default();
    if files.is_empty() {
        return;
    }
    ui.add_space(14.0);
    ui.label(egui::RichText::new(format!("Documentos añadidos ({})", files.len())).size(18.0).strong());
    ui.weak("Marca solo lo que quieres que vean tus alumnos. Los demás documentos solo sirven para comprobar las preguntas.");
    ui.weak("Si tu asignatura tiene ficha o programa docente en la web de la universidad, copia el texto de cada pestaña (si no, al imprimir solo sale la abierta) en un documento de Word, añádelo aquí y marca «Es la guía docente».");
    let mut remove = None;
    let mut toggle = None;
    let mut syllabus = None;
    for file in &files {
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(&name).size(17.0));
            let mut visible = app.is_visible(&name);
            if ui.checkbox(&mut visible, "Se muestra a los alumnos").changed() {
                toggle = Some(name.clone());
            }
            let mut official = app.is_syllabus(&name);
            if ui.checkbox(&mut official, "Es la guía docente").changed() {
                syllabus = Some(name.clone());
            }
            if ui.small_button("Quitar").clicked() {
                remove = Some(file.clone());
            }
        });
    }
    if let Some(name) = toggle {
        app.toggle_visible(&name);
    }
    if let Some(name) = syllabus {
        app.toggle_syllabus(&name);
    }
    if let Some(file) = remove {
        app.remove_document(&file);
    }
    links_section(ui, app);
    ui.add_space(12.0);
    if big_button(ui, "Continuar") {
        app.confirm_documents();
        app.guide_message = None;
    }
}

/// Videos and web pages: a list with «Quitar» and two boxes to add one.
fn links_section(ui: &mut egui::Ui, app: &mut App) {
    ui.add_space(10.0);
    ui.label(egui::RichText::new("Enlaces de vídeo").size(18.0).strong());
    ui.weak("Pega la dirección de un vídeo (YouTube, Teams…) o de una página. Tus alumnos lo verán como un enlace del curso.");
    let mut remove = None;
    for link in app.links() {
        ui.horizontal(|ui| {
            ui.label(format!("{}  ", link.title));
            ui.weak(&link.url);
            if ui.small_button("Quitar").clicked() {
                remove = Some(link.url.clone());
            }
        });
    }
    if let Some(url) = remove {
        app.remove_link(&url);
    }
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut app.link_title).hint_text("Título (opcional)").desired_width(180.0));
        ui.add(egui::TextEdit::singleline(&mut app.link_url).hint_text("https://…").desired_width(260.0));
        if ui.button("Añadir enlace").clicked() {
            let (title, url) = (app.link_title.clone(), app.link_url.clone());
            match app.add_link(&title, &url) {
                Ok(()) => {
                    app.link_title.clear();
                    app.link_url.clear();
                    app.link_message = None;
                }
                Err(error) => app.link_message = Some(error),
            }
        }
    });
    if let Some(error) = &app.link_message {
        ui.colored_label(red(ui), error.as_str());
    }
    ui.add_space(8.0);
}

/// Which documents the students see: one checkbox each, and how many are marked.
fn student_documents(ui: &mut egui::Ui, app: &mut App) {
    let files = app.documents();
    if files.is_empty() {
        return;
    }
    ui.label(egui::RichText::new("Documentos para los alumnos").size(18.0).strong());
    ui.weak("Marca solo lo que quieres que vean tus alumnos. Los demás documentos solo sirven para comprobar las preguntas.");
    let mut toggle = None;
    for file in &files {
        let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let mut visible = app.is_visible(&name);
        if ui.checkbox(&mut visible, format!("{name}: Se muestra a los alumnos")).changed() {
            toggle = Some(name);
        }
    }
    if let Some(name) = toggle {
        app.toggle_visible(&name);
    }
    let shown = app.visible_count();
    ui.label(if shown == 0 { "Ningún documento irá a los alumnos.".to_string() } else { format!("{} para los alumnos.", plural(shown, "documento", "documentos")) });
    ui.add_space(8.0);
}

fn connect(ui: &mut egui::Ui, app: &mut App, out: &mut Out) {
    text(ui, Step::Connect.instruction());
    ui.add_space(6.0);
    text(ui, "Si todavía no tienes Claude Desktop, instálalo y ábrelo una vez antes de seguir.");
    ui.add_space(12.0);
    if big_button(ui, "Conectar con Claude") {
        out.action = Some(Action::ConnectClaude);
    }
    match &app.connect_message {
        Some(Ok(t)) => ui.colored_label(green(ui), t.as_str()),
        Some(Err(t)) => ui.colored_label(red(ui), t.as_str()),
        None => ui.label(""),
    };
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        if ui.button("Descargar Claude Desktop").clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab("https://claude.com/download"));
        }
        if ui.button("Uso otro programa de IA").clicked() {
            out.action = Some(Action::SkipConnect);
        }
    });
}

fn ask_claude(ui: &mut egui::Ui, app: &mut App, step: Step) {
    text(ui, step.instruction());
    ui.add_space(10.0);
    if let Some(phrase) = step.phrase() {
        ui.group(|ui| {
            ui.set_width(ui.available_width().min(GUIDE_WIDTH - 20.0));
            ui.label(egui::RichText::new(format!("«{phrase}»")).size(21.0).strong());
        });
        ui.add_space(6.0);
        if ui.button(egui::RichText::new("Copiar la frase").size(17.0)).clicked() {
            ui.ctx().copy_text(phrase.to_string());
        }
    }
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Antes de escribirle:").strong());
    text(ui, "• Si acabas de conectar Claude, ciérralo del todo (también el icono junto al reloj) y ábrelo de nuevo.");
    text(ui, "• Claude te preguntará si le dejas usar «Moodle Craft». Pulsa «Permitir» (o «Permitir siempre»).");
    let since = match app.waiting_since {
        Some((s, t)) if s == step => t,
        _ => {
            let now = std::time::Instant::now();
            app.waiting_since = Some((step, now));
            now
        }
    };
    ui.add_space(16.0);
    let (seen, note) = match app.claude_seen() {
        guide::ClaudeSeen::Nothing => ("Todavía no veo a Claude.", "Ciérralo del todo y ábrelo de nuevo."),
        guide::ClaudeSeen::Connected => ("Claude está conectado.", "Escríbele la frase de arriba."),
        guide::ClaudeSeen::Working => ("Claude está trabajando con Moodle Craft…", "Esta pantalla cambiará sola cuando termine."),
        guide::ClaudeSeen::Quiet(_) => ("Claude se conectó, pero lleva un rato sin hacer nada.", "Dile que continúe, o que lo vuelva a intentar."),
    };
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(egui::RichText::new(seen).size(17.0));
    });
    ui.weak(note);
    if since.elapsed() > SLOW_AFTER {
        ui.add_space(6.0);
        ui.colored_label(amber(ui), "Claude está tardando. Comprueba que has cerrado Claude del todo y lo has vuelto a abrir, y que le has escrito la frase de arriba.");
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
}

fn done(ui: &mut egui::Ui, app: &App) {
    text(ui, Step::Done.instruction());
    ui.add_space(8.0);
    if let Some(Ok(done)) = &app.built {
        let summary = format!("{} · {}", plural(done.warnings, "aviso", "avisos"), if done.questions_without_source == 0 { "todas las preguntas tienen documento de apoyo".to_string() } else { format!("{} sin documento de apoyo", plural(done.questions_without_source, "pregunta", "preguntas")) });
        let colour = if done.warnings == 0 && done.questions_without_source == 0 { green(ui) } else { amber(ui) };
        ui.colored_label(colour, summary);
        if done.warnings > 0 {
            ui.weak("Los avisos están en el informe: ábrelo antes de subir el curso.");
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if let Some(folder) = done.mbz.parent()
                && ui.button(egui::RichText::new("Abrir la carpeta del archivo").size(17.0)).clicked()
            {
                open_path(folder);
            }
            if ui.button(egui::RichText::new("Abrir el informe").size(17.0)).clicked() {
                open_path(&done.report);
            }
        });
        ui.add_space(10.0);
        ui.group(|ui| {
            ui.set_width(ui.available_width().min(GUIDE_WIDTH - 20.0));
            ui.label(egui::RichText::new("Cómo subirlo a Moodle").size(20.0).strong());
            text(ui, "1. Entra en tu curso de Moodle.");
            text(ui, "2. Ve a Más > Reutilización de curso > Restaurar.");
            text(ui, "3. Sube el archivo course.mbz y sigue los pasos de Moodle.");
        });
        ui.add_space(6.0);
        ui.weak(format!("course.mbz: {}", done.mbz.display()));
    }
}

/// Asks once for the name of the person who approves. `true` when it is known.
fn ask_reviewer(ui: &mut egui::Ui, app: &mut App) -> bool {
    if !app.review.name.trim().is_empty() {
        return true;
    }
    text(ui, "Antes de empezar, escribe tu nombre. Queda anotado como la persona que aprueba cada pregunta.");
    ui.add_space(8.0);
    let mut typed = app.review.name_input.clone();
    let field = ui.add(egui::TextEdit::singleline(&mut typed).font(egui::FontId::proportional(20.0)).desired_width(360.0).hint_text("Tu nombre"));
    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    app.type_reviewer(&typed);
    ui.add_space(6.0);
    if (big_button(ui, "Empezar") || enter) && !typed.trim().is_empty() {
        app.confirm_reviewer();
    }
    false
}

/// One question at a time: what it says, the passage it rests on, and four plain buttons.
fn review_questions(ui: &mut egui::Ui, app: &mut App, waiting: usize) {
    if !ask_reviewer(ui, app) {
        return;
    }
    app.review.waiting_change = None;
    let Some(current) = app.current_proposal() else { return };
    text(ui, "Lee la pregunta y el texto de tu documento en el que se apoya. Nada llega a tus alumnos hasta que la apruebes.");
    ui.add_space(4.0);
    ui.label(egui::RichText::new(format!("Pregunta {} de {}", app.review.reviewed + 1, app.review.reviewed + waiting)).size(17.0).strong());
    ui.add_space(8.0);
    ui.group(|ui| {
        ui.set_width(ui.available_width().min(GUIDE_WIDTH - 20.0));
        match &current.question {
            Some(q) => {
                ui.weak(format!("{} · unidad {}", q.kind_label, q.unit));
                if !q.has_source {
                    let why = if q.kind == "absent" { "Esta pregunta trata de algo que los documentos no dicen." } else { "Esta pregunta no se apoya en ningún documento: la respuesta la tienes que comprobar tú." };
                    ui.colored_label(amber(ui), why);
                }
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&q.prompt).size(20.0).strong());
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Respuesta esperada").strong());
                ui.label(egui::RichText::new(&q.answer).size(17.0));
                for c in &q.citations {
                    ui.add_space(8.0);
                    super::citation_view(ui, c);
                }
            }
            None => {
                ui.label("No se puede mostrar esta pregunta.");
            }
        }
    });
    if let Some(problem) = &current.problem {
        ui.add_space(6.0);
        ui.colored_label(red(ui), format!("Esta pregunta no se puede aprobar todavía: {problem}"));
    }
}

/// The notes Claude wrote: each section with the passages of her documents it rests on.
fn review_notes(ui: &mut egui::Ui, app: &mut App, waiting: usize) {
    if !ask_reviewer(ui, app) {
        return;
    }
    let Some(current) = app.current_notes() else { return };
    text(ui, "Lee los apuntes y, debajo de cada apartado, el texto de tu documento en el que se apoya. Tus alumnos los ven como un documento de Word y, si hay diapositivas, como una presentación, solo si los apruebas.");
    ui.add_space(4.0);
    ui.label(egui::RichText::new(format!("Apuntes: {} ({} por revisar)", current.title, waiting)).size(17.0).strong());
    ui.weak(format!("Unidad {}", current.unit));
    for (heading, body, bullets, citations) in &current.sections {
        ui.add_space(8.0);
        ui.group(|ui| {
            ui.set_width(ui.available_width().min(GUIDE_WIDTH - 20.0));
            ui.label(egui::RichText::new(heading).size(20.0).strong());
            ui.label(egui::RichText::new(body).size(17.0));
            if !bullets.is_empty() {
                ui.add_space(6.0);
                ui.weak("Diapositiva:");
                for b in bullets {
                    ui.label(egui::RichText::new(format!("•  {b}")).size(17.0));
                }
            }
            for c in citations {
                ui.add_space(8.0);
                super::citation_view(ui, c);
            }
        });
    }
    if let Some(problem) = &current.problem {
        ui.add_space(6.0);
        ui.colored_label(red(ui), format!("Estos apuntes no se pueden aprobar todavía: {problem}"));
    }
}

/// Two buttons pinned at the bottom for the notes: approve (Ctrl+Intro) or discard.
fn notes_actions(ui: &mut egui::Ui, app: &mut App) {
    let Some(current) = app.current_notes() else { return };
    ui.add_space(6.0);
    let (mut approve, mut discard) = (false, false);
    ui.horizontal_wrapped(|ui| {
        approve = ui.add_enabled(current.problem.is_none(), egui::Button::new(egui::RichText::new("Está bien  (Ctrl+Intro)").size(20.0).strong()).min_size(egui::vec2(260.0, 46.0))).clicked();
        ui.add_space(24.0);
        if ui.add(egui::Button::new(egui::RichText::new("Descartar").size(16.0).weak()).min_size(egui::vec2(0.0, 46.0))).clicked() {
            app.review.confirm_discard = true;
        }
    });
    if app.review.confirm_discard {
        ui.colored_label(red(ui), "¿Descartar estos apuntes? No se puede recuperar.");
        ui.horizontal(|ui| {
            discard = ui.button("Sí, descartar").clicked();
            if ui.button("No, volver").clicked() {
                app.review.confirm_discard = false;
            }
        });
    }
    if current.problem.is_none() && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) {
        approve = true;
    }
    match &app.review.message {
        Some(Ok(t)) => ui.colored_label(green(ui), t.as_str()),
        Some(Err(t)) => ui.colored_label(red(ui), t.as_str()),
        None => ui.label(""),
    };
    if approve {
        app.approve_current_notes();
    } else if discard {
        app.discard_current_notes();
    }
}

/// The four buttons (and what they open), pinned at the bottom of the window so they never scroll away.
pub(super) fn review_actions(ui: &mut egui::Ui, app: &mut App) {
    if matches!(app.step(), Step::ReviewNotes(_)) {
        return notes_actions(ui, app);
    }
    let Some(current) = app.current_proposal() else { return };
    ui.add_space(6.0);
    let (mut approve, mut discard, mut later, mut ask) = (false, false, false, false);
    ui.horizontal_wrapped(|ui| {
        approve = ui.add_enabled(current.problem.is_none(), egui::Button::new(egui::RichText::new("Está bien  (Ctrl+Intro)").size(20.0).strong()).min_size(egui::vec2(260.0, 46.0))).clicked();
        later = ui.add(egui::Button::new(egui::RichText::new("Dejar para luego").size(17.0)).min_size(egui::vec2(0.0, 46.0))).clicked();
        ask = ui.add(egui::Button::new(egui::RichText::new("Pedir un cambio…").size(17.0)).min_size(egui::vec2(0.0, 46.0))).clicked();
        ui.add_space(24.0);
        if ui.add(egui::Button::new(egui::RichText::new("Descartar").size(16.0).weak()).min_size(egui::vec2(0.0, 46.0))).clicked() {
            app.review.confirm_discard = true;
        }
    });
    if app.review.confirm_discard {
        ui.add_space(6.0);
        ui.colored_label(red(ui), "¿Descartar esta pregunta? No se puede recuperar.");
        ui.horizontal(|ui| {
            discard = ui.button("Sí, descartar").clicked();
            if ui.button("No, volver").clicked() {
                app.review.confirm_discard = false;
            }
        });
    }
    if ask {
        app.review.change = Some(String::new());
        app.review.confirm_discard = false;
    }
    let typing = app.review.change.is_some();
    if !typing && current.problem.is_none() && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) {
        approve = true;
    }
    let mut asked = None;
    if let Some(wanted) = &mut app.review.change {
        ui.add_space(8.0);
        ui.label("¿Qué hay que cambiar? Escríbelo con tus palabras; la pregunta se descarta y te preparo el mensaje para Claude.");
        ui.add(egui::TextEdit::multiline(wanted).desired_width(ui.available_width().min(GUIDE_WIDTH - 20.0)).desired_rows(3));
        if ui.add_enabled(!wanted.trim().is_empty(), egui::Button::new("Descartar y copiar el mensaje para Claude")).clicked() {
            asked = Some(wanted.clone());
        }
    }
    match &app.review.message {
        Some(Ok(t)) => ui.colored_label(green(ui), t.as_str()),
        Some(Err(t)) => ui.colored_label(red(ui), t.as_str()),
        None => ui.label(""),
    };
    if approve {
        app.approve_current();
    } else if discard {
        app.discard_current();
    } else if later {
        app.later_current();
    } else if let Some(wanted) = asked
        && let Some(message) = app.request_change(&wanted)
    {
        ui.ctx().copy_text(message);
        app.review.message = Some(Ok("Pregunta descartada. He copiado el mensaje: pégaselo a Claude.".into()));
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
