use moodle_craft_infrastructure::{current_course, save_current_course};

#[test]
fn should_give_back_the_course_that_was_saved_even_when_its_file_does_not_exist_yet() {
    let dir = tempfile::tempdir().unwrap();
    let course = dir.path().join("Mi curso").join("course.toml");
    save_current_course(dir.path(), &course);
    assert_eq!(current_course(dir.path()), Some(course));
}

#[test]
fn should_give_nothing_when_no_course_was_ever_saved() {
    assert_eq!(current_course(tempfile::tempdir().unwrap().path()), None);
}

#[test]
fn should_keep_only_the_latest_course_when_saving_twice() {
    let dir = tempfile::tempdir().unwrap();
    save_current_course(dir.path(), std::path::Path::new("/a/course.toml"));
    save_current_course(dir.path(), std::path::Path::new("/b/course.toml"));
    assert_eq!(current_course(dir.path()), Some("/b/course.toml".into()));
}

#[test]
fn should_remember_when_claude_connected_and_when_it_called_a_tool() {
    use moodle_craft_infrastructure::{claude_activity, note_claude, ClaudeSign};
    let dir = tempfile::tempdir().unwrap();
    let none = claude_activity(dir.path());
    assert!(none.connected.is_none() && none.called.is_none());
    note_claude(dir.path(), ClaudeSign::Connected);
    let seen = claude_activity(dir.path());
    assert!(seen.connected.is_some() && seen.called.is_none());
    note_claude(dir.path(), ClaudeSign::Called);
    assert!(claude_activity(dir.path()).called.is_some());
}
