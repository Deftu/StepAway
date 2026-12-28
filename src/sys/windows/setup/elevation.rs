use anyhow::{Context, Result};
use std::env;
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::fs::File;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::core::{HSTRING, w};
use windows_sys::Win32::{
    Foundation::ERROR_CANCELLED,
    Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
    Storage::FileSystem::FILE_SHARE_READ,
    System::Threading::{GetCurrentProcess, OpenProcessToken},
    UI::{
        Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_HIDE,
    },
};

use super::folders;
use super::shortcuts::Com;

/// The user said no to the Windows permission prompt.
#[derive(Debug)]
pub struct PermissionDeclined;

impl Display for PermissionDeclined {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("Step Away needs your permission for this. Try again and choose Yes.")
    }
}

impl Error for PermissionDeclined {}

pub fn is_elevated() -> bool {
    let mut token = std::ptr::null_mut();
    // SAFETY: the pseudo handle of this process is always valid, and so is `token`.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        log::warn!("OpenProcessToken failed: {}", io::Error::last_os_error());
        return false;
    }
    // SAFETY: the handle was just opened and nothing else owns it.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };

    let mut elevation = TOKEN_ELEVATION::default();
    let mut length = 0;
    // SAFETY: the token is open, and the buffer is a `TOKEN_ELEVATION` of the given size.
    let read = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenElevation,
            (&raw mut elevation).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut length,
        )
    };
    read != 0 && elevation.TokenIsElevated != 0
}

/// Starts this executable again as an administrator, which makes Windows ask the user.
pub fn start_elevated(arguments: &str) -> Result<OwnedHandle> {
    let _com = Com::init();
    let exe = env::current_exe().context("failed to resolve the executable path")?;
    // The prompt can stay open for a while. Nothing may swap the file that the user agrees to run
    // until it has started.
    let _guard = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&exe)
        .context("failed to lock the executable")?;

    let file = HSTRING::from(exe.as_path());
    let parameters = HSTRING::from(arguments);
    let folder = HSTRING::from(folders::system()?.as_path());
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas").as_ptr(),
        lpFile: file.as_ptr(),
        lpParameters: parameters.as_ptr(),
        lpDirectory: folder.as_ptr(),
        nShow: SW_HIDE,
        ..Default::default()
    };

    // SAFETY: `info` has its size filled in and its strings outlive the call.
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        let err = io::Error::last_os_error();
        if err.raw_os_error() == Some(ERROR_CANCELLED as i32) {
            return Err(PermissionDeclined.into());
        }
        return Err(err).context("ShellExecuteEx failed");
    }
    // SAFETY: the mask asks for a process handle that the caller owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(info.hProcess) })
}
