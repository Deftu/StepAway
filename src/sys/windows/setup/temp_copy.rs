//! An executable cannot delete itself while it runs, so uninstalling happens from a copy in the
//! temporary folder.

use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use super::command_line::{INSTALLED_AT_FLAG, Request, SILENT_SWITCH, UNINSTALL_FLAG};
use super::files::EXE_NAME;
use super::{folders, location};
use crate::identity::APP_ID;

/// Deletes the copy as soon as it can, and gives up after two minutes. The paths come from the
/// environment, where nothing in them can end the quotes.
const CLEANUP_SCRIPT: &str = concat!(
    r#"/d /q /c "for /l %i in (1,1,120) do @("#,
    r#"del /f /q "%STEP_AWAY_COPY%" >nul 2>&1 & "#,
    r#"if exist "%STEP_AWAY_COPY%" (ping -n 2 127.0.0.1 >nul) "#,
    r#"else (rd "%STEP_AWAY_COPY_FOLDER%" & exit))""#,
);

pub fn is_needed(request: &Request) -> bool {
    let Ok(exe) = env::current_exe() else {
        return false;
    };
    request.installed_at.is_none()
        && request
            .find_existing()
            .is_some_and(|existing| location::same(&exe, &existing.location.join(EXE_NAME)))
}

/// Starts the uninstaller again from a temporary copy. This process has to exit right after.
pub fn hand_over(request: &Request) -> Result<()> {
    start_copy(request).context("Couldn't start the uninstaller. Try again.")
}

fn start_copy(request: &Request) -> Result<()> {
    let exe = env::current_exe()?;
    let location = exe.parent().context("the executable has no folder")?;
    let id = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let folder = env::temp_dir().join(format!("{}{id}", folder_prefix()));
    fs::create_dir(&folder)?;
    let copy = folder.join(EXE_NAME);
    fs::copy(&exe, &copy)?;

    let mut command = Command::new(&copy);
    command.arg(UNINSTALL_FLAG);
    if request.silent {
        command.arg(SILENT_SWITCH);
    }
    // Staying in the installed folder would keep it from being removed.
    command
        .arg(INSTALLED_AT_FLAG)
        .arg(location)
        .current_dir(&folder)
        .spawn()?;
    Ok(())
}

/// Leaves a hidden command behind that deletes the temporary copy once this process has exited.
pub fn delete_after_exit() {
    let result = env::current_exe().and_then(|exe| match exe.parent() {
        Some(folder) if is_temp_folder(folder) => start_cleanup(&exe, folder),
        _ => Ok(()),
    });
    if let Err(err) = result {
        log::warn!("Could not clean up the temporary copy: {err}");
    }
}

fn is_temp_folder(folder: &Path) -> bool {
    folder
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(&folder_prefix()))
}

fn folder_prefix() -> String {
    format!("{APP_ID}.uninstall.")
}

fn start_cleanup(exe: &Path, folder: &Path) -> io::Result<()> {
    let system = folders::system().map_err(io::Error::other)?;
    Command::new(system.join("cmd.exe"))
        .raw_arg(CLEANUP_SCRIPT)
        .env("STEP_AWAY_COPY", exe)
        .env("STEP_AWAY_COPY_FOLDER", folder)
        .current_dir(&system)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(drop)
}
