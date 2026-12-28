use anyhow::{Context, Result, bail, ensure};
use std::ffi::{c_char, c_int, c_void};

use crate::sys::unix::run;

const RTLD_LAZY: c_int = 1;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

pub fn sleep_displays() -> Result<()> {
    run("pmset", &["displaysleepnow"])
}

pub fn lock() -> Result<()> {
    let Err(err) = lock_via_login_framework() else {
        return Ok(());
    };
    log::warn!("Falling back to the lock shortcut: {err:#}");

    // Needs Accessibility permission, so it is only a fallback.
    run(
        "osascript",
        &[
            "-e",
            "tell application \"System Events\" to keystroke \"q\" using {control down, command down}",
        ],
    )
    .context("the lock shortcut could not be sent")
}

pub fn suspend() -> Result<()> {
    run("pmset", &["sleepnow"])
}

pub fn shutdown() -> Result<()> {
    run(
        "osascript",
        &["-e", "tell app \"System Events\" to shut down"],
    )
}

/// `SACLockScreenImmediate` is what the Control Center "Lock Screen" item calls. It is private, so it
/// is resolved at runtime instead of linked.
fn lock_via_login_framework() -> Result<()> {
    // SAFETY: the path is a null-terminated string.
    let framework = unsafe {
        dlopen(
            c"/System/Library/PrivateFrameworks/login.framework/Versions/Current/login".as_ptr(),
            RTLD_LAZY,
        )
    };
    if framework.is_null() {
        bail!("the login framework is missing");
    }

    // SAFETY: `framework` is a loaded library, and the symbol name is null-terminated.
    let symbol = unsafe { dlsym(framework, c"SACLockScreenImmediate".as_ptr()) };
    if symbol.is_null() {
        bail!("SACLockScreenImmediate is missing");
    }

    // SAFETY: the function takes no arguments and returns a status code.
    let lock_screen: extern "C" fn() -> c_int = unsafe { std::mem::transmute(symbol) };
    let status = lock_screen();
    ensure!(status == 0, "SACLockScreenImmediate returned {status}");
    Ok(())
}
