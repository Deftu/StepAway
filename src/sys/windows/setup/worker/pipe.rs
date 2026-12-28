use anyhow::{Result, bail};
use std::fs::File;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::core::HSTRING;
use windows_sys::Win32::{
    Foundation::{ERROR_NO_DATA, ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE, WAIT_TIMEOUT},
    Storage::FileSystem::{
        FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX, SECURITY_IDENTIFICATION,
    },
    System::{
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, PIPE_NOWAIT, PIPE_READMODE_BYTE,
            PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT, SetNamedPipeHandleState,
        },
        Threading::WaitForSingleObject,
    },
};

use crate::identity::APP_ID;

const BUFFER_SIZE: u32 = 4096;
const POLL_MS: u32 = 50;

pub struct PipeServer {
    name: String,
    handle: OwnedHandle,
}

impl PipeServer {
    pub fn create() -> io::Result<Self> {
        let random = RandomState::new().build_hasher().finish();
        let name = format!(r"\\.\pipe\{APP_ID}.setup.{random:x}");
        let wide_name = HSTRING::from(name.as_str());

        // Changing the mode later takes write access, even though this side only reads.
        // Without PIPE_NOWAIT, waiting for the other side would hang if it never gets to connect.
        // SAFETY: `wide_name` is null-terminated and outlives the call.
        let handle = unsafe {
            CreateNamedPipeW(
                wide_name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_REJECT_REMOTE_CLIENTS | PIPE_NOWAIT,
                1,
                0,
                BUFFER_SIZE,
                0,
                std::ptr::null(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the handle was just created and nothing else owns it.
        let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
        Ok(Self { name, handle })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Waits for `process` to connect, or fails once it has exited.
    pub fn accept(self, process: &OwnedHandle) -> Result<File> {
        let pipe = self.handle.as_raw_handle();
        loop {
            // SAFETY: the process handle is open and allows waiting.
            let waited = unsafe { WaitForSingleObject(process.as_raw_handle(), POLL_MS) };

            // Checked after the process, which may have done everything since the last time. What
            // it wrote stays readable even if it is gone again.
            // SAFETY: the pipe is open, and synchronous pipes take no overlapped structure.
            unsafe { ConnectNamedPipe(pipe, std::ptr::null_mut()) };
            let error = io::Error::last_os_error();
            if let Some(ERROR_PIPE_CONNECTED | ERROR_NO_DATA) =
                error.raw_os_error().map(|code| code as u32)
            {
                break;
            }
            if waited != WAIT_TIMEOUT {
                bail!("the elevated process exited without connecting: {error}");
            }
        }

        let mode = PIPE_READMODE_BYTE | PIPE_WAIT;
        // SAFETY: the pipe is open and `mode` outlives the call.
        let changed =
            unsafe { SetNamedPipeHandleState(pipe, &mode, std::ptr::null(), std::ptr::null()) };
        if changed == 0 {
            return Err(io::Error::last_os_error().into());
        }
        Ok(File::from(self.handle))
    }
}

pub fn connect(name: &str) -> io::Result<File> {
    // The server is not elevated. Without the limit it could act with the rights of this process.
    File::options()
        .write(true)
        .security_qos_flags(SECURITY_IDENTIFICATION)
        .open(name)
}
