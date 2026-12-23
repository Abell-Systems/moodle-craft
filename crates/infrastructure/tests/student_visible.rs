use moodle_craft_infrastructure::{set_visible, visible_files};

#[test]
fn should_add_and_remove_a_file_when_toggling_visibility() {
    let dir = tempfile::tempdir().unwrap();
    set_visible(dir.path(), "sources/b.pdf", true);
    set_visible(dir.path(), "sources/a.pdf", true);
    assert_eq!(visible_files(dir.path()), ["sources/a.pdf", "sources/b.pdf"]);
    set_visible(dir.path(), "sources/a.pdf", false);
    assert_eq!(visible_files(dir.path()), ["sources/b.pdf"]);
}

#[test]
fn should_not_duplicate_a_file_when_set_visible_twice() {
    let dir = tempfile::tempdir().unwrap();
    set_visible(dir.path(), "sources/a.pdf", true);
    set_visible(dir.path(), "sources/a.pdf", true);
    assert_eq!(visible_files(dir.path()), ["sources/a.pdf"]);
}

#[test]
fn should_give_nothing_when_the_folder_has_no_visibility_file() {
    assert!(visible_files(tempfile::tempdir().unwrap().path()).is_empty());
}
