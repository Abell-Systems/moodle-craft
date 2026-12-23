use moodle_craft_infrastructure::{add_link, parse_course, read_links, remove_link};

#[test]
fn should_remember_added_links_in_order_and_remove_one_by_address() {
    let dir = tempfile::tempdir().unwrap();
    add_link(dir.path(), "Clase 1", "https://youtu.be/abc").unwrap();
    add_link(dir.path(), "Clase 2", "https://example.org/v?a=1&b=2").unwrap();
    let links = read_links(dir.path());
    assert_eq!(links.iter().map(|l| (l.title.as_str(), l.url.as_str())).collect::<Vec<_>>(), [("Clase 1", "https://youtu.be/abc"), ("Clase 2", "https://example.org/v?a=1&b=2")]);
    remove_link(dir.path(), "https://youtu.be/abc");
    assert_eq!(read_links(dir.path()).len(), 1);
}

#[test]
fn should_refuse_an_address_that_is_not_a_web_link_saying_why_in_spanish() {
    let dir = tempfile::tempdir().unwrap();
    for bad in ["youtu.be/abc", "javascript:alert(1)", "file:///etc/passwd", "https://a b.com", ""] {
        let error = add_link(dir.path(), "x", bad).unwrap_err();
        assert!(error.contains("https://"), "{bad}: {error}");
    }
    assert!(read_links(dir.path()).is_empty());
}

#[test]
fn should_use_the_address_as_title_when_none_is_given_and_drop_tabs_from_titles() {
    let dir = tempfile::tempdir().unwrap();
    add_link(dir.path(), "  ", "https://example.org/a").unwrap();
    add_link(dir.path(), "Con\ttab", "https://example.org/b").unwrap();
    let titles: Vec<String> = read_links(dir.path()).into_iter().map(|l| l.title).collect();
    assert_eq!(titles, ["https://example.org/a", "Con tab"]);
}

#[test]
fn should_give_the_links_of_the_course_folder_to_the_course() {
    let dir = tempfile::tempdir().unwrap();
    add_link(dir.path(), "Clase 1", "https://youtu.be/abc").unwrap();
    let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini/course.toml")).unwrap();
    let course = parse_course(&text, dir.path()).unwrap();
    assert_eq!(course.links.len(), 1);
}
