use anyhow::{Result, bail};
use std::ffi::OsString;
use std::io;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{INVALID_HANDLE_VALUE, WAIT_OBJECT_0},
    System::{
        Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
            TH32CS_SNAPPROCESS,
        },
        Threading::{
            OpenProcess, PROCESS_ACCESS_RIGHTS, PROCESS_QUERY_LIMITED_INFORMATION,
            PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess,
            WaitForSingleObject,
        },
    },
};

use super::location;
use crate::sys::platform::instance;

/// Enough to save the settings and take the tray icon down.
const QUIT_TIMEOUT: Duration = Duration::from_secs(5);
/// Versions that cannot be asked to quit may still be about to exit by themselves.
const EXIT_GRACE: Duration = Duration::from_secs(1);

/// Closes every process that runs one of `exes`, except this one.
pub fn close(exes: &[PathBuf]) -> Result<()> {
    let running: Vec<u32> = process_ids()?
        .into_iter()
        .filter(|id| *id != std::process::id())
        .filter(|id| {
            image_path(*id).is_some_and(|image| exes.iter().any(|exe| location::same(&image, exe)))
        })
        .collect();
    if running.is_empty() {
        return Ok(());
    }

    let timeout = if instance::ask_to_quit() {
        QUIT_TIMEOUT
    } else {
        EXIT_GRACE
    };
    let deadline = Instant::now() + timeout;
    for id in running {
        // A process that is gone by now cannot be opened, and one that belongs to an administrator
        // cannot be closed from here.
        let Some(process) = open(id, PROCESS_SYNCHRONIZE | PROCESS_TERMINATE) else {
            if image_path(id).is_some() {
                bail!("Couldn't close Step Away. Close it from the tray and try again.");
            }
            continue;
        };
        if !has_exited(&process, deadline.saturating_duration_since(Instant::now())) {
            terminate(&process)?;
        }
    }
    Ok(())
}

fn terminate(process: &OwnedHandle) -> Result<()> {
    // SAFETY: the handle is open and allows terminating.
    let terminated = unsafe { TerminateProcess(process.as_raw_handle(), 0) } != 0;
    if !terminated {
        log::warn!("TerminateProcess failed: {}", io::Error::last_os_error());
    }
    if !has_exited(process, QUIT_TIMEOUT) {
        bail!("Couldn't close Step Away. Close it from the tray and try again.");
    }
    Ok(())
}

fn has_exited(process: &OwnedHandle, timeout: Duration) -> bool {
    // SAFETY: the handle is open and allows waiting.
    let result =
        unsafe { WaitForSingleObject(process.as_raw_handle(), timeout.as_millis() as u32) };
    result == WAIT_OBJECT_0
}

fn process_ids() -> Result<Vec<u32>> {
    // SAFETY: takes no pointers.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        bail!(
            "Couldn't check whether Step Away is running: {}",
            io::Error::last_os_error()
        );
    }
    // SAFETY: the handle was just created and nothing else owns it.
    let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };

    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut ids = Vec::new();
    // SAFETY: the snapshot is open and `entry` has its size filled in.
    let mut found = unsafe { Process32FirstW(snapshot.as_raw_handle(), &mut entry) };
    while found != 0 {
        ids.push(entry.th32ProcessID);
        // SAFETY: as above.
        found = unsafe { Process32NextW(snapshot.as_raw_handle(), &mut entry) };
    }
    Ok(ids)
}

/// Returns `None` for processes this one may not look at, like those of other users.
fn image_path(id: u32) -> Option<PathBuf> {
    let process = open(id, PROCESS_QUERY_LIMITED_INFORMATION)?;
    let mut path = [0; 1024];
    let mut length = path.len() as u32;
    // SAFETY: the handle is open and `length` is the size of `path`.
    let found = unsafe {
        QueryFullProcessImageNameW(process.as_raw_handle(), 0, path.as_mut_ptr(), &mut length)
    };
    (found != 0).then(|| OsString::from_wide(&path[..length as usize]).into())
}

fn open(id: u32, access: PROCESS_ACCESS_RIGHTS) -> Option<OwnedHandle> {
    // SAFETY: takes no pointers.
    let process = unsafe { OpenProcess(access, 0, id) };
    // SAFETY: the handle was just opened and nothing else owns it.
    (!process.is_null()).then(|| unsafe { OwnedHandle::from_raw_handle(process) })
}
