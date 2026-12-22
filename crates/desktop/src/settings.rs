//! What the app remembers between runs: the last course, in the system's own config folder.

use std::path::{Path, PathBuf};

const FILE: &str = "last-course.txt";

/// `%APPDATA%\moodle-craft` on Windows, `$XDG_CONFIG_HOME/moodle-craft` or `~/.config/moodle-craft` elsewhere.
pub fn config_dir() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("APPDATA")
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    base.map(|b| b.join("moodle-craft"))
}

/// The course opened last time, if its file is still there.
pub fn last_course(config_dir: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(config_dir.join(FILE)).ok()?;
    let path = PathBuf::from(text.trim_end_matches(['\n', '\r']));
    path.is_file().then_some(path)
}

/// Best effort: failing to remember is never worth bothering the professor.
pub fn save_last_course(config_dir: &Path, course: &Path) {
    if std::fs::create_dir_all(config_dir).is_ok() {
        let _ = std::fs::write(config_dir.join(FILE), course.to_string_lossy().as_bytes());
    }
}

const NO_UPDATES: &str = "no-update-check";

/// Looking for updates is on unless the professor switched it off.
pub fn updates_enabled(config_dir: &Path) -> bool {
    !config_dir.join(NO_UPDATES).exists()
}

/// Best effort, like the rest of the settings.
pub fn set_updates_enabled(config_dir: &Path, on: bool) {
    if on {
        let _ = std::fs::remove_file(config_dir.join(NO_UPDATES));
    } else if std::fs::create_dir_all(config_dir).is_ok() {
        let _ = std::fs::write(config_dir.join(NO_UPDATES), b"");
    }
}
