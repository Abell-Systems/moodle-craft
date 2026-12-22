//! Writes a Moodle 5.1 course backup (`.mbz`: a gzip-compressed tar of XML files).

mod backup_xml;
mod course;
mod ids;
mod package;
mod section;
pub mod xml;

use std::fmt;
use std::path::Path;

use moodle_craft_application::CoursePlan;

pub use ids::Ids;

#[derive(Debug)]
pub struct MbzError(pub String);

impl fmt::Display for MbzError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No se pudo escribir el paquete de Moodle: {}.", self.0)
    }
}

impl std::error::Error for MbzError {}

/// The package of a course plan. The same plan always gives the same bytes.
pub fn mbz_bytes(plan: &CoursePlan) -> Result<Vec<u8>, MbzError> {
    let mut ids = Ids::default();
    let mut package = package::Package::default();
    package.add_static_files();
    let sections = section::write_sections(plan, &mut ids, &mut package);
    course::write_course(plan, &mut package);
    backup_xml::write_manifest(plan, &sections, &mut package);
    package.finish()
}

pub fn write_mbz(plan: &CoursePlan, out: &Path) -> Result<(), MbzError> {
    let bytes = mbz_bytes(plan)?;
    std::fs::write(out, bytes).map_err(|e| MbzError(format!("{}: {e}", out.display())))
}
