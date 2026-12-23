#[path = "../../infrastructure/tests/common/office.rs"]
#[allow(dead_code)]
mod office;

use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_mcp::tools::call;
use serde_json::{Value, json};

struct Course {
    dir: tempfile::TempDir,
    file: PathBuf,
}

fn mini() -> Course {
    let dir = tempfile::tempdir().unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../infrastructure/tests/fixtures/mini");
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    for f in ["course.toml", "sources/convention-2026.md", "sources/convention-2024.md"] {
        fs::copy(src.join(f), dir.path().join(f)).unwrap();
    }
    let file = dir.path().join("course.toml");
    Course { dir, file }
}

fn ok(name: &str, args: Value, c: &Course) -> Value {
    serde_json::from_str(&call(name, &args, &c.file).unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap()
}

fn err(name: &str, args: Value, c: &Course) -> String {
    call(name, &args, &c.file).unwrap_err()
}

#[test]
fn should_describe_the_mini_course_in_get_course() {
    let c = mini();
    let v = ok("get_course", json!({}), &c);
    assert_eq!(v["exists"], true);
    assert_eq!(v["name"], "Mini course");
    assert_eq!(v["total_points"], 100.0);
    assert_eq!(v["modules"].as_array().unwrap().len(), 2);
    assert_eq!(v["modules"][0]["units"][0]["id"], "1.1");
    assert_eq!(v["sources"][1]["status"], "deprecated");
    assert!(v["approved_questions"].as_u64().unwrap() >= 1);
}

#[test]
fn should_say_the_course_does_not_exist_when_the_folder_has_no_course_toml() {
    let dir = tempfile::tempdir().unwrap();
    let c = Course { file: dir.path().join("course.toml"), dir };
    let v = ok("get_course", json!({}), &c);
    assert_eq!(v["exists"], false);
    assert_eq!(v["draft"], false);
}

#[test]
fn should_list_unregistered_source_files_when_listing() {
    let c = mini();
    fs::write(c.dir.path().join("sources/tema1.pdf"), office::make_pdf(&["Hola"])).unwrap();
    let v = ok("list_source_files", json!({}), &c);
    let files = v["files"].as_array().unwrap();
    let find = |n: &str| files.iter().find(|f| f["file"] == n).unwrap().clone();
    assert_eq!(find("sources/convention-2026.md")["registered"], true);
    assert_eq!(find("sources/tema1.pdf")["registered"], false);
    assert_eq!(find("sources/tema1.pdf")["kind"], "pdf");
}

#[test]
fn should_read_a_pdf_page_and_a_pptx_slide_and_a_docx_heading_by_place() {
    let c = mini();
    let s = c.dir.path().join("sources");
    fs::write(s.join("a.pdf"), office::make_pdf(&["Primera pagina", "Segunda pagina con quince dias"])).unwrap();
    fs::write(s.join("b.pptx"), office::make_pptx(&["Portada", "Diapositiva dos con cobertura"])).unwrap();
    fs::write(s.join("c.docx"), office::make_docx(&[("heading 1", "Introducción"), ("", "Texto del primer apartado")])).unwrap();
    let pdf = ok("read_source", json!({"file": "sources/a.pdf", "place": "p2"}), &c);
    assert!(pdf["text"].as_str().unwrap().contains("quince dias"));
    let pptx = ok("read_source", json!({"file": "sources/b.pptx", "place": "s2"}), &c);
    assert!(pptx["text"].as_str().unwrap().contains("cobertura"));
    let docx = ok("read_source", json!({"file": "sources/c.docx", "place": "h1"}), &c);
    assert!(docx["text"].as_str().unwrap().contains("primer apartado"));
    let listing = ok("read_source", json!({"file": "sources/a.pdf"}), &c);
    assert_eq!(listing["places"], 2);
    assert_eq!(listing["items"][1]["label"], "pág. 2");
}

#[test]
fn should_cut_a_long_place_and_say_so() {
    let c = mini();
    let long = format!("**Art. 1.** {}", "palabra ".repeat(5000));
    fs::write(c.dir.path().join("sources/largo.md"), long).unwrap();
    let v = ok("read_source", json!({"file": "sources/largo.md", "place": "1"}), &c);
    assert_eq!(v["truncated"], true);
    assert_eq!(v["text"].as_str().unwrap().chars().count(), 20_000);
}

#[test]
fn should_find_text_ignoring_accents_and_case() {
    let c = mini();
    let v = ok("search_sources", json!({"text": "QUINCE DIAS"}), &c);
    assert!(v["matches"].as_u64().unwrap() >= 1, "{v}");
    assert!(v["hits"][0]["snippet"].as_str().unwrap().contains("quince días"));
}

#[test]
fn should_list_units_without_questions_as_gaps() {
    let c = mini();
    let v = ok("list_gaps", json!({}), &c);
    assert!(v["units_without_question"].as_array().unwrap().iter().any(|u| u == "2.1"), "{v}");
}

#[test]
fn should_refuse_a_file_outside_the_sources_folder() {
    let c = mini();
    for bad in ["../course.toml", "course.toml", "sources/../course.toml", "/etc/hostname", "sources", "proposals/x.toml"] {
        let e = err("read_source", json!({"file": bad}), &c);
        assert!(e.contains("«sources»") || e.contains("No existe"), "{bad}: {e}");
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc/hostname", c.dir.path().join("sources/link.md")).unwrap();
        let e = err("read_source", json!({"file": "sources/link.md"}), &c);
        assert!(e.contains("«sources»"), "{e}");
    }
}

#[test]
fn should_list_proposals_with_their_status() {
    let c = mini();
    fs::create_dir_all(c.dir.path().join("proposals")).unwrap();
    fs::write(
        c.dir.path().join("proposals/p1.toml"),
        "id = \"p1\"\nmodel = \"m\"\ndate = \"2026-12-20\"\ninput = \"i\"\nstatus = \"proposed\"\n\n[question]\nn = 40\nprompt = \"p\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"2.1\"\ncriterion = \"Citas y fuentes\"\nchecks = []\n",
    )
    .unwrap();
    fs::write(c.dir.path().join("proposals/roto.toml"), "esto no es toml [").unwrap();
    let v = ok("list_proposals", json!({}), &c);
    let rows = v["proposals"].as_array().unwrap();
    assert!(rows.iter().any(|r| r["id"] == "p1" && r["status"] == "proposed"));
    assert!(rows.iter().any(|r| r["id"] == "roto" && r["status"] == "unreadable"));
    // a pending proposal covers its unit
    let gaps = ok("list_gaps", json!({}), &c);
    assert!(!gaps["units_without_question"].as_array().unwrap().iter().any(|u| u == "2.1"), "{gaps}");
}

#[test]
fn should_give_the_whole_text_of_a_short_document_when_listing_it() {
    let c = mini();
    fs::write(c.dir.path().join("sources/corto.md"), "**Art. 1.** Primero con quince dias.\n\n**Art. 2.** Segundo.").unwrap();
    let v = ok("read_source", json!({"file": "sources/corto.md"}), &c);
    assert_eq!(v["complete"], true);
    assert!(v["items"][0]["text"].as_str().unwrap().contains("quince dias"));
    assert!(v["items"][1]["text"].as_str().unwrap().contains("Segundo"));
}

#[test]
fn should_list_only_previews_when_a_document_is_too_long_to_give_whole() {
    let c = mini();
    let long = format!("**Art. 1.** {}\n\n**Art. 2.** Fin.", "palabra ".repeat(6000));
    fs::write(c.dir.path().join("sources/largo.md"), long).unwrap();
    let v = ok("read_source", json!({"file": "sources/largo.md"}), &c);
    assert_eq!(v["complete"], false);
    assert!(v["items"][0].get("text").is_none());
    assert!(v["items"][0]["preview"].is_string());
}

#[test]
fn should_name_the_kind_of_spreadsheets_and_transcripts_when_listing() {
    let c = mini();
    fs::write(c.dir.path().join("sources/datos.xlsx"), "x").unwrap();
    fs::write(c.dir.path().join("sources/clase.srt"), "x").unwrap();
    let v = ok("list_source_files", json!({}), &c);
    let files = v["files"].as_array().unwrap();
    let kind = |n: &str| files.iter().find(|f| f["file"] == n).unwrap()["kind"].clone();
    assert_eq!((kind("sources/datos.xlsx"), kind("sources/clase.srt")), (json!("xlsx"), json!("transcript")));
}

#[test]
fn should_flag_the_syllabus_when_listing_sources() {
    let c = mini();
    moodle_craft_infrastructure::set_syllabus(c.dir.path(), Some("sources/convention-2026.md"));
    let v = ok("list_source_files", json!({}), &c);
    let files = v["files"].as_array().unwrap();
    let flag = |n: &str| files.iter().find(|f| f["file"] == n).unwrap()["syllabus"].clone();
    assert_eq!(flag("sources/convention-2026.md"), true);
    assert_eq!(flag("sources/convention-2024.md"), false);
}

#[test]
fn should_tell_claude_to_read_the_syllabus_first_when_asking_for_the_format_guide() {
    let c = mini();
    let guide = call("get_format_guide", &json!({}), &c.file).unwrap();
    assert!(guide.contains("syllabus: true"), "{guide}");
}
