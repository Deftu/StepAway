use anyhow::{Context, Result};
use gpui::App;
use std::env;
use std::path::PathBuf;

/// The path that starts this copy of the app again.
pub fn launch_path() -> Result<PathBuf> {
    env::current_exe().context("failed to resolve the executable path")
}

/// An update replaces the bundle in place, so the current path still works.
pub fn prepare_restart(_: &mut App) {}

/// The platform key to look up in the update manifest.
pub fn update_target() -> Option<String> {
    Some(format!("darwin-{}", env::consts::ARCH))
}
