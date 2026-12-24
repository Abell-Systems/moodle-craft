//! Infrastructure layer: files, formats and the Moodle package.

mod cli;
mod date;
mod current_course;
mod updater;
pub use current_course::{claude_activity, config_dir, current_course, note_claude, save_current_course, ClaudeActivity, ClaudeSign};
mod links;
pub use links::{add_link, read_links, remove_link};
mod student_visible;
mod syllabus;
pub use student_visible::{set_visible, visible_files};
pub use syllabus::{set_syllabus, syllabus_file};
mod notes;
pub use notes::{approve_notes, list_notes, load_notes, reject_notes, write_notes_proposal};
mod docx;
pub use docx::notes_docx;
mod pptx;
mod register;
pub use register::register_new_sources;
pub use pptx::notes_pptx;
mod io_reason;
mod course_toml;
mod moodle_xml;
mod proposals;
mod sources;

pub use moodle_xml::bank_xml;
pub use date::{date_from_days, today};
pub use proposals::{approve, reject_proposal, load_proposal, new_question, proposal_template, question_toml, write_proposal};
mod course_draft;
pub use course_draft::{accept_course_draft, discard_course_draft, read_course_draft, write_course_draft, DraftReport, DRAFT_FILE};
pub use cli::{run, Outcome};
pub use updater::{download_verified, fetch_latest, install_command, run_installer, update_script, RELEASES_API};
pub use sources::FileSources;
pub use course_toml::{load_course, parse_course, parse_question};

pub mod mbz;
pub use mbz::{mbz_bytes, mbz_bytes_in, write_mbz, write_mbz_in, MbzError};
