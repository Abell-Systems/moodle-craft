//! The desktop window: `model` holds everything the window knows (no drawing), `ui` draws it.

pub mod ai;
pub mod guide;
pub mod model;
pub mod settings;
pub mod ui;
pub mod updates;

/// What `moodle-craft --version` prints.
pub fn version_text() -> String {
    format!("moodle-craft {}", env!("CARGO_PKG_VERSION"))
}
