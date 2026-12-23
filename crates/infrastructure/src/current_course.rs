//! Which course the Moodle Craft window has open, written for the AI server to follow.

use std::path::{Path, PathBuf};

const FILE: &str = "current-course.txt";

/// `%APPDATA%\moodle-craft` on Windows, `$XDG_CONFIG_HOME/moodle-craft` or `~/.config/moodle-craft` elsewhere.
pub fn config_dir() -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) { var("APPDATA") } else { var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config"))) };
    base.map(|b| b.join("moodle-craft"))
}

/// The `course.toml` of the course open in the window; the file may not exist yet (a new course an AI is about to draft).
pub fn current_course(config_dir: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(config_dir.join(FILE)).ok()?;
    let line = text.trim_end_matches(['\n', '\r']);
    (!line.is_empty()).then(|| PathBuf::from(line))
}

/// Best effort: failing to remember is never worth bothering the professor.
pub fn save_current_course(config_dir: &Path, course: &Path) {
    if std::fs::create_dir_all(config_dir).is_ok() {
        let _ = std::fs::write(config_dir.join(FILE), course.to_string_lossy().as_bytes());
    }
}
