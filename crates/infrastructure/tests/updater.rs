#[path = "common/http.rs"]
mod http;

use http::Server;
use moodle_craft_application::{asset_name, Release};
use moodle_craft_infrastructure::{download_verified, fetch_latest};
use sha2::{Digest, Sha256};

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Serves `/latest` (tag `tag`, installer digest `digest`) and the installer bytes at `/installer`.
fn server(tag: &'static str, installer: &'static [u8], digest: String) -> Server {
    Server::start(move |base| {
        let name = asset_name().unwrap_or("installer.bin");
        let json = format!(
            r#"{{"tag_name":"{tag}","html_url":"{base}/page","assets":[{{"name":"{name}","browser_download_url":"{base}/installer","digest":"sha256:{digest}"}}]}}"#
        );
        vec![("/latest", 200, json.into_bytes()), ("/installer", 200, installer.to_vec())]
    })
}

fn release_at(s: &Server, digest: Option<String>) -> Release {
    Release { version: "0.3.0".into(), url: format!("{}/page", s.base), asset_url: Some(format!("{}/installer", s.base)), sha256: digest }
}

#[test]
fn should_return_the_release_when_the_server_has_a_newer_one() {
    let s = server("v0.3.0", b"x", hex(b"x"));
    let r = fetch_latest(&format!("{}/latest", s.base), "0.2.0").expect("a newer release");
    assert_eq!(r.version, "0.3.0");
    assert_eq!(r.sha256.as_deref(), Some(hex(b"x").as_str()));
}

#[test]
fn should_return_none_when_the_release_is_not_newer() {
    let s = server("v0.2.0", b"x", hex(b"x"));
    assert!(fetch_latest(&format!("{}/latest", s.base), "0.2.0").is_none());
}

#[test]
fn should_return_none_when_the_server_is_down() {
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/latest", closed.local_addr().unwrap());
    drop(closed);
    assert!(fetch_latest(&url, "0.2.0").is_none());
}

#[test]
fn should_return_none_when_the_server_answers_403() {
    let s = Server::start(|_| vec![("/latest", 403, b"{\"message\":\"rate limit\"}".to_vec())]);
    assert!(fetch_latest(&format!("{}/latest", s.base), "0.2.0").is_none());
}

#[test]
fn should_save_the_installer_when_the_hash_matches() {
    let s = server("v0.3.0", b"installer bytes", hex(b"installer bytes"));
    let dir = tempfile::tempdir().unwrap();
    let path = download_verified(&release_at(&s, Some(hex(b"installer bytes"))), dir.path()).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"installer bytes");
}

#[test]
fn should_delete_the_file_and_refuse_when_the_hash_differs() {
    let s = server("v0.3.0", b"tampered", hex(b"original"));
    let dir = tempfile::tempdir().unwrap();
    let err = download_verified(&release_at(&s, Some(hex(b"original"))), dir.path()).unwrap_err();
    assert!(err.0.contains("no coincide"), "{}", err.0);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn should_refuse_when_the_release_has_no_digest() {
    let s = server("v0.3.0", b"x", hex(b"x"));
    let dir = tempfile::tempdir().unwrap();
    let err = download_verified(&release_at(&s, None), dir.path()).unwrap_err();
    assert!(err.0.contains("suma"), "{}", err.0);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn should_install_first_and_open_the_program_again_after_when_building_the_update_script() {
    let script = moodle_craft_infrastructure::update_script(std::path::Path::new(r"C:\t\a b.msi"), std::path::Path::new(r"C:\Program Files\Moodle Craft\moodle-craft.exe"));
    let install = script.find(r#"start /wait "" msiexec /i "C:\t\a b.msi" /passive"#).expect(&script);
    let reopen = script.find(r#"start "" "C:\Program Files\Moodle Craft\moodle-craft.exe""#).expect(&script);
    assert!(install < reopen, "{script}");
    assert!(script[install..reopen].contains(" & "), "the program must reopen even when the install was cancelled: {script}");
}

#[cfg(windows)]
#[test]
fn should_run_the_update_script_through_cmd_on_windows() {
    let (program, script) = moodle_craft_infrastructure::install_command(std::path::Path::new(r"C:\t\a b.msi"), std::path::Path::new(r"C:\x\app.exe")).unwrap();
    assert_eq!(program, "cmd");
    assert!(script.starts_with("/C "), "{script}");
}

#[cfg(not(windows))]
#[test]
fn should_offer_no_installer_command_on_linux() {
    assert!(moodle_craft_infrastructure::install_command(std::path::Path::new("/tmp/a.deb"), std::path::Path::new("/usr/bin/moodle-craft")).is_none());
    assert!(moodle_craft_infrastructure::run_installer(std::path::Path::new("/tmp/a.deb"), std::path::Path::new("/usr/bin/moodle-craft")).is_err());
}
