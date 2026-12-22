//! The command line: `cargo run -p moodle-craft-infrastructure --example craft -- validate COURSE.toml`

use std::process::ExitCode;

use moodle_craft_infrastructure::{run, today};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = run(&args, &today());
    print!("{}", outcome.stdout);
    eprint!("{}", outcome.stderr);
    ExitCode::from(outcome.code as u8)
}
