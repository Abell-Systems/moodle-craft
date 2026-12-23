//! Sources of a course: text (articles, form-feed pages), `.pptx` slides, `.docx` headings and `.pdf` pages.

mod docx;
mod office;
mod pdf;
mod pptx;
mod subtitles;
mod text;
mod xlsx;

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
        let path = self.base.join(file);
        if lower.ends_with(".pptx") {
            pptx::read(&path)
        } else if lower.ends_with(".docx") {
            docx::read(&path)
        } else if lower.ends_with(".pdf") {
            pdf::read(&path)
        } else if lower.ends_with(".xlsx") {
            xlsx::read(&path)
        } else if lower.ends_with(".srt") || lower.ends_with(".vtt") {
            subtitles::read(&path)
        } else {
            text::read(&path)
        }
    }

    fn size(&self, file: &str) -> Option<u64> {
        std::fs::metadata(self.base.join(file)).ok().map(|m| m.len())
    }

    fn note(&self, file: &str) -> Option<String> {
        file.to_lowercase().ends_with(".pdf").then(|| pdf::NOTE.to_string())
    }
}
