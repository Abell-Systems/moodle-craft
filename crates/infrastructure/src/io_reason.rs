//! Why a file operation failed, in words a teacher understands.

use std::io::{Error, ErrorKind};

pub(crate) fn io_reason(e: &Error) -> String {
    match e.kind() {
        ErrorKind::NotFound => "el archivo no existe".into(),
        ErrorKind::PermissionDenied => "no tienes permiso para abrirlo".into(),
        _ => e.to_string(),
    }
}
