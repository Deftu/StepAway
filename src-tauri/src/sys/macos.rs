use std::ffi::{c_char, c_int, c_void};
use std::process::Command;

pub const SUPPORTS_FULLSCREEN: bool = false;
pub const SUPPORTS_WAKE_LOCKS: bool = true;

const RTLD_LAZY: c_int = 1;

extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

pub fn sleep_displays() {
    let _ = Command::new("pmset").arg("displaysleepnow").status();
}

pub fn lock() {
    if lock_via_login_framework() {
        return;
    }

    // Needs Accessibility permission, so it is only a fallback.
    let _ = Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to keystroke \"q\" using {control down, command down}",
        ])
        .status();
}

/// `SACLockScreenImmediate` is what the Control Center "Lock Screen" item calls. It is private,
/// so it is resolved at runtime instead of linked.
fn lock_via_login_framework() -> bool {
    unsafe {
        let handle = dlopen(
            c"/System/Library/PrivateFrameworks/login.framework/Versions/Current/login".as_ptr(),
            RTLD_LAZY,
        );
        if handle.is_null() {
            return false;
        }

        let symbol = dlsym(handle, c"SACLockScreenImmediate".as_ptr());
        if symbol.is_null() {
            return false;
        }

        let lock_screen: extern "C" fn() -> c_int = std::mem::transmute(symbol);
        lock_screen() == 0
    }
}

pub fn suspend() {
    let _ = Command::new("pmset").arg("sleepnow").status();
}

pub fn shutdown() {
    let _ = Command::new("osascript")
        .args(["-e", "tell app \"System Events\" to shut down"])
        .status();
}

pub fn fullscreen_app_active() -> bool {
    false
}

pub fn display_wake_lock_active() -> bool {
    let Ok(output) = Command::new("pmset").args(["-g", "assertions"]).output() else {
        return false;
    };

    // The system-wide summary lists each assertion type followed by 0 or 1.
    String::from_utf8_lossy(&output.stdout).lines().any(|line| {
        let mut parts = line.split_whitespace();
        parts.next() == Some("PreventUserIdleDisplaySleep") && parts.next() == Some("1")
    })
}
