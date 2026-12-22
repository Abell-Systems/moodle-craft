use moodle_craft_application::{is_newer, parse_latest};

const DIGEST: &str = "2dbd08d6f2fc9f7161f678503147b36195b5041db0c27c41e8ffcea927df1212";

fn release(tag: &str, digest: &str) -> String {
    format!(
        r#"{{"tag_name":"{tag}","html_url":"https://example.test/r","assets":[
        {{"name":"other.zip","browser_download_url":"https://example.test/other.zip","digest":"sha256:{DIGEST}"}},
        {{"name":"app.msi","browser_download_url":"https://example.test/app.msi","digest":"{digest}"}}]}}"#
    )
}

#[test]
fn should_find_the_msi_and_its_digest_when_the_release_lists_it() {
    let r = parse_latest(&release("v0.3.0", &format!("sha256:{DIGEST}")), "app.msi").unwrap();
    assert_eq!(r.version, "0.3.0");
    assert_eq!(r.url, "https://example.test/r");
    assert_eq!(r.asset_url.as_deref(), Some("https://example.test/app.msi"));
    assert_eq!(r.sha256.as_deref(), Some(DIGEST));
}

#[test]
fn should_ignore_a_prerelease_tag() {
    assert!(parse_latest(&release("v0.3.0-rc1", "sha256:x"), "app.msi").is_none());
    assert!(parse_latest(&release("0.3.0", "sha256:x"), "app.msi").is_none());
}

#[test]
fn should_return_none_when_the_json_is_not_a_release() {
    assert!(parse_latest("not json", "app.msi").is_none());
    assert!(parse_latest(r#"{"message":"rate limited"}"#, "app.msi").is_none());
}

#[test]
fn should_not_trust_a_digest_that_is_not_64_hex_chars() {
    for bad in ["sha256:abc", "md5:2dbd", "", &format!("sha256:{}", "Z".repeat(64))] {
        let r = parse_latest(&release("v0.3.0", bad), "app.msi").unwrap();
        assert_eq!(r.sha256, None, "{bad}");
    }
}

#[test]
fn should_compare_versions_numerically_when_a_component_has_two_digits() {
    assert!(is_newer("0.10.0", "0.9.0"));
    assert!(is_newer("1.0.0", "0.99.99"));
}

#[test]
fn should_not_offer_an_update_when_versions_are_equal_or_older() {
    assert!(!is_newer("0.2.0", "0.2.0"));
    assert!(!is_newer("0.1.9", "0.2.0"));
    assert!(!is_newer("junk", "0.2.0"));
}
