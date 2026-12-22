// Windows only: puts the icon and the version information into moodle-craft.exe (Explorer, taskbar, Settings > Apps).
#[cfg(windows)]
fn main() {
    winresource::WindowsResource::new()
        .set_icon("../../packaging/moodle-craft.ico")
        .set("FileDescription", "Moodle Craft")
        .set("ProductName", "Moodle Craft")
        .compile()
        .expect("embed the Windows icon");
}

#[cfg(not(windows))]
fn main() {}
