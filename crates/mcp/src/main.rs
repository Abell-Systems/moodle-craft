use std::io::{stdin, stdout};

fn main() {
    let arg = std::env::args_os().nth(1);
    if arg.as_deref() == Some(std::ffi::OsStr::new("--version")) {
        println!("{}", moodle_craft_mcp::version_text());
        return;
    }
    let result = match arg {
        // With a folder: that course, always (developers and tests).
        Some(folder) => moodle_craft_mcp::serve(stdin().lock(), stdout().lock(), &moodle_craft_mcp::course_file(std::path::Path::new(&folder))),
        // Without: the course open in the Moodle Craft window, which is what the one-click connection sets up.
        None => {
            let Some(config) = moodle_craft_infrastructure::config_dir() else {
                eprintln!("moodle-craft-mcp: no encuentro la carpeta de ajustes de Moodle Craft");
                std::process::exit(2);
            };
            moodle_craft_mcp::serve_current(stdin().lock(), stdout().lock(), &config)
        }
    };
    if let Err(e) = result {
        eprintln!("moodle-craft-mcp: {e}");
        std::process::exit(1);
    }
}
