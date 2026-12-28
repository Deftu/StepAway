mod place;

use anyhow::{Result, anyhow};
use std::path::{Path, PathBuf};

use super::existing::{self, Kind};
use super::files::EXE_NAME;
use super::location::{self, validate_location};
use super::lock::SetupLock;
use super::options::{Options, Scope};
use super::progress::{Progress, Step};
use super::worker::{self, Task};
use super::{elevation, registry, running_app};
use crate::autostart;
use place::{forget, place, register};

const STARTED: f32 = 0.02;
const APP_CLOSED: f32 = 0.1;
const COPIED: f32 = 0.7;
const REPLACED: f32 = 0.9;

/// Whether [`install`] will make Windows ask for permission.
pub fn needs_elevation(options: &Options) -> bool {
    !elevation::is_elevated()
        && (options.scope == Scope::AllUsers
            || existing::find_all()
                .iter()
                .any(|existing| existing.scope == Scope::AllUsers)
            || !location::is_writable(&options.location))
}

/// Installs this executable and removes any other copy. Blocks until that is done.
///
/// A copy that is running gets closed, and is not started again.
pub fn install(options: &Options, report: &dyn Fn(Progress)) -> Result<()> {
    let _lock = SetupLock::acquire()?;
    validate_location(&options.location).map_err(|reason| anyhow!(reason))?;
    let replaced = existing::find_all();

    report(Step::ClosingApp.at(STARTED));
    let exes: Vec<PathBuf> = replaced
        .iter()
        .map(|existing| &existing.location)
        .chain([&options.location])
        .map(|location| location.join(EXE_NAME))
        .collect();
    running_app::close(&exes)?;

    let placed = if needs_elevation(options) {
        let task = Task::Install {
            scope: options.scope,
            location: options.location.clone(),
            desktop_shortcut: options.desktop_shortcut,
        };
        worker::run_elevated(&task, report, APP_CLOSED)?;
        None
    } else {
        place(
            options.scope,
            &options.location,
            options.desktop_shortcut,
            report,
        )?
    };

    report(Step::Finishing.at(REPLACED));
    if options.scope == Scope::CurrentUser {
        register(
            options.scope,
            &options.location,
            options.desktop_shortcut,
            placed,
        )?;
    }
    for existing in &replaced {
        if existing.scope == Scope::CurrentUser {
            forget(existing, options.scope, &options.location);
        }
    }
    if replaced.iter().any(|existing| existing.kind != Kind::Setup) {
        warn_on_error(registry::remove_old_package_notes());
    }
    warn_on_error(autostart::set_enabled_for(
        &options.location.join(EXE_NAME),
        options.launch_on_boot,
    ));

    report(Step::Done.at(1.0));
    log::info!("Installed to {}", options.location.display());
    Ok(())
}

/// What the elevated process does of an install. The rest belongs to the user who started it, who
/// is not always the administrator that gave permission.
pub fn install_elevated(
    scope: Scope,
    location: &Path,
    desktop_shortcut: bool,
    report: &dyn Fn(Progress),
) -> Result<()> {
    validate_location(location).map_err(|reason| anyhow!(reason))?;
    if let Some(placed) = place(scope, location, desktop_shortcut, report)? {
        placed.finish();
    }
    Ok(())
}

/// For steps the app works without.
pub fn warn_on_error(result: Result<()>) {
    if let Err(err) = result {
        log::warn!("{err:#}");
    }
}
