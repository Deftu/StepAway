//! Puts the executable in place and takes it away again.
//!
//! Updates move the old executable aside instead of overwriting it, which Windows allows even while
//! it is running, and keep it until everything else has worked.

mod replace;
#[cfg(test)]
mod tests;

use anyhow::{Context, Result};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

pub use replace::{Placed, Staged};

pub const EXE_NAME: &str = concat!(env!("CARGO_PKG_NAME"), ".exe");
/// The only other file that versions up to 0.6.0 installed.
pub const OLD_UNINSTALLER_NAME: &str = "uninstall.exe";

const NEW_SUFFIX: &str = ".new";
const BACKUP_SUFFIX: &str = ".old";
/// Virus scanners and exiting processes can hold on to a file for a moment.
const RETRY_FOR: Duration = Duration::from_secs(5);
const RETRY_INTERVAL: Duration = Duration::from_millis(200);

/// Removes what was installed to `location`, then the folder if nothing else is in it.
pub fn remove_installed(location: &Path) -> Result<()> {
    let exe = location.join(EXE_NAME);
    retry(|| remove_file(&exe)).with_context(|| format!("could not remove {}", exe.display()))?;
    remove_old_uninstaller(location);
    remove_leftovers(location);
    remove_empty_folders(&[location.to_path_buf()]);
    Ok(())
}

pub fn remove_old_uninstaller(location: &Path) {
    let uninstaller = location.join(OLD_UNINSTALLER_NAME);
    if let Err(err) = remove_file(&uninstaller) {
        log::warn!("Could not remove {}: {err}", uninstaller.display());
    }
}

/// The process ID keeps the name free even while an old backup is still in use.
fn temp_path(location: &Path, suffix: &str) -> PathBuf {
    location.join(format!("{EXE_NAME}.{}{suffix}", std::process::id()))
}

fn remove_leftovers(location: &Path) {
    let Ok(entries) = fs::read_dir(location) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let is_leftover = name.to_str().is_some_and(|name| {
            name.strip_prefix(EXE_NAME)
                .is_some_and(|rest| rest.ends_with(NEW_SUFFIX) || rest.ends_with(BACKUP_SUFFIX))
        });
        if is_leftover && let Err(err) = fs::remove_file(entry.path()) {
            log::warn!("Could not remove {}: {err}", entry.path().display());
        }
    }
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// Folders with something in them stay, since `remove_dir` refuses those.
fn remove_empty_folders(folders: &[PathBuf]) {
    for folder in folders {
        match fs::remove_dir(folder) {
            Err(err)
                if !matches!(
                    err.kind(),
                    ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty
                ) =>
            {
                log::warn!("Could not remove {}: {err}", folder.display());
            }
            _ => {}
        }
    }
}

fn retry(mut action: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let deadline = Instant::now() + RETRY_FOR;
    loop {
        match action() {
            Err(err) if err.kind() != ErrorKind::NotFound && Instant::now() < deadline => {
                thread::sleep(RETRY_INTERVAL);
            }
            result => return result,
        }
    }
}
