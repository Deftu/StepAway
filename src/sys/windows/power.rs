use anyhow::{Context, Result, ensure};
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows_sys::Win32::{
    Foundation::{ERROR_NOT_ALL_ASSIGNED, GetLastError, HANDLE, LUID},
    Security::{
        AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED,
        SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    },
    System::{
        Power::SetSuspendState,
        Shutdown::LockWorkStation,
        Threading::{CREATE_NO_WINDOW, GetCurrentProcess, OpenProcessToken},
    },
    UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, SC_MONITORPOWER, WM_SYSCOMMAND,
    },
};
use windows_sys::w;

use super::check;

const MONITOR_OFF: isize = 2;

pub fn sleep_displays() -> Result<()> {
    // Every window that gets this message switches the displays off, so a broadcast can switch them
    // off again after input has woken them. A hidden window of our own does it exactly once.
    // SAFETY: the class name is a static null-terminated string, null handles are allowed, and the
    // window is only used on the thread that created it.
    unsafe {
        let window = CreateWindowExW(
            0,
            w!("STATIC"),
            std::ptr::null(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        );
        if window.is_null() {
            return Err(io::Error::last_os_error()).context("could not create a window");
        }
        DefWindowProcW(window, WM_SYSCOMMAND, SC_MONITORPOWER as usize, MONITOR_OFF);
        DestroyWindow(window);
    }
    Ok(())
}

pub fn lock() -> Result<()> {
    // SAFETY: takes no arguments.
    check(unsafe { LockWorkStation() }).context("LockWorkStation failed")
}

pub fn suspend() -> Result<()> {
    enable_shutdown_privilege().context("failed to enable the shutdown privilege")?;

    // SAFETY: takes plain flags.
    check(unsafe { SetSuspendState(false, false, false) }.into()).context("SetSuspendState failed")
}

pub fn shutdown() -> Result<()> {
    let status = Command::new("shutdown")
        .args(["/s", "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .context("could not start shutdown.exe")?;
    ensure!(status.success(), "shutdown.exe failed with {status}");
    Ok(())
}

/// `SetSuspendState` needs SeShutdownPrivilege, which user tokens hold but leave disabled.
fn enable_shutdown_privilege() -> Result<()> {
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: `token` is valid for writes, and the process pseudo handle never needs closing.
    check(unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) })
        .context("OpenProcessToken failed")?;
    // SAFETY: the call above succeeded, so this is an open handle that nothing else owns.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };

    let mut luid = LUID {
        LowPart: 0,
        HighPart: 0,
    };
    // SAFETY: the name is a static null-terminated string and `luid` is valid for writes.
    check(unsafe { LookupPrivilegeValueW(std::ptr::null(), SE_SHUTDOWN_NAME, &mut luid) })
        .context("LookupPrivilegeValueW failed")?;

    let privileges = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES {
            Luid: luid,
            Attributes: SE_PRIVILEGE_ENABLED,
        }],
    };
    // SAFETY: `privileges` holds the one entry it claims to, and the output pointers may be null.
    let (adjusted, error) = unsafe {
        let adjusted = AdjustTokenPrivileges(
            token.as_raw_handle(),
            0,
            &privileges,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        (adjusted, GetLastError())
    };
    // The call reports success even when the privilege was not granted.
    ensure!(
        adjusted != 0 && error != ERROR_NOT_ALL_ASSIGNED,
        "AdjustTokenPrivileges failed: {}",
        io::Error::from_raw_os_error(error as i32)
    );
    Ok(())
}
