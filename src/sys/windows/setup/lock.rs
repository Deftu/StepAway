use anyhow::{Result, bail, ensure};
use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use windows::core::HSTRING;
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError},
    System::Threading::CreateMutexW,
};

use crate::identity::APP_ID;

/// Keeps two setups from changing the same install at once.
pub struct SetupLock(
    #[allow(dead_code, reason = "closing the handle releases the lock")] OwnedHandle,
);

impl SetupLock {
    pub fn acquire() -> Result<Self> {
        let name = HSTRING::from(format!("Local\\{APP_ID}.setup"));
        // SAFETY: `name` is null-terminated and outlives the call.
        let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        ensure!(
            !mutex.is_null(),
            "Couldn't start setup: {}",
            io::Error::last_os_error()
        );
        // SAFETY: only reads the calling thread's error code, which the call above has just set.
        let taken = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        // SAFETY: the handle was just created and nothing else owns it.
        let lock = Self(unsafe { OwnedHandle::from_raw_handle(mutex) });

        if taken {
            bail!("Step Away setup is already running. Let it finish and try again.");
        }
        Ok(lock)
    }
}
