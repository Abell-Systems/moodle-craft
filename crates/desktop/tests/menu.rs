#[path = "../../infrastructure/tests/common/http.rs"]
mod http;

use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui;
use http::Server;
use moodle_craft_desktop::settings::updates_enabled;
use moodle_craft_desktop::ui::{draw, Action, App};

fn mini() -> App {
    App::new(Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini/course.toml")))
}

fn shown_text(app: &mut App) -> String {
    // Two frames, like the real window: a new egui window measures itself in the first one.
    let ctx = egui::Context::default();
    ctx.run_ui(egui::RawInput::default(), |ui| draw(app, ui)).textures_delta.clear();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(app, ui));
    output.textures_delta.clear();
    output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::epaint::Shape::Text(t) => Some(t.galley.text().to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn act(app: &mut App, action: Action) {
    app.perform(&egui::Context::default(), action);
}

#[test]
fn should_show_the_four_menus_when_drawing_with_or_without_a_course() {
    for mut app in [mini(), App::new(None)] {
        let shown = shown_text(&mut app);
        for menu in ["Archivo", "Ver", "Herramientas", "Ayuda"] {
            assert!(shown.contains(menu), "{menu} missing in {shown}");
        }
    }
}

#[test]
fn should_show_the_version_in_the_status_bar_when_drawing() {
    let shown = shown_text(&mut App::new(None));
    assert!(shown.contains(&format!("Moodle Craft {}", env!("CARGO_PKG_VERSION"))), "{shown}");
}

#[test]
fn should_open_the_about_window_when_asked() {
    let mut app = mini();
    act(&mut app, Action::About);
    let shown = shown_text(&mut app);
    assert!(shown.contains("Acerca de Moodle Craft"), "{shown}");
    assert!(shown.contains("no envía nada del curso"), "{shown}");
}

#[test]
fn should_go_to_the_tab_when_asked_through_the_view_menu() {
    let mut app = mini();
    act(&mut app, Action::OpenTab("Construir"));
    assert!(shown_text(&mut app).contains("Construir curso"));
}

#[test]
fn should_save_the_setting_when_updates_are_toggled_from_the_menu() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = mini().with_config_dir(dir.path().to_path_buf());
    assert!(app.updates_enabled());
    act(&mut app, Action::ToggleUpdates);
    assert!(!app.updates_enabled());
    assert!(!updates_enabled(dir.path()));
    act(&mut app, Action::ToggleUpdates);
    assert!(updates_enabled(dir.path()));
}

#[test]
fn should_explain_the_connection_in_plain_words_with_one_button_when_asked() {
    for mut app in [mini(), App::new(None)] {
        act(&mut app, Action::ConnectAi);
        let shown = shown_text(&mut app);
        assert!(shown.contains("Conectar con Claude"), "{shown}");
        assert!(!shown.contains("mcpServers"), "the technical block stays hidden: {shown}");
    }
}

#[test]
fn should_connect_claude_desktop_from_the_button_and_say_to_restart_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("Claude").join("claude_desktop_config.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut app = mini().with_claude_config(Some(file.clone()));
    act(&mut app, Action::ConnectAi);
    act(&mut app, Action::ConnectClaude);
    assert!(std::fs::read_to_string(&file).unwrap().contains("moodle-craft"));
    assert!(shown_text(&mut app).contains("Cierra Claude"));
}

#[test]
fn should_say_claude_was_not_found_when_there_is_no_config_to_write_to() {
    let mut app = mini().with_claude_config(None);
    act(&mut app, Action::ConnectAi);
    act(&mut app, Action::ConnectClaude);
    assert!(shown_text(&mut app).contains("No encuentro Claude Desktop"));
}

#[test]
fn should_remember_the_open_course_for_the_ai_when_a_course_is_opened() {
    let config = tempfile::tempdir().unwrap();
    let app = mini().with_config_dir(config.path().to_path_buf());
    let saved = moodle_craft_infrastructure::current_course(config.path()).unwrap();
    assert!(saved.ends_with("mini/course.toml"), "{}", saved.display());
    drop(app);
}

fn release_server(tag: &'static str) -> Server {
    Server::start(move |base| {
        let json = format!(r#"{{"tag_name":"{tag}","html_url":"{base}/page","assets":[]}}"#);
        vec![("/latest", 200, json.into_bytes())]
    })
}

fn draw_until(app: &mut App, done: impl Fn(&str) -> bool) -> String {
    let start = Instant::now();
    loop {
        let shown = shown_text(app);
        if done(&shown) || start.elapsed() > Duration::from_secs(5) {
            return shown;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn should_say_there_is_nothing_newer_when_checked_by_hand_and_the_release_is_old() {
    let s = release_server("v0.0.1");
    let mut app = mini().with_update_source(format!("{}/latest", s.base), "0.3.3".into());
    act(&mut app, Action::CheckUpdates);
    let shown = draw_until(&mut app, |t| t.contains("No hay una versión nueva"));
    assert!(shown.contains("No hay una versión nueva"), "{shown}");
}

#[test]
fn should_show_the_banner_when_checked_by_hand_and_a_newer_release_exists() {
    let s = release_server("v9.0.0");
    let mut app = mini().with_update_source(format!("{}/latest", s.base), "0.3.3".into());
    act(&mut app, Action::CheckUpdates);
    let shown = draw_until(&mut app, |t| t.contains("Hay una versión nueva"));
    assert!(shown.contains("Hay una versión nueva (9.0.0)"), "{shown}");
}

#[test]
fn should_not_ask_the_network_when_checking_by_hand_without_an_update_source() {
    let mut app = mini();
    act(&mut app, Action::CheckUpdates);
    assert!(!shown_text(&mut app).contains("Hay una versión nueva"));
}
