use anyhow::{Context, Result};
use gpui::App;
use std::env;
use std::path::PathBuf;

/// The path that starts this copy of the app again.
///
/// Inside an AppImage the executable sits on a mount that is gone after exit, so this is the image.
pub fn launch_path() -> Result<PathBuf> {
    match appimage() {
        Some(path) => Ok(path),
        None => env::current_exe().context("failed to resolve the executable path"),
    }
}

pub fn prepare_restart(cx: &mut App) {
    if let Some(path) = appimage() {
        cx.set_restart_path(path);
    }
}

/// The platform key to look up in the update manifest, or `None` when the package manager is the one
/// to update this copy.
pub fn update_target() -> Option<String> {
    appimage().map(|_| format!("linux-{}", env::consts::ARCH))
}

fn appimage() -> Option<PathBuf> {
    env::var_os("APPIMAGE").map(PathBuf::from)
}
