use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::core::HSTRING;
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, WAIT_OBJECT_0},
    System::Threading::{
        CreateEventW, EVENT_MODIFY_STATE, INFINITE, OpenEventW, SetEvent, WaitForMultipleObjects,
    },
    UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
};

use crate::app::AppEvent;
use crate::identity::APP_ID;

/// Returns false when another copy is already running, after telling that copy about this launch.
///
/// The first copy owns two named events for as long as it runs. Later ones find the first event and
/// signal it, and setup uses the second to close the app.
pub fn claim_instance(on_event: impl Fn(AppEvent) -> bool + Send + 'static) -> bool {
    let (show, already_running) = match create_event("show") {
        Ok(event) => event,
        Err(err) => {
            log::warn!("Could not create the single instance event: {err}");
            return true;
        }
    };

    if already_running {
        // SAFETY: `show` is open. Only this process may take the foreground right now, so it
        // passes that right on before waking the other copy.
        unsafe {
            AllowSetForegroundWindow(ASFW_ANY);
            SetEvent(show.as_raw_handle());
        }
        return false;
    }

    let mut events = vec![show];
    match create_event("quit") {
        Ok((quit, _)) => events.push(quit),
        Err(err) => log::warn!("Could not create the quit event: {err}"),
    }

    std::thread::spawn(move || {
        const QUIT: u32 = WAIT_OBJECT_0 + 1;

        let handles: Vec<_> = events.iter().map(AsRawHandle::as_raw_handle).collect();
        loop {
            // SAFETY: the thread owns `events`, so the handles stay open while waiting.
            let signaled = unsafe {
                WaitForMultipleObjects(handles.len() as u32, handles.as_ptr(), 0, INFINITE)
            };
            let event = match signaled {
                WAIT_OBJECT_0 => AppEvent::ShowSettings,
                QUIT => AppEvent::Quit,
                _ => break,
            };
            if !on_event(event) {
                break;
            }
        }
    });

    true
}

/// Asks the running copy to quit. Returns false if there is none, or if its version is too old to
/// listen.
pub fn ask_to_quit() -> bool {
    let name = event_name("quit");
    // SAFETY: `name` is null-terminated and outlives the call.
    let event = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, name.as_ptr()) };
    if event.is_null() {
        return false;
    }
    // SAFETY: the handle was just opened and nothing else owns it.
    let event = unsafe { OwnedHandle::from_raw_handle(event) };
    // SAFETY: the handle is open and allows signaling.
    unsafe { SetEvent(event.as_raw_handle()) != 0 }
}

/// Also returns whether the event already existed.
fn create_event(name: &str) -> io::Result<(OwnedHandle, bool)> {
    let name = event_name(name);
    // SAFETY: `name` is null-terminated and outlives the call.
    let event = unsafe { CreateEventW(std::ptr::null(), 0, 0, name.as_ptr()) };
    if event.is_null() {
        return Err(io::Error::last_os_error());
    }

    // SAFETY: only reads the calling thread's error code, which the call above has just set.
    let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    // SAFETY: the handle was just created and nothing else owns it.
    Ok((unsafe { OwnedHandle::from_raw_handle(event) }, existed))
}

fn event_name(name: &str) -> HSTRING {
    HSTRING::from(format!("Local\\{APP_ID}.{name}"))
}
