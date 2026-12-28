use anyhow::{Context, Result};
use std::env;
use std::path::Path;

use super::super::existing::{self, Existing, Kind};
use super::super::files::{self, EXE_NAME, Placed, Staged};
use super::super::options::Scope;
use super::super::progress::{Progress, Step};
use super::super::registry::{self, Snapshot};
use super::super::{location, msi, shortcuts};
use super::{APP_CLOSED, COPIED, warn_on_error};

/// Puts the files in place, along with everything else that concerns the whole computer.
///
/// Returns the files if they still have to be registered for the user.
pub fn place(
    scope: Scope,
    location: &Path,
    desktop_shortcut: bool,
    report: &dyn Fn(Progress),
) -> Result<Option<Placed>> {
    let source =
        env::current_exe().context("Couldn't find the setup files. Download them again.")?;
    let staged = if location::same(&source, &location.join(EXE_NAME)) {
        None
    } else {
        let report_copy = |fraction: f32| {
            report(Step::CopyingFiles.at(APP_CLOSED + (COPIED - APP_CLOSED) * fraction));
        };
        report_copy(0.0);
        let staged = Staged::copy(&source, location, &report_copy).context(
            "Couldn't copy Step Away to that folder. Check that the drive has space and try again.",
        )?;
        Some(staged)
    };

    let machine_wide: Vec<Existing> = existing::find_all()
        .into_iter()
        .filter(|existing| existing.scope == Scope::AllUsers)
        .collect();
    // Before the new file gets its final name, since the package would remove whatever has it.
    let mut package_removed = false;
    for existing in &machine_wide {
        if let Kind::Msi { product_code } = &existing.kind {
            report(Step::RemovingOldVersion.at(COPIED));
            msi::remove(product_code)?;
            package_removed = true;
        }
    }

    let mut placed = staged
        .map(Staged::commit)
        .transpose()
        .context("Couldn't replace the old version. Close Step Away and try again.")?;
    // The old version cannot come back once its package is gone, so the new one stays from here on.
    if package_removed && let Some(placed) = placed.take() {
        placed.finish();
    }
    if scope == Scope::AllUsers {
        register(scope, location, desktop_shortcut, placed.take())?;
    }
    for existing in &machine_wide {
        if !matches!(existing.kind, Kind::Msi { .. }) {
            forget(existing, scope, location);
        }
    }
    Ok(placed)
}

/// Adds the install to Windows' list, or puts the old version back if that fails.
pub fn register(
    scope: Scope,
    location: &Path,
    desktop_shortcut: bool,
    placed: Option<Placed>,
) -> Result<()> {
    let registered = Snapshot::take(scope).and_then(|before| {
        registry::write(scope, location).inspect_err(|_| warn_on_error(before.restore()))
    });
    match (registered, placed) {
        (Ok(()), Some(placed)) => placed.finish(),
        (Ok(()), None) => {}
        (Err(err), placed) => {
            if let Some(placed) = placed {
                placed.roll_back();
            }
            return Err(err.context("Couldn't add Step Away to Windows. Try again."));
        }
    }

    warn_on_error(shortcuts::update(scope, location, desktop_shortcut));
    Ok(())
}

/// Removes what is left of a copy after its replacement went to `location`.
pub fn forget(old: &Existing, scope: Scope, location: &Path) {
    if location::same(&old.location, location) {
        files::remove_old_uninstaller(&old.location);
    } else {
        warn_on_error(files::remove_installed(&old.location));
    }
    if old.scope != scope {
        warn_on_error(registry::remove(old.scope));
        warn_on_error(shortcuts::remove(old.scope));
    }
}
