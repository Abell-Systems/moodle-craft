//! Documents the teacher chose to show travel in the `.mbz` as Moodle File resources.

mod common;

use std::path::{Path, PathBuf};

use common::files;
use moodle_craft_application::plan_course;
use moodle_craft_infrastructure::{load_course, mbz_bytes, mbz_bytes_in, set_visible};
use sha1::{Digest, Sha1};

const DOC: &str = "sources/convention-2026.md";

/// A copy of the mini course in a fresh folder, with `DOC` shown to the students (in unit 1.1 when `unit`).
fn course_folder(unit: bool) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mini = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    std::fs::create_dir_all(dir.path().join("sources")).unwrap();
    for f in ["sources/convention-2026.md", "sources/convention-2024.md"] {
        std::fs::copy(mini.join(f), dir.path().join(f)).unwrap();
    }
    let mut text = std::fs::read_to_string(mini.join("course.toml")).unwrap();
    if unit {
        text = text.replacen("[[sources]]", "[[sources]]\nunit = \"1.1\"", 1);
    }
    std::fs::write(dir.path().join("course.toml"), text).unwrap();
    set_visible(dir.path(), DOC, true);
    let path = dir.path().join("course.toml");
    (dir, path)
}

fn package(path: &Path) -> std::collections::BTreeMap<String, String> {
    let plan = plan_course(&load_course(path).unwrap());
    files(&mbz_bytes_in(&plan, path.parent().unwrap()).unwrap())
}

fn sha1_of(path: &Path) -> String {
    Sha1::digest(std::fs::read(path).unwrap()).iter().map(|b| format!("{b:02x}")).collect()
}

fn resource_dirs(files: &std::collections::BTreeMap<String, String>) -> Vec<&String> {
    files.keys().filter(|p| p.starts_with("activities/resource_") && p.ends_with("/resource.xml")).collect()
}

#[test]
fn should_write_a_resource_activity_in_the_section_of_the_unit() {
    let (_dir, path) = course_folder(true);
    let files = package(&path);
    let resources = resource_dirs(&files);
    assert_eq!(resources.len(), 1);
    assert!(files[resources[0]].contains("<name>convention-2026.md</name>"));
    let module = files[&resources[0].replace("resource.xml", "module.xml")].clone();
    assert!(module.contains("<modulename>resource</modulename>") && module.contains("<sectionnumber>1</sectionnumber>"), "{module}");
    assert!(files["moodle_backup.xml"].contains("<modulename>resource</modulename>"));
}

#[test]
fn should_put_a_document_without_unit_in_the_general_section() {
    let (_dir, path) = course_folder(false);
    let files = package(&path);
    let module = &files[&resource_dirs(&files)[0].replace("resource.xml", "module.xml")];
    assert!(module.contains("<sectionnumber>0</sectionnumber>"), "{module}");
}

#[test]
fn should_store_the_file_under_its_sha1() {
    let (dir, path) = course_folder(true);
    let hash = sha1_of(&dir.path().join(DOC));
    let files = package(&path);
    let stored = &files[&format!("files/{}/{hash}", &hash[..2])];
    assert_eq!(stored, &std::fs::read_to_string(dir.path().join(DOC)).unwrap());
}

#[test]
fn should_list_the_file_in_files_xml_with_name_size_and_mimetype() {
    let (dir, path) = course_folder(true);
    let hash = sha1_of(&dir.path().join(DOC));
    let size = std::fs::metadata(dir.path().join(DOC)).unwrap().len();
    let listing = &package(&path)["files.xml"];
    for expected in [format!("contenthash=\"{hash}\""), "<filename>convention-2026.md</filename>".into(), "<component>mod_resource</component>".into(), "<filearea>content</filearea>".into(), format!("<filesize>{size}</filesize>"), "<mimetype>text/markdown</mimetype>".into()] {
        assert!(listing.contains(&expected), "{expected} not in {listing}");
    }
}

#[test]
fn should_point_the_activity_inforef_at_the_file() {
    let (dir, path) = course_folder(true);
    let hash = sha1_of(&dir.path().join(DOC));
    let files = package(&path);
    let listing = &files["files.xml"];
    let at = listing.find(&format!("contenthash=\"{hash}\"")).unwrap();
    let id: String = listing[..at].rsplit("<file id=\"").next().unwrap().chars().take_while(char::is_ascii_digit).collect();
    let inforef = &files[&resource_dirs(&files)[0].replace("resource.xml", "inforef.xml")];
    assert!(inforef.contains(&format!("<file><id>{id}</id></file>")), "{id} not in {inforef}");
}

#[test]
fn should_fail_naming_the_file_when_a_visible_document_is_missing() {
    let (dir, path) = course_folder(true);
    std::fs::remove_file(dir.path().join(DOC)).unwrap();
    let plan = plan_course(&load_course(&path).unwrap());
    let error = mbz_bytes_in(&plan, dir.path()).unwrap_err();
    assert!(error.to_string().contains("convention-2026.md"), "{error}");
}

#[test]
fn should_skip_a_file_over_the_size_limit() {
    let (dir, path) = course_folder(true);
    std::fs::File::create(dir.path().join(DOC)).unwrap().set_len(51 * 1024 * 1024).unwrap();
    assert!(resource_dirs(&package(&path)).is_empty());
}

#[test]
fn should_produce_identical_bytes_twice() {
    let (dir, path) = course_folder(true);
    let plan = plan_course(&load_course(&path).unwrap());
    assert_eq!(mbz_bytes_in(&plan, dir.path()).unwrap(), mbz_bytes_in(&plan, dir.path()).unwrap());
}

#[test]
fn should_keep_the_old_package_unchanged_when_no_document_is_visible() {
    let (dir, path) = course_folder(true);
    set_visible(dir.path(), DOC, false);
    let plan = plan_course(&load_course(&path).unwrap());
    assert_eq!(mbz_bytes_in(&plan, dir.path()).unwrap(), mbz_bytes(&plan).unwrap());
}

#[test]
fn should_warn_when_a_visible_document_is_over_the_size_limit() {
    use moodle_craft_application::all_issues;
    use moodle_craft_infrastructure::FileSources;
    let (dir, path) = course_folder(true);
    std::fs::File::create(dir.path().join(DOC)).unwrap().set_len(51 * 1024 * 1024).unwrap();
    let issues = all_issues(&load_course(&path).unwrap(), &FileSources { base: dir.path().into() });
    assert!(issues.iter().any(|i| i.code == "MATERIAL_TOO_BIG" && i.message.contains("convention-2026.md")), "{issues:?}");
}

#[test]
fn should_pack_a_visible_document_that_is_not_a_registered_source() {
    let (dir, path) = course_folder(false);
    std::fs::write(dir.path().join("sources/slides.md"), "# Slides\n").unwrap();
    set_visible(dir.path(), "sources/slides.md", true);
    let files = package(&path);
    assert!(files["files.xml"].contains("<filename>slides.md</filename>"));
    assert_eq!(resource_dirs(&files).len(), 2);
}

#[test]
fn should_refuse_a_visible_document_outside_the_course_folder() {
    use moodle_craft_application::MaterialPlan;
    let (dir, _) = course_folder(false);
    std::fs::write(dir.path().parent().unwrap().join("outside.md"), "secret").unwrap();
    for file in ["../outside.md", "/etc/hostname", "sources/../../outside.md"] {
        let mut plan = moodle_craft_application::plan_course(&load_course(&dir.path().join("course.toml")).unwrap());
        plan.general_materials = vec![MaterialPlan { title: "x".into(), file: file.into() }];
        assert!(mbz_bytes_in(&plan, dir.path()).is_err(), "{file}");
    }
}

#[test]
fn should_write_a_url_activity_in_the_general_section_for_each_link() {
    let (dir, path) = course_folder(false);
    moodle_craft_infrastructure::add_link(dir.path(), "Clase 1 & más", "https://example.org/v?a=1&b=2").unwrap();
    let files = package(&path);
    let url = files.iter().find(|(k, _)| k.starts_with("activities/url_") && k.ends_with("/url.xml")).expect("a url activity").1;
    assert!(url.contains("<name>Clase 1 &amp; más</name>") && url.contains("<externalurl>https://example.org/v?a=1&amp;b=2</externalurl>"), "{url}");
    let module = &files[&files.keys().find(|k| k.starts_with("activities/url_") && k.ends_with("/module.xml")).unwrap().clone()];
    assert!(module.contains("<modulename>url</modulename>") && module.contains("<sectionnumber>0</sectionnumber>"), "{module}");
    assert!(files["moodle_backup.xml"].contains("<modulename>url</modulename>"));
}
