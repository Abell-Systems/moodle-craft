use std::fs;

use moodle_craft_desktop::guide::{add_documents, count_documents, new_course_folder, next_step, Facts, Step};

fn facts() -> Facts {
    Facts { documents: 0, documents_confirmed: true, connected: false, skipped_connect: false, draft: false, course: false, approved: 0, notes_pending: 0, pending: 0, built: false }
}

#[test]
fn should_ask_for_documents_first_when_the_course_is_new_and_empty() {
    assert_eq!(next_step(&facts()), Step::Documents);
}

#[test]
fn should_ask_to_connect_claude_when_there_are_documents_and_no_connection() {
    assert_eq!(next_step(&Facts { documents: 2, ..facts() }), Step::Connect);
}

#[test]
fn should_not_insist_on_the_connection_when_the_person_uses_another_ai_program() {
    assert_eq!(next_step(&Facts { documents: 2, skipped_connect: true, ..facts() }), Step::AskCourse);
}

#[test]
fn should_wait_for_claude_when_connected_and_nothing_has_arrived() {
    assert_eq!(next_step(&Facts { documents: 2, connected: true, ..facts() }), Step::AskCourse);
}

#[test]
fn should_show_the_draft_as_soon_as_it_arrives_even_before_the_connection_is_detected() {
    assert_eq!(next_step(&Facts { documents: 2, draft: true, ..facts() }), Step::ReviewDraft);
}

#[test]
fn should_ask_for_the_questions_when_the_course_exists_and_has_none() {
    assert_eq!(next_step(&Facts { documents: 2, connected: true, course: true, ..facts() }), Step::AskQuestions);
}

#[test]
fn should_count_the_questions_left_to_review_when_proposals_are_waiting() {
    assert_eq!(next_step(&Facts { documents: 2, course: true, pending: 23, approved: 4, ..facts() }), Step::ReviewQuestions(23));
}

#[test]
fn should_review_the_waiting_notes_after_the_questions() {
    assert_eq!(next_step(&Facts { documents: 2, course: true, approved: 3, notes_pending: 2, ..facts() }), Step::ReviewNotes(2));
    assert_eq!(next_step(&Facts { documents: 2, course: true, approved: 3, pending: 1, notes_pending: 2, ..facts() }), Step::ReviewQuestions(1));
}

#[test]
fn should_offer_to_build_when_everything_is_reviewed() {
    assert_eq!(next_step(&Facts { documents: 2, course: true, approved: 12, ..facts() }), Step::Build);
}

#[test]
fn should_say_it_is_ready_when_the_package_is_built() {
    assert_eq!(next_step(&Facts { documents: 2, course: true, approved: 12, built: true, ..facts() }), Step::Done);
}

#[test]
fn should_skip_documents_and_connection_when_an_existing_course_is_opened() {
    assert_eq!(next_step(&Facts { course: true, approved: 12, ..facts() }), Step::Build);
}

#[test]
fn should_number_the_steps_from_one_to_five_in_plain_words() {
    let all = [Step::Documents, Step::Connect, Step::AskCourse, Step::ReviewDraft, Step::AskQuestions, Step::ReviewQuestions(3), Step::ReviewNotes(1), Step::Build, Step::Done];
    let numbers: Vec<u8> = all.iter().map(|s| s.number()).collect();
    assert_eq!(numbers, [1, 2, 3, 3, 4, 4, 4, 5, 5]);
    for step in all {
        let text = format!("{} {}", step.title(), step.instruction());
        for jargon in ["sources", "borrador", "propuesta", "course.toml", "MCP", "construir"] {
            assert!(!text.to_lowercase().contains(&jargon.to_lowercase()), "{jargon} in {text}");
        }
    }
}

#[test]
fn should_copy_only_documents_and_never_overwrite_when_adding() {
    let dir = tempfile::tempdir().unwrap();
    let course = dir.path().join("curso");
    fs::create_dir_all(course.join("sources")).unwrap();
    let from = dir.path().join("origen");
    fs::create_dir_all(&from).unwrap();
    for f in ["tema1.pdf", "notas.docx", "clase.pptx", "foto.jpg", "apuntes.md"] {
        fs::write(from.join(f), f).unwrap();
    }
    fs::write(course.join("sources/tema1.pdf"), "viejo").unwrap();
    let files: Vec<_> = ["tema1.pdf", "notas.docx", "clase.pptx", "foto.jpg", "apuntes.md"].iter().map(|f| from.join(f)).collect();
    assert_eq!(add_documents(&course, &files), 4);
    assert_eq!(fs::read_to_string(course.join("sources/tema1.pdf")).unwrap(), "viejo");
    assert_eq!(fs::read_to_string(course.join("sources/tema1 (2).pdf")).unwrap(), "tema1.pdf");
    assert!(!course.join("sources/foto.jpg").exists());
    assert_eq!(count_documents(&course), 5);
}

#[test]
fn should_count_zero_documents_when_the_folder_has_no_sources() {
    assert_eq!(count_documents(tempfile::tempdir().unwrap().path()), 0);
}

#[test]
fn should_create_the_course_folder_with_its_documents_folder_inside() {
    let base = tempfile::tempdir().unwrap();
    let folder = new_course_folder(base.path(), "  Economía: 1º/2º  ").unwrap();
    assert!(folder.join("sources").is_dir());
    assert!(folder.starts_with(base.path().join("Moodle Craft")));
    let name = folder.file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(name, "Economía 1º2º");
}

#[test]
fn should_reuse_the_folder_when_the_name_already_exists() {
    let base = tempfile::tempdir().unwrap();
    let first = new_course_folder(base.path(), "Micro").unwrap();
    fs::write(first.join("sources/a.pdf"), "x").unwrap();
    let again = new_course_folder(base.path(), "Micro").unwrap();
    assert_eq!(first, again);
    assert_eq!(count_documents(&again), 1);
}

#[test]
fn should_refuse_an_empty_course_name_with_a_plain_message() {
    let err = new_course_folder(tempfile::tempdir().unwrap().path(), " /:? ").unwrap_err();
    assert!(err.contains("nombre"), "{err}");
}

#[test]
fn should_give_a_phrase_to_say_only_in_the_steps_where_claude_works() {
    for step in [Step::AskCourse, Step::AskQuestions] {
        assert!(step.phrase().unwrap().contains("Moodle Craft"), "{step:?}");
    }
    for step in [Step::Documents, Step::Connect, Step::ReviewDraft, Step::ReviewQuestions(2), Step::Build, Step::Done] {
        assert!(step.phrase().is_none(), "{step:?}");
    }
}

#[test]
fn should_pick_the_first_waiting_question_that_was_not_left_for_later() {
    use moodle_craft_desktop::guide::next_to_review;
    use std::path::PathBuf;
    let pending: Vec<PathBuf> = ["a", "b", "c"].iter().map(PathBuf::from).collect();
    assert_eq!(next_to_review(&pending, &[]), Some(&PathBuf::from("a")));
    assert_eq!(next_to_review(&pending, &[PathBuf::from("a")]), Some(&PathBuf::from("b")));
    assert_eq!(next_to_review(&pending, &[PathBuf::from("a"), PathBuf::from("b")]), Some(&PathBuf::from("c")));
}

#[test]
fn should_come_back_to_the_ones_left_for_later_when_nothing_else_is_waiting() {
    use moodle_craft_desktop::guide::next_to_review;
    use std::path::PathBuf;
    let pending: Vec<PathBuf> = ["a", "b"].iter().map(PathBuf::from).collect();
    assert_eq!(next_to_review(&pending, &pending), Some(&PathBuf::from("a")));
    assert_eq!(next_to_review(&[], &pending), None);
}

#[test]
fn should_write_the_message_for_claude_with_the_question_and_what_to_change() {
    let message = moodle_craft_desktop::guide::change_request("descanso-entre-jornadas", "  usa 11 horas  ");
    assert!(message.contains("descanso-entre-jornadas") && message.contains("usa 11 horas"), "{message}");
    assert!(message.contains("Moodle Craft"), "{message}");
}

#[test]
fn should_stay_on_the_documents_until_the_person_continues() {
    assert_eq!(next_step(&Facts { documents: 3, documents_confirmed: false, ..facts() }), Step::Documents);
}

#[test]
fn should_list_documents_by_name_and_remove_only_documents_of_the_course() {
    let dir = tempfile::tempdir().unwrap();
    let course = dir.path().join("c");
    std::fs::create_dir_all(course.join("sources")).unwrap();
    std::fs::write(course.join("sources/b.pdf"), "x").unwrap();
    std::fs::write(course.join("sources/a.docx"), "x").unwrap();
    std::fs::write(dir.path().join("outside.pdf"), "x").unwrap();
    let names: Vec<_> = moodle_craft_desktop::guide::list_documents(&course).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["a.docx", "b.pdf"]);
    assert!(!moodle_craft_desktop::guide::remove_document(&course, &dir.path().join("outside.pdf")));
    assert!(dir.path().join("outside.pdf").exists());
    assert!(moodle_craft_desktop::guide::remove_document(&course, &course.join("sources/b.pdf")));
    assert_eq!(count_documents(&course), 1);
}

#[test]
fn should_accept_spreadsheets_and_video_transcripts_as_documents() {
    let dir = tempfile::tempdir().unwrap();
    let course = dir.path().join("curso");
    fs::create_dir_all(&course).unwrap();
    let files: Vec<_> = ["datos.xlsx", "clase.srt", "clase.vtt", "video.mp4"].iter().map(|f| { let p = dir.path().join(f); fs::write(&p, "x").unwrap(); p }).collect();
    assert_eq!(add_documents(&course, &files), 3);
    assert!(!course.join("sources/video.mp4").exists());
}

#[test]
fn should_explain_why_a_dropped_file_was_not_added() {
    use moodle_craft_desktop::guide::rejection_message;
    let files = |names: &[&str]| -> Vec<std::path::PathBuf> { names.iter().map(std::path::PathBuf::from).collect() };
    assert_eq!(rejection_message(&files(&["tema.pdf", "datos.xlsx"])), None);
    let video = rejection_message(&files(&["clase.mp4"])).unwrap();
    assert!(video.contains("clase.mp4") && video.contains("transcripción") && video.contains("Enlaces de vídeo"), "{video}");
    let old = rejection_message(&files(&["viejo.xls"])).unwrap();
    assert!(old.contains("viejo.xls") && old.contains(".xlsx"), "{old}");
    let other = rejection_message(&files(&["foto.jpg"])).unwrap();
    assert!(other.contains("foto.jpg"), "{other}");
}
