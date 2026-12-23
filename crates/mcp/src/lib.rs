//! A minimal MCP server over stdio: an AI client reads the course and writes drafts that a person approves in the window.
//! The server makes no network or AI call. It never approves, accepts, builds or deletes anything.

mod protocol;
pub mod tools;

pub use protocol::{serve, serve_current};

use std::path::{Path, PathBuf};

/// `<folder>/course.toml` for a folder (the file may not exist yet), the path itself for a file.
pub fn course_file(path: &Path) -> PathBuf {
    if path.is_dir() { path.join("course.toml") } else { path.to_path_buf() }
}

pub fn version_text() -> String {
    format!("moodle-craft-mcp {}", env!("CARGO_PKG_VERSION"))
}
