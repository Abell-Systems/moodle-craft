//! Is there a newer release? Pure logic over the JSON GitHub serves for `/releases/latest`.

/// The latest release and the installer for this platform, if it lists one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The release page, to open in a browser.
    pub url: String,
    pub asset_url: Option<String>,
    /// Lowercase hex SHA-256 of the installer, as GitHub publishes it.
    pub sha256: Option<String>,
}

/// The installer to look for: the MSI on Windows, the `.deb` on Linux, nothing elsewhere.
pub fn asset_name() -> Option<&'static str> {
    if cfg!(windows) {
        Some("moodle-craft-windows-x86_64.msi")
    } else if cfg!(target_os = "linux") {
        Some("moodle-craft-linux-x86_64.deb")
    } else {
        None
    }
}

fn parts(version: &str) -> Option<[u64; 3]> {
    let mut it = version.split('.').map(|p| p.parse::<u64>().ok());
    let v = [it.next()??, it.next()??, it.next()??];
    it.next().is_none().then_some(v)
}

/// True when `latest` is a higher `x.y.z` than `current`; anything unparsable is not newer.
pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!((parts(latest), parts(current)), (Some(l), Some(c)) if l > c)
}

/// Read a `/releases/latest` answer; `None` unless the tag is exactly `vX.Y.Z`.
pub fn parse_latest(json: &str, asset_name: &str) -> Option<Release> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let version = v["tag_name"].as_str()?.strip_prefix('v')?;
    parts(version)?;
    let asset = v["assets"].as_array()?.iter().find(|a| a["name"] == asset_name);
    let sha256 = asset
        .and_then(|a| a["digest"].as_str())
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .map(str::to_string);
    Some(Release {
        version: version.to_string(),
        url: v["html_url"].as_str()?.to_string(),
        asset_url: asset.and_then(|a| a["browser_download_url"].as_str()).map(str::to_string),
        sha256,
    })
}
