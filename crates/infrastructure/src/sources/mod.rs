//! Sources of a course: text (articles, form-feed pages), `.pptx` slides, `.docx` headings and `.pdf` pages.

mod docx;
mod office;
mod pptx;
mod text;

use std::path::PathBuf;

use moodle_craft_application::SourceReader;
use moodle_craft_domain::SpecError;

/// Reads the sources of a course from the folder that holds `course.toml`.
pub struct FileSources {
    pub base: PathBuf,
}

impl SourceReader for FileSources {
    fn read(&self, file: &str) -> Result<Vec<(String, String)>, SpecError> {
        let lower = file.to_lowercase();
        if lower.ends_with(".pdf") {
            return Err(SpecError(format!(
                "No se puede leer la fuente {file}: este formato todavía no está soportado; usa un archivo de texto (.md o .txt)."
            )));
        }
        let path = self.base.join(file);
        if lower.ends_with(".pptx") {
            return pptx::read(&path);
        }
        if lower.ends_with(".docx") {
            return docx::read(&path);
        }
        text::read(&path)
    }
}
