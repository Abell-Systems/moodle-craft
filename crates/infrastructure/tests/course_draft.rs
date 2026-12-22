use std::fs;
use std::path::{Path, PathBuf};

use moodle_craft_domain::Level;
use moodle_craft_infrastructure::{accept_course_draft, discard_course_draft, load_course, read_course_draft, write_course_draft};

const SKELETON: &str = r#"
name = "Economía"
total_points = 100
outcomes = ["LO1"]

[[sources]]
id = "tema1"
file = "sources/tema1.md"
version = "2026"
status = "current"

[[modules]]
id = "m1"
name = "Mercados"
hours = 20
points = 100

[[modules.units]]
id = "1.1"
title = "Oferta y demanda"
outcomes = ["LO1"]
evidence_for = ["Análisis"]

[[rubrics]]
id = "r1"
name = "Rúbrica 1"
module = "m1"

[[rubrics.criteria]]
name = "Análisis"
points = 100
"#;

struct Folder {
    dir: tempfile::TempDir,
}

fn folder() -> Folder {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("sources")).unwrap();
    fs::write(dir.path().join("sources/tema1.md"), "**Art. 1.** La oferta crece cuando sube el precio.\n").unwrap();
    Folder { dir }
}

impl Folder {
    fn path(&self) -> &Path {
        self.dir.path()
    }
    fn draft(&self, text: &str) -> Result<usize, String> {
        let table: toml::Table = text.parse().unwrap();
        write_course_draft(self.path(), &table).map(|r| r.issues.iter().filter(|i| i.level == Level::Error).count()).map_err(|e| e.0)
    }
    fn course(&self) -> PathBuf {
        self.path().join("course.toml")
    }
}

#[test]
fn should_write_the_draft_and_report_points_that_do_not_add_up() {
    let f = folder();
    assert_eq!(f.draft(SKELETON).unwrap(), 0);
    assert!(f.path().join("course.draft.toml").is_file());
    let wrong = SKELETON.replace("points = 100\n\n[[modules.units]]", "points = 60\n\n[[modules.units]]");
    let table: toml::Table = wrong.parse().unwrap();
    let report = write_course_draft(f.path(), &table).unwrap();
    assert!(report.issues.iter().any(|i| i.level == Level::Error && i.code == "P001"), "{:?}", report.issues);
}

#[test]
fn should_refuse_a_draft_with_duplicate_unit_ids_and_write_nothing() {
    let f = folder();
    let dup = SKELETON.replace("[[rubrics]]", "[[modules.units]]\nid = \"1.1\"\ntitle = \"Otra\"\noutcomes = []\nevidence_for = []\n\n[[rubrics]]");
    assert!(f.draft(&dup).unwrap_err().contains("repetido"));
    assert!(!f.path().join("course.draft.toml").exists());
}

#[test]
fn should_refuse_a_rubric_of_a_module_that_does_not_exist() {
    let f = folder();
    assert!(f.draft(&SKELETON.replace("module = \"m1\"", "module = \"m9\"")).unwrap_err().contains("módulo que no existe"));
}

#[test]
fn should_refuse_questions_in_the_draft() {
    let f = folder();
    let with_q = format!("{SKELETON}\n[[questions]]\nn = 1\n");
    assert!(f.draft(&with_q).unwrap_err().contains("propose_question"));
}

#[test]
fn should_report_a_source_file_that_is_not_in_the_sources_folder() {
    let f = folder();
    fs::remove_file(f.path().join("sources/tema1.md")).unwrap();
    let table: toml::Table = SKELETON.parse().unwrap();
    let report = write_course_draft(f.path(), &table).unwrap();
    assert!(report.issues.iter().any(|i| i.code == "V001"), "{:?}", report.issues);
}

#[test]
fn should_refuse_a_source_file_outside_the_course_folder() {
    let f = folder();
    for bad in ["../secreto.md", "/etc/hostname", "course.toml", "sources/../course.toml"] {
        let e = f.draft(&SKELETON.replace("sources/tema1.md", bad)).unwrap_err();
        assert!(e.contains("carpeta «sources»"), "{bad}: {e}");
    }
}

#[test]
fn should_accept_a_clean_draft_and_create_course_toml() {
    let f = folder();
    f.draft(SKELETON).unwrap();
    accept_course_draft(f.path(), "Ana", "2026-12-22").unwrap();
    let course = load_course(&f.course()).unwrap();
    assert_eq!(course.name, "Economía");
    assert!(fs::read_to_string(f.course()).unwrap().starts_with("# Esqueleto aceptado por Ana el 2026-12-22."));
    assert!(!f.path().join("course.draft.toml").exists());
    assert!(read_course_draft(f.path()).is_none());
}

#[test]
fn should_refuse_to_accept_a_draft_with_errors() {
    let f = folder();
    f.draft(&SKELETON.replace("total_points = 100", "total_points = 90")).unwrap();
    let e = accept_course_draft(f.path(), "Ana", "2026-12-22").unwrap_err().0;
    assert!(e.contains("error(es)"), "{e}");
    assert!(!f.course().exists());
}

#[test]
fn should_refuse_to_accept_without_an_approver_name() {
    let f = folder();
    f.draft(SKELETON).unwrap();
    assert!(accept_course_draft(f.path(), "  ", "2026-12-22").unwrap_err().0.contains("tu nombre"));
    assert!(f.path().join("course.draft.toml").exists());
}

#[test]
fn should_keep_the_previous_course_and_its_questions_when_accepting_over_an_existing_one() {
    let f = folder();
    f.draft(SKELETON).unwrap();
    accept_course_draft(f.path(), "Ana", "2026-12-22").unwrap();
    let with_q = format!(
        "{}\n[[questions]]\nn = 1\nprompt = \"¿Cuándo crece la oferta?\"\nkind = \"normal\"\nanswer = \"Cuando sube el precio\"\nunit = \"1.1\"\ncriterion = \"Análisis\"\nchecks = [\"tema1#1#sube el precio\"]\n",
        fs::read_to_string(f.course()).unwrap()
    );
    fs::write(f.course(), &with_q).unwrap();
    f.draft(&SKELETON.replace("Oferta y demanda", "Oferta, demanda y precios")).unwrap();
    accept_course_draft(f.path(), "Ana", "2026-12-23").unwrap();
    assert_eq!(fs::read_to_string(f.path().join("course.previous.toml")).unwrap(), with_q);
    let course = load_course(&f.course()).unwrap();
    assert_eq!(course.questions.len(), 1);
    assert_eq!(course.modules[0].units[0].title, "Oferta, demanda y precios");
}

#[test]
fn should_refuse_to_accept_a_draft_that_orphans_an_approved_question() {
    let f = folder();
    f.draft(SKELETON).unwrap();
    accept_course_draft(f.path(), "Ana", "2026-12-22").unwrap();
    let with_q = format!(
        "{}\n[[questions]]\nn = 1\nprompt = \"p\"\nkind = \"normal\"\nanswer = \"a\"\nunit = \"1.1\"\ncriterion = \"Análisis\"\nchecks = [\"tema1#1#sube el precio\"]\n",
        fs::read_to_string(f.course()).unwrap()
    );
    fs::write(f.course(), &with_q).unwrap();
    f.draft(&SKELETON.replace("id = \"1.1\"", "id = \"1.2\"")).unwrap();
    let e = accept_course_draft(f.path(), "Ana", "2026-12-23").unwrap_err().0;
    assert!(e.contains("pregunta 1"), "{e}");
    assert_eq!(fs::read_to_string(f.course()).unwrap(), with_q);
}

#[test]
fn should_discard_the_draft_without_touching_the_course() {
    let f = folder();
    f.draft(SKELETON).unwrap();
    discard_course_draft(f.path()).unwrap();
    assert!(!f.path().join("course.draft.toml").exists());
    assert!(!f.course().exists());
}
