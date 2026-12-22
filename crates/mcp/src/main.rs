use std::io::{stdin, stdout};

fn main() {
    let Some(arg) = std::env::args_os().nth(1) else {
        eprintln!("uso: moodle-craft-mcp CARPETA_DEL_CURSO");
        std::process::exit(2);
    };
    if arg == "--version" {
        println!("{}", moodle_craft_mcp::version_text());
        return;
    }
    let course = moodle_craft_mcp::course_file(std::path::Path::new(&arg));
    if let Err(e) = moodle_craft_mcp::serve(stdin().lock(), stdout().lock(), &course) {
        eprintln!("moodle-craft-mcp: {e}");
        std::process::exit(1);
    }
}
