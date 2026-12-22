//! Infrastructure layer: files, formats and the Moodle package.

mod course_toml;
mod moodle_xml;
mod sources;

pub use moodle_xml::bank_xml;
pub use sources::FileSources;
pub use course_toml::{load_course, parse_course, parse_question};

pub mod mbz;
pub use mbz::{mbz_bytes, write_mbz, MbzError};
