//! Looks for a newer release on GitHub and downloads its installer, checking the SHA-256 GitHub publishes.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use moodle_craft_application::{asset_name, is_newer, parse_latest, Release};
use moodle_craft_domain::SpecError;
use sha2::{Digest, Sha256};

/// The public repository's latest release.
pub const RELEASES_API: &str = "https://api.github.com/repos/Abell-Systems/moodle-craft/releases/latest";
const MAX_INSTALLER: u64 = 200 * 1024 * 1024;

fn agent(current: &str, timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(timeout)).user_agent(format!("moodle-craft/{current}")).build().into()
}

/// The newest release when it is newer than `current`. Any failure (offline, rate limit, odd answer) is `None`:
/// not finding out about an update is never worth bothering anyone.
pub fn fetch_latest(api_url: &str, current: &str) -> Option<Release> {
    let name = asset_name()?;
    let mut response = agent(current, Duration::from_secs(5)).get(api_url).header("Accept", "application/vnd.github+json").call().ok()?;
    let release = parse_latest(&response.body_mut().read_to_string().ok()?, name)?;
    is_newer(&release.version, current).then_some(release)
}

/// Download the installer into `dir`; it exists afterwards only if its SHA-256 equals the release's digest.
pub fn download_verified(release: &Release, dir: &Path) -> Result<PathBuf, SpecError> {
    let url = release.asset_url.as_deref().ok_or_else(|| SpecError("Esta versión no trae instalador para tu sistema.".into()))?;
    let expected = release.sha256.as_deref().ok_or_else(|| SpecError("La versión nueva no publica su suma de comprobación; no la instalo.".into()))?;
    let file = url.rsplit('/').next().filter(|f| !f.is_empty()).unwrap_or("moodle-craft-installer");
    let (part, done) = (dir.join(format!("{file}.part")), dir.join(file));
    let failed = |e: &dyn std::fmt::Display| SpecError(format!("No se pudo descargar la versión nueva: {e}"));

    let mut response = agent(&release.version, Duration::from_secs(300)).get(url).call().map_err(|e| failed(&e))?;
    let mut reader = response.body_mut().with_config().limit(MAX_INSTALLER).reader();
    let mut out = std::fs::File::create(&part).map_err(|e| failed(&e))?;
    let (mut hash, mut buf) = (Sha256::new(), [0u8; 64 * 1024]);
    let copied = (|| -> std::io::Result<()> {
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                return out.flush();
            }
            hash.update(&buf[..n]);
            out.write_all(&buf[..n])?;
        }
    })();
    drop(out);
    if let Err(e) = copied {
        let _ = std::fs::remove_file(&part);
        return Err(failed(&e));
    }
    let actual: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if actual != expected {
        let _ = std::fs::remove_file(&part);
        return Err(SpecError("La descarga no coincide con la suma de comprobación publicada; no la instalo.".into()));
    }
    std::fs::rename(&part, &done).map_err(|e| failed(&e))?;
    Ok(done)
}

/// The `cmd` line that installs `msi` over the current version, waits for it, and then opens `exe` again
/// (also when the install was cancelled, so the window always comes back).
pub fn update_script(msi: &Path, exe: &Path) -> String {
    format!(r#"start /wait "" msiexec /i "{}" /passive /norestart & start "" "{}""#, msi.display(), exe.display())
}

/// The program and arguments that run the update: only Windows has one (the `.deb` needs root).
pub fn install_command(msi: &Path, exe: &Path) -> Option<(String, String)> {
    cfg!(windows).then(|| ("cmd".to_string(), format!("/C {}", update_script(msi, exe))))
}

/// Start the installer and return at once; the caller then closes the window so the files can be replaced.
/// When the installer ends, `exe` opens again.
pub fn run_installer(path: &Path, exe: &Path) -> Result<(), SpecError> {
    let (program, args) = install_command(path, exe).ok_or_else(|| SpecError("Este sistema no instala la actualización desde la ventana.".into()))?;
    let mut command = std::process::Command::new(program);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::raw_arg(&mut command, args);
    #[cfg(not(windows))]
    command.arg(args);
    command.spawn().map(drop).map_err(|e| SpecError(format!("No se pudo iniciar el instalador: {e}")))
}
