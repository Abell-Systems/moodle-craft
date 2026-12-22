//! Developer entry point: `cargo run -p moodle-craft-infrastructure --example build_mbz -- COURSE.toml OUT.mbz`

use std::path::Path;
use std::process::ExitCode;

use moodle_craft_application::plan_course;
use moodle_craft_infrastructure::{load_course, write_mbz};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [course, out] = args.as_slice() else {
        eprintln!("uso: build_mbz CURSO.toml SALIDA.mbz");
        return ExitCode::from(64);
    };
    let result = load_course(Path::new(course)).map_err(|e| e.to_string()).and_then(|c| write_mbz(&plan_course(&c), Path::new(out)).map_err(|e| e.to_string()));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
