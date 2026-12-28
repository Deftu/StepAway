//! The entry in the list of installed apps.

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE, Value};

use super::command_line::{SILENT_SWITCH, UNINSTALL_FLAG};
use super::existing::{Existing, Kind, REPLACES_OLD_PACKAGES};
use super::files::{EXE_NAME, OLD_UNINSTALLER_NAME};
use super::options::Scope;
use crate::identity::{APP_ID, APP_NAME};

const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
const STARTUP_APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const PUBLISHER: &str = "Deftu";
const ERROR_FILE_NOT_FOUND: i32 = 0x80070002_u32 as i32;

pub fn read(scope: Scope) -> Option<Existing> {
    let key = root(scope).open(entry_path()).ok()?;
    let uninstaller = key.get_string("UninstallString").ok()?;
    let kind = if uninstaller.to_lowercase().contains(OLD_UNINSTALLER_NAME) {
        if !REPLACES_OLD_PACKAGES {
            return None;
        }
        Kind::OldSetup
    } else {
        Kind::Setup
    };

    // Versions up to 0.6.0 wrote the location in quotes.
    let location = key.get_string("InstallLocation").ok()?;
    let location = location.trim_matches('"').trim_end_matches('\\');
    if location.is_empty() {
        return None;
    }

    Some(Existing {
        location: PathBuf::from(location),
        scope,
        version: key.get_string("DisplayVersion").ok(),
        kind,
    })
}

pub fn write(scope: Scope, location: &Path) -> Result<()> {
    let exe = location.join(EXE_NAME);
    let size = exe.metadata()?.len();
    let location = location.to_str().context("the location is not UTF-8")?;
    let exe = exe.to_str().context("the location is not UTF-8")?;
    let uninstall = format!("\"{exe}\" {UNINSTALL_FLAG}");

    // An older installer may have left values that no longer apply.
    remove(scope)?;
    let key = root(scope).create(entry_path())?;
    key.set_string("DisplayName", APP_NAME)?;
    key.set_string("DisplayIcon", exe)?;
    key.set_string("DisplayVersion", env!("CARGO_PKG_VERSION"))?;
    key.set_string("Publisher", PUBLISHER)?;
    key.set_string("InstallLocation", location)?;
    key.set_string("UninstallString", &uninstall)?;
    key.set_string(
        "QuietUninstallString",
        format!("{uninstall} {SILENT_SWITCH}"),
    )?;
    key.set_string("URLInfoAbout", env!("CARGO_PKG_REPOSITORY"))?;
    key.set_u32("EstimatedSize", u32::try_from(size / 1024)?)?;
    key.set_u32("NoModify", 1)?;
    key.set_u32("NoRepair", 1)?;
    Ok(())
}

pub fn remove(scope: Scope) -> Result<()> {
    remove_tree(root(scope), &entry_path())
}

/// Removes what notifications registered for this user.
pub fn remove_notification_identity() -> Result<()> {
    remove_tree(
        CURRENT_USER,
        &format!(r"Software\Classes\AppUserModelId\{APP_ID}"),
    )
}

/// Removes the switch that Task Manager keeps for the autostart entry.
pub fn remove_startup_approval() -> Result<()> {
    let removed = CURRENT_USER
        .options()
        .write()
        .open(STARTUP_APPROVED_KEY)
        .and_then(|key| key.remove_value(APP_NAME));
    match removed {
        Err(err) if err.code().0 != ERROR_FILE_NOT_FOUND => {
            Err(err).context("failed to remove the Task Manager autostart switch")
        }
        _ => Ok(()),
    }
}

/// Older installers remembered their folder and shortcuts here.
pub fn remove_old_package_notes() -> Result<()> {
    if !REPLACES_OLD_PACKAGES {
        return Ok(());
    }
    remove_tree(CURRENT_USER, &format!(r"Software\{PUBLISHER}\{APP_NAME}"))
}

/// The entry as it was, to put back when an update fails.
pub struct Snapshot {
    scope: Scope,
    values: Vec<(String, Value)>,
}

impl Snapshot {
    pub fn take(scope: Scope) -> Result<Self> {
        let values = match root(scope).open(entry_path()) {
            Ok(key) => key.values()?.collect(),
            Err(err) if err.code().0 == ERROR_FILE_NOT_FOUND => Vec::new(),
            Err(err) => return Err(err.into()),
        };
        Ok(Self { scope, values })
    }

    pub fn restore(&self) -> Result<()> {
        remove(self.scope)?;
        if self.values.is_empty() {
            return Ok(());
        }

        let key = root(self.scope).create(entry_path())?;
        for (name, value) in &self.values {
            key.set_value(name, value)?;
        }
        Ok(())
    }
}

fn root(scope: Scope) -> &'static Key {
    match scope {
        Scope::CurrentUser => CURRENT_USER,
        Scope::AllUsers => LOCAL_MACHINE,
    }
}

fn entry_path() -> String {
    format!(r"{UNINSTALL_KEY}\{APP_NAME}")
}

fn remove_tree(root: &Key, path: &str) -> Result<()> {
    match root.remove_tree(path) {
        Err(err) if err.code().0 != ERROR_FILE_NOT_FOUND => {
            Err(err).with_context(|| format!("failed to remove the registry key {path}"))
        }
        _ => Ok(()),
    }
}
