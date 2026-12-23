use std::collections::BTreeMap;

use flate2::{write::GzEncoder, Compression};

use super::MbzError;

macro_rules! statics {
    ($($path:literal),* $(,)?) => {
        &[$(($path, include_str!(concat!("static/", $path)))),*]
    };
}

/// Files that are the same in every course: empty lists the restore expects to find.
const STATIC_FILES: &[(&str, &str)] = statics![
    "roles.xml", "users.xml", "questions.xml", "scales.xml", "outcomes.xml", "groups.xml", "files.xml", "badges.xml",
    "completion.xml", "grade_history.xml", "course/calendar.xml", "course/comments.xml",
    "course/competencies.xml", "course/completiondefaults.xml", "course/contentbank.xml",
    "course/enrolments.xml", "course/filters.xml", "course/inforef.xml", "course/roles.xml",
];

/// The files of a backup, in path order so the archive is reproducible.
#[derive(Default)]
pub struct Package(BTreeMap<String, Vec<u8>>);

impl Package {
    pub fn add(&mut self, path: &str, content: String) {
        self.0.insert(path.to_string(), content.into_bytes());
    }

    pub fn add_bytes(&mut self, path: &str, content: Vec<u8>) {
        self.0.insert(path.to_string(), content);
    }

    pub fn add_static_files(&mut self) {
        for (path, content) in STATIC_FILES {
            self.add(path, (*content).to_string());
        }
    }

    pub fn finish(self) -> Result<Vec<u8>, MbzError> {
        let io = |e: std::io::Error| MbzError(e.to_string());
        let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
        for (path, content) in &self.0 {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_mtime(0);
            header.set_cksum();
            tar.append_data(&mut header, path, content.as_slice()).map_err(io)?;
        }
        tar.into_inner().map_err(io)?.finish().map_err(io)
    }
}
