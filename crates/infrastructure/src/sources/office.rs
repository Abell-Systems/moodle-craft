//! Safe reading of Office packages (`.pptx`, `.docx`): a zip of XML parts.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use moodle_craft_domain::SpecError;
use roxmltree::Document;
use zip::ZipArchive;

const MAX_ENTRIES: usize = 10_000;
const MAX_ENTRY_BYTES: u64 = 64 * 1024 * 1024;

/// `what` is `la presentación` or `el documento`: the start of every message a teacher reads.
pub(super) fn fail(what: &str, path: &Path, reason: impl std::fmt::Display) -> SpecError {
    SpecError(format!("No se puede leer {what} {}: {reason}", path.display()))
}

pub(super) fn open(path: &Path, what: &str) -> Result<ZipArchive<File>, SpecError> {
    let file = File::open(path).map_err(|e| fail(what, path, e))?;
    let zip = ZipArchive::new(file).map_err(|e| fail(what, path, e))?;
    if zip.len() > MAX_ENTRIES {
        return Err(fail(what, path, "el archivo contiene demasiados archivos internos"));
    }
    Ok(zip)
}

/// The UTF-8 text of one part of the package; a part that inflates beyond 64 MiB is refused.
pub(super) fn entry(zip: &mut ZipArchive<File>, name: &str, what: &str, path: &Path) -> Result<String, SpecError> {
    let part = zip.by_name(name).map_err(|e| fail(what, path, format!("{name}: {e}")))?;
    let mut bytes = Vec::new();
    part.take(MAX_ENTRY_BYTES + 1).read_to_end(&mut bytes).map_err(|e| fail(what, path, format!("{name}: {e}")))?;
    if bytes.len() as u64 > MAX_ENTRY_BYTES {
        return Err(fail(what, path, format!("{name} es demasiado grande (más de 64 MiB)")));
    }
    String::from_utf8(bytes).map_err(|_| fail(what, path, format!("{name} no es texto UTF-8")))
}

/// Parses XML; a document with a DTD is refused (entity tricks).
pub(super) fn parse<'a>(text: &'a str, what: &str, path: &Path) -> Result<Document<'a>, SpecError> {
    Document::parse(text).map_err(|e| fail(what, path, e))
}
