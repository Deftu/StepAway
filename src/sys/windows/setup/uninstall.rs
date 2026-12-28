use anyhow::{Context, Result};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::existing::{self, Existing, Kind};
use super::files::{self, EXE_NAME};
use super::install::warn_on_error;
use super::lock::SetupLock;
use super::options::Scope;
use super::progress::{Progress, Step};
use super::worker::{self, Task};
use super::{elevation, location, msi, registry, running_app, shortcuts};
use crate::{autostart, paths};

const STARTED: f32 = 0.05;
const APP_CLOSED: f32 = 0.3;
const FILES_REMOVED: f32 = 0.7;

/// Removes `existing`, and the user's settings and logs if asked to. Blocks until that is done.
pub fn uninstall(
    existing: &Existing,
    remove_settings: bool,
    report: &dyn Fn(Progress),
) -> Result<()> {
    let _lock = SetupLock::acquire()?;

    report(Step::ClosingApp.at(STARTED));
    running_app::close(&[existing.location.join(EXE_NAME)])?;

    if existing.scope == Scope::AllUsers || existing.location.exists() {
        remove(existing, report)?;
    }

    report(Step::Finishing.at(FILES_REMOVED));
    if existing.scope == Scope::CurrentUser {
        unregister(existing.scope)?;
    }
    if existing.kind != Kind::Setup {
        warn_on_error(registry::remove_old_package_notes());
    }
    // Another copy would still be using these.
    if existing::find_all().is_empty() {
        warn_on_error(autostart::set_enabled(false));
        warn_on_error(registry::remove_startup_approval());
        warn_on_error(registry::remove_notification_identity());
    }
    if remove_settings {
        remove_user_files()?;
    }

    report(Step::Done.at(1.0));
    log::info!("Removed {}", existing.location.display());
    Ok(())
}

/// Like [`uninstall`], for whatever was found.
pub fn remove_found(
    existing: Option<&Existing>,
    remove_settings: bool,
    report: &dyn Fn(Progress),
) -> Result<PathBuf> {
    let existing = existing.context("Step Away isn't installed, so there's nothing to remove.")?;
    uninstall(existing, remove_settings, report)?;
    Ok(existing.location.clone())
}

fn remove(existing: &Existing, report: &dyn Fn(Progress)) -> Result<()> {
    let needs_elevation = !elevation::is_elevated()
        && (existing.scope == Scope::AllUsers || !location::is_writable(&existing.location));
    if needs_elevation {
        let task = Task::Uninstall {
            scope: existing.scope,
            location: existing.location.clone(),
        };
        worker::run_elevated(&task, report, APP_CLOSED)
    } else {
        remove_elevated(existing.scope, &existing.location, report)
    }
}

/// What the elevated process does of an uninstall. `location` only selects a machine-wide copy, which
/// is looked up again here.
pub fn remove_elevated(scope: Scope, location: &Path, report: &dyn Fn(Progress)) -> Result<()> {
    report(Step::RemovingFiles.at(APP_CLOSED));
    let package = existing::find_all()
        .into_iter()
        .find_map(|existing| match existing.kind {
            Kind::Msi { product_code } if location::same(&existing.location, location) => {
                Some(product_code)
            }
            _ => None,
        });
    if scope == Scope::AllUsers
        && let Some(product_code) = package
    {
        return msi::remove(&product_code);
    }

    files::remove_installed(location)
        .context("Couldn't remove Step Away. Close it from the tray and try again.")?;
    if scope == Scope::AllUsers {
        unregister(scope)?;
    }
    Ok(())
}

fn unregister(scope: Scope) -> Result<()> {
    warn_on_error(shortcuts::remove(scope));
    registry::remove(scope)
        .context("Couldn't remove Step Away from the list of installed apps. Try again.")
}

fn remove_user_files() -> Result<()> {
    // Both folders are named after the app and hold nothing but its own files.
    let logs = paths::log_dir().and_then(|logs| logs.parent().map(Path::to_path_buf));
    for folder in [paths::data_dir(), logs].into_iter().flatten() {
        match fs::remove_dir_all(&folder) {
            Err(err) if err.kind() != ErrorKind::NotFound => {
                return Err(err).with_context(|| {
                    format!(
                        "Step Away is gone, but some settings are left in {}.",
                        folder.display()
                    )
                });
            }
            _ => {}
        }
    }
    Ok(())
}
