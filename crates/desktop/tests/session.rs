use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_desktop::model::{Level, QuestionFilter, Session};

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn mini_in(folder: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    copy_dir(&mini, &dir.path().join(folder));
    let course = dir.path().join(folder).join("course.toml");
    (dir, course)
}

#[test]
fn should_open_the_mini_course_and_summarise_its_modules() {
    let (_dir, course) = mini_in("course");
    let session = Session::open(&course, true).unwrap();
    let summary = session.summary();
    assert_eq!(summary.name, "Mini course");
    assert_eq!(summary.total_points, "100");
    assert_eq!(summary.modules.len(), 2);
    assert_eq!(summary.modules[0].name, "Module 1");
    assert_eq!(summary.modules[0].points, "60");
    assert_eq!(summary.modules[0].hours, "20");
    assert_eq!(summary.modules[0].units, 2);
    assert_eq!((summary.errors, summary.warnings), (0, 0));
}

#[test]
fn should_list_errors_first_in_the_issue_rows() {
    let (_dir, course) = mini_in("course");
    let text = fs::read_to_string(&course).unwrap().replace("total_points = 100", "total_points = 90");
    fs::write(&course, text).unwrap();
    let session = Session::open(&course, false).unwrap();
    let rows = session.issues();
    assert!(!rows.is_empty());
    assert_eq!(rows[0].level, Level::Error);
    let first_warning = rows.iter().position(|r| r.level == Level::Warning).unwrap_or(rows.len());
    assert!(rows[first_warning..].iter().all(|r| r.level == Level::Warning));
    assert_eq!(session.summary().errors, rows.iter().filter(|r| r.level == Level::Error).count());
}

#[test]
fn should_say_in_spanish_why_a_missing_course_cannot_be_opened() {
    let dir = tempfile::tempdir().unwrap();
    let error = Session::open(&dir.path().join("course.toml"), true).err().unwrap();
    assert!(error.starts_with("No se puede abrir el curso: "), "{error}");
}

#[test]
fn should_open_a_course_in_a_folder_with_spaces_and_accents() {
    let (_dir, course) = mini_in("curso ñandú");
    let session = Session::open(&course, true).unwrap();
    assert_eq!(session.summary().errors, 0);
}

fn add_source(course: &Path, id: &str, file: &str, bytes: &[u8]) {
    let folder = course.parent().unwrap();
    fs::write(folder.join(file), bytes).unwrap();
    let mut text = fs::read_to_string(course).unwrap();
    text.push_str(&format!("\n[[sources]]\nid = \"{id}\"\nfile = \"{file}\"\nversion = \"1\"\nstatus = \"current\"\n"));
    fs::write(course, text).unwrap();
}

#[test]
fn should_list_the_places_of_each_source_with_their_labels() {
    let (_dir, course) = mini_in("course");
    let session = Session::open(&course, true).unwrap();
    let rows = session.sources();
    let current = rows.iter().find(|r| r.id == "convention-2026").unwrap();
    assert_eq!(current.status, "vigente");
    let places = current.outcome.as_ref().unwrap();
    let labels: Vec<&str> = places.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["Art. 1", "Art. 2", "Art. 3"]);
    assert!(places[1].preview.contains("quince días naturales"));
    assert_eq!(rows.iter().find(|r| r.id == "convention-2024").unwrap().status, "derogada");
}

#[test]
fn should_cut_long_previews_at_120_characters() {
    let (_dir, course) = mini_in("course");
    let long = format!("**Art. 1.** {}", "ñ".repeat(300));
    add_source(&course, "long", "sources/long.md", long.as_bytes());
    let rows = Session::open(&course, false).unwrap().sources();
    let preview = &rows.iter().find(|r| r.id == "long").unwrap().outcome.as_ref().unwrap()[0].preview;
    assert_eq!(preview.chars().count(), 121); // 120 characters and the ellipsis
    assert!(preview.ends_with('…'));
}

#[test]
fn should_carry_the_extraction_note_of_a_pdf_source() {
    let (_dir, course) = mini_in("course");
    add_source(&course, "guide", "sources/guide.pdf", b"%PDF-1.4 not really");
    let rows = Session::open(&course, false).unwrap().sources();
    let guide = rows.iter().find(|r| r.id == "guide").unwrap();
    assert!(guide.note.as_deref().unwrap().contains("texto extraído de un PDF"));
    assert!(rows.iter().find(|r| r.id == "convention-2026").unwrap().note.is_none());
}

#[test]
fn should_report_an_unreadable_source_as_its_reason_not_a_crash() {
    let (_dir, course) = mini_in("course");
    add_source(&course, "broken", "sources/x.pdf", b"this is not a pdf");
    let rows = Session::open(&course, false).unwrap().sources();
    let reason = rows.iter().find(|r| r.id == "broken").unwrap().outcome.as_ref().err().unwrap();
    assert!(reason.contains("PDF"), "{reason}");
}

#[test]
fn should_deliver_sources_through_the_background_channel() {
    let (_dir, course) = mini_in("course");
    let session = Session::open(&course, false).unwrap();
    let receiver = session.sources_in_background();
    let rows = receiver.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
    assert_eq!(rows.len(), 2);
}

fn atlantica() -> Session {
    let course = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/atlantica-studio/course.toml");
    Session::open(&course, false).unwrap()
}

#[test]
fn should_split_the_cited_passage_around_the_fragment() {
    let (_dir, course) = mini_in("course");
    let rows = Session::open(&course, false).unwrap().questions(&QuestionFilter::default());
    let first = &rows[0];
    assert_eq!((first.n, first.kind_label.as_str(), first.has_source), (1, "Desarrollo", true));
    let c = &first.citations[0];
    assert_eq!(c.label, "Art. 2");
    assert_eq!(c.source, "convention-2026");
    assert_eq!(c.hit, "quince días naturales");
    assert!(c.before.contains("tiene derecho a "), "{}", c.before);
    assert!(c.after.starts_with(" por matrimonio"), "{}", c.after);
    assert_eq!(c.note, None);
}

#[test]
fn should_say_why_a_citation_cannot_be_shown_when_the_place_is_missing() {
    let (_dir, course) = mini_in("course");
    let text = fs::read_to_string(&course).unwrap().replace("convention-2026#2#quince", "convention-2026#9#quince");
    fs::write(&course, text).unwrap();
    let c = Session::open(&course, false).unwrap().questions(&QuestionFilter::default()).remove(0).citations.remove(0);
    assert_eq!((c.before.as_str(), c.hit.as_str(), c.after.as_str()), ("", "", ""));
    assert!(c.note.unwrap().contains("Art. 9"));
}

#[test]
fn should_filter_questions_by_unit_kind_and_text() {
    let (_dir, course) = mini_in("course");
    let session = Session::open(&course, false).unwrap();
    let numbers = |f: QuestionFilter| session.questions(&f).iter().map(|q| q.n).collect::<Vec<_>>();
    assert_eq!(numbers(QuestionFilter::default()), [1, 2, 3]);
    assert_eq!(numbers(QuestionFilter { unit: Some("1.2".into()), ..Default::default() }), [3]);
    assert_eq!(numbers(QuestionFilter { kind: Some("deprecated".into()), ..Default::default() }), [2]);
    assert_eq!(numbers(QuestionFilter { text: "CUANTOS DIAS".into(), ..Default::default() }), [1, 2]);
}

#[test]
fn should_mark_questions_without_source() {
    let rows = atlantica().questions(&QuestionFilter::default());
    let q17 = rows.iter().find(|q| q.n == 17).unwrap();
    assert!(!q17.has_source);
    assert!(q17.citations.is_empty());
    assert!(rows.iter().find(|q| q.n == 1).unwrap().has_source);
}

#[test]
fn should_show_a_calculated_question_with_its_worked_example() {
    let rows = atlantica().questions(&QuestionFilter::default());
    let q17 = rows.iter().find(|q| q.n == 17).unwrap();
    assert_eq!(q17.kind_label, "Calculada");
    assert!(q17.answer.contains("Ejemplo con "), "{}", q17.answer);
    assert!(q17.answer.starts_with("Sueldo anual"));
}

#[test]
fn should_show_the_options_and_the_right_one_for_a_multiple_choice_question() {
    let rows = atlantica().questions(&QuestionFilter::default());
    let mc = rows.iter().find(|q| q.kind_label == "Opción múltiple").unwrap();
    assert!(mc.answer.contains("Opciones: 1) "), "{}", mc.answer);
    assert!(mc.answer.contains("correcta: "), "{}", mc.answer);
}

#[test]
fn should_say_who_wrote_and_who_approved_a_question() {
    let rows = atlantica().questions(&QuestionFilter::default());
    assert_eq!(rows[0].origin, "Autor");
}

#[test]
fn should_name_the_model_and_the_approver_when_a_question_came_from_an_ai_proposal() {
    let (_dir, course) = mini_in("course");
    let mut text = fs::read_to_string(&course).unwrap();
    text.push_str(
        "\n[[questions]]\nn = 4\nprompt = \"P\"\nkind = \"original\"\nanswer = \"R\"\nunit = \"1.1\"\ncriterion = \"Citas y fuentes\"\nchecks = []\n\
         model = \"claude\"\nproposed_on = \"2026-12-20\"\ninput = \"convention-2026\"\napproved_by = \"Ana\"\napproval_date = \"2026-12-22\"\n",
    );
    fs::write(&course, text).unwrap();
    let rows = Session::open(&course, false).unwrap().questions(&QuestionFilter::default());
    assert_eq!(rows[3].origin, "IA (claude), aprobada por Ana (2026-12-22)");
}

const PROPOSAL: &str = r#"id = "p1"
model = "claude-sonnet-5-5"
date = "2026-12-20"
input = "Artículo 3 del convenio"
status = "proposed"

[question]
n = 4
prompt = "¿Cuántos días de vacaciones hay?"
kind = "normal"
answer = "30 días naturales"
unit = "1.1"
criterion = "Citas y fuentes"
checks = ["convention-2026#3#treinta días naturales"]
"#;

fn with_proposal(text: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let (dir, course) = mini_in("course");
    fs::create_dir_all(dir.path().join("course/proposals")).unwrap();
    let file = dir.path().join("course/proposals/p1.toml");
    fs::write(&file, text).unwrap();
    (dir, course, file)
}

#[test]
fn should_list_no_proposals_when_there_is_no_proposals_folder() {
    let (_dir, course) = mini_in("course");
    assert!(Session::open(&course, false).unwrap().proposals().is_empty());
}

#[test]
fn should_list_proposals_with_their_problem_when_a_check_fails() {
    let (_dir, course, _file) = with_proposal(PROPOSAL);
    let good = Session::open(&course, false).unwrap().proposals();
    assert_eq!((good[0].id.as_str(), good[0].problem.clone()), ("p1", None));
    assert_eq!(good[0].question.as_ref().unwrap().citations[0].hit, "treinta días naturales");
    assert_eq!(good[0].model, "claude-sonnet-5-5");

    let (_dir, course, _file) = with_proposal(&PROPOSAL.replace("treinta días naturales\"]", "cuarenta días\"]"));
    let bad = Session::open(&course, false).unwrap().proposals();
    assert!(bad[0].problem.as_ref().unwrap().contains("cuarenta días"), "{:?}", bad[0].problem);
}

#[test]
fn should_show_a_proposal_that_cannot_be_read_as_a_problem_not_a_crash() {
    let (_dir, course, _file) = with_proposal("esto no es una propuesta");
    let rows = Session::open(&course, false).unwrap().proposals();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].problem.as_ref().unwrap().contains("propuesta"));
}

#[test]
fn should_approve_a_proposal_and_add_the_question_to_the_course() {
    let (_dir, course, file) = with_proposal(PROPOSAL);
    let mut session = Session::open(&course, false).unwrap();
    session.approve(&file, "Ana").unwrap();
    let rows = session.questions(&QuestionFilter::default());
    let added = rows.iter().find(|q| q.n == 4).unwrap();
    assert!(added.origin.contains("aprobada por Ana"), "{}", added.origin);
    assert_eq!(session.proposals()[0].status, "approved");
}

#[test]
fn should_refuse_an_empty_approver_name() {
    let (_dir, course, file) = with_proposal(PROPOSAL);
    let before = fs::read(&course).unwrap();
    let mut session = Session::open(&course, false).unwrap();
    assert_eq!(session.approve(&file, "  ").unwrap_err(), "Escribe tu nombre para aprobar.");
    assert_eq!(session.reject(&file, "").unwrap_err(), "Escribe tu nombre para aprobar.");
    assert_eq!(fs::read(&course).unwrap(), before);
    assert!(fs::read_to_string(&file).unwrap().contains("\"proposed\""));
}

#[test]
fn should_refuse_a_proposal_whose_status_is_not_proposed_and_change_nothing() {
    let (_dir, course, file) = with_proposal(&PROPOSAL.replace("\"proposed\"", "\"approved\""));
    let before = fs::read(&course).unwrap();
    let mut session = Session::open(&course, false).unwrap();
    let error = session.approve(&file, "Ana").unwrap_err();
    assert!(error.contains("ya está en estado"), "{error}");
    assert_eq!(fs::read(&course).unwrap(), before);
}

#[test]
fn should_pick_up_edits_made_outside_before_approving() {
    let (_dir, course, file) = with_proposal(PROPOSAL);
    let mut session = Session::open(&course, false).unwrap();
    assert!(session.proposals()[0].problem.is_none());
    fs::write(&file, PROPOSAL.replace("treinta días naturales\"]", "cuarenta días\"]")).unwrap();
    let before = fs::read(&course).unwrap();
    let error = session.approve(&file, "Ana").unwrap_err();
    assert!(error.contains("cuarenta días"), "{error}");
    assert_eq!(fs::read(&course).unwrap(), before);
}

#[test]
fn should_reject_a_proposal_and_leave_the_course_untouched() {
    let (_dir, course, file) = with_proposal(PROPOSAL);
    let before = fs::read(&course).unwrap();
    let mut session = Session::open(&course, false).unwrap();
    session.reject(&file, "Ana").unwrap();
    assert_eq!(session.proposals()[0].status, "rejected");
    assert_eq!(fs::read(&course).unwrap(), before);
}

fn atlantica_copy() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/atlantica-studio"), &dir.path().join("atlantica"));
    let course = dir.path().join("atlantica/course.toml");
    (dir, course)
}

#[test]
fn should_write_the_mbz_and_the_report_when_the_course_is_sound() {
    let (_dir, course) = mini_in("course");
    let outcome = Session::open(&course, false).unwrap().build().unwrap();
    assert!(outcome.mbz.ends_with("build/course.mbz") && outcome.mbz.is_file());
    assert!(outcome.report.ends_with("build/report.md") && outcome.report.is_file());
    assert_eq!(fs::read_to_string(&outcome.report).unwrap(), outcome.report_text);
    assert!(outcome.report_text.contains("quince días naturales"));
    let tmp: Vec<_> = fs::read_dir(course.parent().unwrap().join("build")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(tmp.len(), 2, "{tmp:?}");
}

#[test]
fn should_write_nothing_when_the_course_has_errors() {
    let (_dir, course) = mini_in("course");
    let build = course.parent().unwrap().join("build");
    fs::create_dir_all(&build).unwrap();
    fs::write(build.join("course.mbz"), b"older build").unwrap();
    let text = fs::read_to_string(&course).unwrap().replace("total_points = 100", "total_points = 90");
    fs::write(&course, text).unwrap();
    let error = Session::open(&course, false).unwrap().build().err().unwrap();
    assert!(error.starts_with("El curso tiene ") && error.ends_with("corrígelos antes de construir."), "{error}");
    assert_eq!(fs::read(build.join("course.mbz")).unwrap(), b"older build");
    assert!(!build.join("report.md").exists());
}

#[test]
fn should_build_what_the_file_says_now_not_what_was_open() {
    let (_dir, course) = mini_in("course");
    let mut session = Session::open(&course, false).unwrap();
    let text = fs::read_to_string(&course).unwrap().replace("total_points = 100", "total_points = 90");
    fs::write(&course, text).unwrap();
    assert!(session.build().is_err());
}

#[test]
fn should_replace_an_older_build() {
    let (_dir, course) = mini_in("course");
    let build = course.parent().unwrap().join("build");
    fs::create_dir_all(&build).unwrap();
    fs::write(build.join("course.mbz"), b"older build").unwrap();
    fs::write(build.join("report.md"), b"older report").unwrap();
    Session::open(&course, false).unwrap().build().unwrap();
    assert_ne!(fs::read(build.join("course.mbz")).unwrap(), b"older build");
    assert_ne!(fs::read(build.join("report.md")).unwrap(), b"older report");
}

#[test]
fn should_count_questions_without_source() {
    let (_dir, course) = atlantica_copy();
    let outcome = Session::open(&course, false).unwrap().build().unwrap();
    assert_eq!(outcome.questions_without_source, 1);
    let (_dir, mini) = mini_in("course");
    assert_eq!(Session::open(&mini, false).unwrap().build().unwrap().questions_without_source, 0);
}

#[test]
fn should_fail_with_a_spanish_reason_when_the_folder_is_read_only() {
    let (_dir, course) = mini_in("course");
    let folder = course.parent().unwrap();
    let writable = fs::metadata(folder).unwrap().permissions();
    let mut readonly = writable.clone();
    readonly.set_readonly(true);
    fs::set_permissions(folder, readonly).unwrap();
    let result = Session::open(&course, false).unwrap().build();
    fs::set_permissions(folder, writable).unwrap();
    let Err(error) = result else { return }; // permissions are not enforced here (running as root)
    assert!(error.starts_with("No se ha podido escribir "), "{error}");
    assert!(!folder.join("build").exists());
}

#[test]
fn should_produce_the_same_mbz_bytes_as_the_craft_command() {
    let (_dir, course) = atlantica_copy();
    let outcome = Session::open(&course, false).unwrap().build().unwrap();
    let expected = moodle_craft_infrastructure::mbz_bytes(&moodle_craft_application::plan_course(
        &moodle_craft_infrastructure::load_course(&course).unwrap(),
    ))
    .unwrap();
    assert_eq!(fs::read(&outcome.mbz).unwrap(), expected);
}

#[test]
fn should_print_the_version_when_asked() {
    let text = moodle_craft_desktop::version_text();
    assert_eq!(text, format!("moodle-craft {}", env!("CARGO_PKG_VERSION")));
}

#[test]
fn should_not_show_internal_codes_in_the_issue_rows() {
    let (_dir, course) = mini_in("course");
    let text = fs::read_to_string(&course).unwrap().replace("total_points = 100", "total_points = 90");
    fs::write(&course, text).unwrap();
    let rows = Session::open(&course, false).unwrap().issues();
    assert_eq!(rows[0].text, "Los módulos suman 100 puntos y el curso declara 90.");
}

#[test]
fn should_not_show_codes_or_english_states_in_a_proposal() {
    let (_dir, course, _file) = with_proposal(&PROPOSAL.replace("treinta días naturales\"]", "cuarenta días\"]"));
    let row = Session::open(&course, false).unwrap().proposals().remove(0);
    let problem = row.problem.unwrap();
    assert!(!problem.contains("V00"), "{problem}");
    assert_eq!(row.status_label, "pendiente");
    assert_eq!(row.question.unwrap().origin, "Propuesta p1");
}

#[test]
fn should_translate_the_proposal_states() {
    let (_dir, course, file) = with_proposal(PROPOSAL);
    let mut session = Session::open(&course, false).unwrap();
    session.reject(&file, "Ana").unwrap();
    assert_eq!(session.proposals()[0].status_label, "rechazada");
}
