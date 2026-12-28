use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, WAIT_OBJECT_0},
    System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject},
    UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
};

use crate::identity::APP_ID;

/// Returns false when another copy is already running, after telling that copy about this launch.
///
/// The first copy owns a named event for as long as it runs. Later ones find it and signal it.
pub fn claim_instance(on_launch: impl Fn() -> bool + Send + 'static) -> bool {
    let name: Vec<u16> = format!("Local\\{APP_ID}.show")
        .encode_utf16()
        .chain([0])
        .collect();

    // SAFETY: `name` is null-terminated and outlives the call.
    let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
    if event.is_null() {
        log::warn!(
            "Could not create the single instance event: {}",
            io::Error::last_os_error()
        );
        return true;
    }

    // SAFETY: only reads the calling thread's error code, which the call above has just set.
    let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    // SAFETY: the handle was just created and nothing else owns it.
    let event = unsafe { OwnedHandle::from_raw_handle(event) };

    if already_running {
        // SAFETY: `event` is open. Only this process may take the foreground right now, so it
        // passes that right on before waking the other copy.
        unsafe {
            AllowSetForegroundWindow(ASFW_ANY);
            SetEvent(event.as_raw_handle());
        }
        return false;
    }

    std::thread::spawn(move || {
        // SAFETY: the thread owns `event`, so it stays open while waiting.
        while unsafe { WaitForSingleObject(event.as_raw_handle(), INFINITE) } == WAIT_OBJECT_0 {
            if !on_launch() {
                break;
            }
        }
    });

    true
}
