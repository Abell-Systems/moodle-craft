use moodle_craft_infrastructure::{set_syllabus, syllabus_file};

#[test]
fn should_remember_the_syllabus_when_set() {
    let dir = tempfile::tempdir().unwrap();
    set_syllabus(dir.path(), Some("sources/guide.pdf"));
    assert_eq!(syllabus_file(dir.path()).as_deref(), Some("sources/guide.pdf"));
}

#[test]
fn should_replace_the_syllabus_when_another_is_set() {
    let dir = tempfile::tempdir().unwrap();
    set_syllabus(dir.path(), Some("sources/a.pdf"));
    set_syllabus(dir.path(), Some("sources/b.pdf"));
    assert_eq!(syllabus_file(dir.path()).as_deref(), Some("sources/b.pdf"));
}

#[test]
fn should_forget_the_syllabus_when_cleared() {
    let dir = tempfile::tempdir().unwrap();
    set_syllabus(dir.path(), Some("sources/a.pdf"));
    set_syllabus(dir.path(), None);
    assert_eq!(syllabus_file(dir.path()), None);
}

#[test]
fn should_return_none_when_nothing_is_set() {
    assert_eq!(syllabus_file(tempfile::tempdir().unwrap().path()), None);
}
