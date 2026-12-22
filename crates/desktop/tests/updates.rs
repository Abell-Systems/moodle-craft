#[path = "../../infrastructure/tests/common/http.rs"]
mod http;

use std::time::{Duration, Instant};

use eframe::egui;
use http::Server;
use moodle_craft_application::asset_name;
use moodle_craft_desktop::settings::{set_updates_enabled, updates_enabled};
use moodle_craft_desktop::ui::{draw, App};
use moodle_craft_desktop::updates::{UpdateState, Updates};

fn server(tag: &'static str, installer_digest: &str) -> Server {
    let digest = installer_digest.to_string();
    Server::start(move |base| {
        let name = asset_name().unwrap_or("installer.bin");
        let json = format!(
            r#"{{"tag_name":"{tag}","html_url":"{base}/page","assets":[{{"name":"{name}","browser_download_url":"{base}/installer","digest":"sha256:{digest}"}}]}}"#
        );
        vec![("/latest", 200, json.into_bytes()), ("/installer", 200, b"bytes".to_vec())]
    })
}

fn wait_until(updates: &mut Updates, done: impl Fn(&UpdateState) -> bool) -> UpdateState {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        let state = updates.poll().clone();
        if done(&state) {
            return state;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    updates.poll().clone()
}

fn shown_text(app: &mut App) -> String {
    let ctx = egui::Context::default();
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

const DIGEST: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn should_offer_the_release_when_a_newer_one_exists() {
    let s = server("v9.0.0", DIGEST);
    let mut updates = Updates::check(format!("{}/latest", s.base), "0.2.0".into());
    let state = wait_until(&mut updates, |s| matches!(s, UpdateState::Available(_)));
    assert!(matches!(&state, UpdateState::Available(r) if r.version == "9.0.0"), "{state:?}");
}

#[test]
fn should_stay_quiet_when_the_server_is_down() {
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/latest", closed.local_addr().unwrap());
    drop(closed);
    let mut updates = Updates::check(url, "0.2.0".into());
    assert_eq!(wait_until(&mut updates, |s| *s == UpdateState::Idle), UpdateState::Idle);
}

#[test]
fn should_show_the_banner_when_the_window_finds_a_newer_release() {
    let s = server("v9.0.0", DIGEST);
    let mut app = App::new(None).with_updates(Updates::check(format!("{}/latest", s.base), "0.2.0".into()));
    let start = Instant::now();
    let mut shown = String::new();
    while start.elapsed() < Duration::from_secs(5) && !shown.contains("versión nueva") {
        shown = shown_text(&mut app);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(shown.contains("Hay una versión nueva (9.0.0)"), "{shown}");
}

#[test]
fn should_not_contact_the_server_when_the_window_has_no_updater() {
    let s = server("v9.0.0", DIGEST);
    let mut app = App::new(None);
    shown_text(&mut app);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(s.hits(), 0);
}

#[test]
fn should_remember_that_checks_are_off() {
    let dir = tempfile::tempdir().unwrap();
    assert!(updates_enabled(dir.path()));
    set_updates_enabled(dir.path(), false);
    assert!(!updates_enabled(dir.path()));
    set_updates_enabled(dir.path(), true);
    assert!(updates_enabled(dir.path()));
}

#[test]
fn should_say_so_in_spanish_when_the_download_does_not_match_its_hash() {
    let s = server("v9.0.0", DIGEST);
    let mut updates = Updates::check(format!("{}/latest", s.base), "0.2.0".into());
    wait_until(&mut updates, |s| matches!(s, UpdateState::Available(_)));
    updates.install();
    let state = wait_until(&mut updates, |s| matches!(s, UpdateState::Failed(_)));
    assert!(matches!(&state, UpdateState::Failed(m) if m.contains("no coincide")), "{state:?}");
}
