use anyhow::{Context, Result};
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use super::files::EXE_NAME;
use super::{elevation, folders};

/// Starts the app that is installed at `location`.
pub fn launch_installed(location: &Path, args: &[OsString]) -> Result<()> {
    let exe = location.join(EXE_NAME);
    let mut command = if elevation::is_elevated() {
        // The app would inherit administrator rights from this process. Explorer starts it with the
        // user's own, but cannot pass arguments on.
        let mut command = Command::new(folders::windows()?.join("explorer.exe"));
        command.arg(&exe);
        command
    } else {
        let mut command = Command::new(&exe);
        command.args(args);
        command
    };
    command
        .current_dir(location)
        .spawn()
        .map(drop)
        .with_context(|| format!("Couldn't start Step Away from {}.", exe.display()))
}
