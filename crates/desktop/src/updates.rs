//! Is there a newer version, and installing it: headless state the window draws.

use std::sync::mpsc::{channel, Receiver};

use moodle_craft_application::Release;
use moodle_craft_infrastructure::{download_verified, fetch_latest, run_installer};

#[derive(Debug, Clone, PartialEq)]
pub enum UpdateState {
    Idle,
    Checking,
    Available(Release),
    Downloading,
    Failed(String),
    /// The installer is running: the window must close so its files can be replaced.
    Closing,
}

enum Msg {
    Found(Option<Release>),
    Installed,
    Failed(String),
}

pub struct Updates {
    state: UpdateState,
    rx: Option<Receiver<Msg>>,
}

impl Updates {
    /// Never touches the network.
    pub fn off() -> Updates {
        Updates { state: UpdateState::Idle, rx: None }
    }

    /// Ask `api_url` in the background whether something newer than `current` exists.
    pub fn check(api_url: String, current: String) -> Updates {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Found(fetch_latest(&api_url, &current)));
        });
        Updates { state: UpdateState::Checking, rx: Some(rx) }
    }

    /// Take in what the worker reported; call every frame.
    pub fn poll(&mut self) -> &UpdateState {
        if let Some(msg) = self.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.state = match msg {
                Msg::Found(Some(release)) => UpdateState::Available(release),
                Msg::Found(None) => UpdateState::Idle,
                Msg::Installed => UpdateState::Closing,
                Msg::Failed(reason) => UpdateState::Failed(reason),
            };
        }
        &self.state
    }

    pub fn busy(&self) -> bool {
        matches!(self.state, UpdateState::Checking | UpdateState::Downloading)
    }

    /// Download the installer, check it and start it, in the background.
    pub fn install(&mut self) {
        let UpdateState::Available(release) = self.state.clone() else { return };
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let result = tempfile_dir().and_then(|dir| download_verified(&release, &dir)).and_then(|path| {
                let exe = std::env::current_exe().map_err(|e| moodle_craft_domain::SpecError(format!("No se sabe dónde está instalado el programa: {e}")))?;
                run_installer(&path, &exe)
            });
            let _ = tx.send(result.map_or_else(|e| Msg::Failed(e.0), |()| Msg::Installed));
        });
        self.state = UpdateState::Downloading;
        self.rx = Some(rx);
    }
}

/// A fresh folder for the installer, left behind on purpose: the installer runs after this process exits.
fn tempfile_dir() -> Result<std::path::PathBuf, moodle_craft_domain::SpecError> {
    let dir = std::env::temp_dir().join(format!("moodle-craft-update-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| moodle_craft_domain::SpecError(format!("No se pudo preparar la descarga: {e}")))?;
    Ok(dir)
}
