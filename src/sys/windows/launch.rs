use anyhow::{Context, Result};
use gpui::App;
use std::env;
use std::path::PathBuf;

/// The path that starts this copy of the app again.
pub fn launch_path() -> Result<PathBuf> {
    env::current_exe().context("failed to resolve the executable path")
}

/// The installer starts the new version itself.
pub fn prepare_restart(_: &mut App) {}

/// The platform key to look up in the update manifest.
pub fn update_target() -> Option<String> {
    // Only the NSIS installer leaves its uninstaller beside the executable. Installs made from the
    // MSI have to be updated by another MSI.
    let installed_by_nsis = env::current_exe()
        .ok()?
        .with_file_name("uninstall.exe")
        .exists();
    let package = if installed_by_nsis { "nsis" } else { "msi" };
    Some(format!("windows-{}-{package}", env::consts::ARCH))
}
