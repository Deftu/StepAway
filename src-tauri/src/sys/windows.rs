use std::process::Command;
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_NOT_ALL_ASSIGNED, HANDLE, LUID},
    Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED,
        SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
    },
    System::{
        Power::{
            CallNtPowerInformation, SetSuspendState, SystemExecutionState, ES_DISPLAY_REQUIRED,
        },
        Shutdown::LockWorkStation,
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
    UI::{
        Shell::{
            SHQueryUserNotificationState, QUERY_USER_NOTIFICATION_STATE, QUNS_BUSY,
            QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
        },
        WindowsAndMessaging::{
            SendMessageTimeoutW, HWND_BROADCAST, SC_MONITORPOWER, SMTO_ABORTIFHUNG, WM_SYSCOMMAND,
        },
    },
};

pub const SUPPORTS_FULLSCREEN: bool = true;
pub const SUPPORTS_WAKE_LOCKS: bool = true;

pub fn sleep_displays() {
    // A plain SendMessage broadcast waits on every top-level window, so a single hung window would block forever.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SYSCOMMAND,
            SC_MONITORPOWER as usize,
            2,
            SMTO_ABORTIFHUNG,
            200,
            std::ptr::null_mut(),
        );
    }
}

pub fn lock() {
    unsafe {
        LockWorkStation();
    }
}

pub fn suspend() {
    if let Err(err) = enable_shutdown_privilege() {
        eprintln!("Failed to enable shutdown privilege: {err}");
        return;
    }

    unsafe {
        SetSuspendState(false, false, false);
    }
}

pub fn shutdown() {
    let _ = Command::new("shutdown").args(["/s", "/t", "0"]).status();
}

pub fn fullscreen_app_active() -> bool {
    let mut state: QUERY_USER_NOTIFICATION_STATE = 0;
    let result = unsafe { SHQueryUserNotificationState(&mut state) };

    result >= 0
        && matches!(
            state,
            QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
        )
}

/// Reports whether any process (video players, browsers, call apps) has asked to keep the display on.
pub fn display_wake_lock_active() -> bool {
    let mut state: u32 = 0;
    let status = unsafe {
        CallNtPowerInformation(
            SystemExecutionState,
            std::ptr::null(),
            0,
            &mut state as *mut u32 as *mut _,
            std::mem::size_of::<u32>() as u32,
        )
    };

    status == 0 && state & ES_DISPLAY_REQUIRED != 0
}

/// `SetSuspendState` needs SeShutdownPrivilege, which user tokens hold but leave disabled.
fn enable_shutdown_privilege() -> Result<(), String> {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) == 0 {
            return Err(format!("OpenProcessToken failed ({})", GetLastError()));
        }

        let mut luid = LUID {
            LowPart: 0,
            HighPart: 0,
        };

        let result = if LookupPrivilegeValueW(std::ptr::null(), SE_SHUTDOWN_NAME, &mut luid) == 0 {
            Err(format!("LookupPrivilegeValueW failed ({})", GetLastError()))
        } else {
            let privileges = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: SE_PRIVILEGE_ENABLED,
                }],
            };

            // AdjustTokenPrivileges reports success even when the privilege was not granted.
            let adjusted = AdjustTokenPrivileges(
                token,
                0,
                &privileges,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            let error = GetLastError();
            if adjusted == 0 || error == ERROR_NOT_ALL_ASSIGNED {
                Err(format!("AdjustTokenPrivileges failed ({error})"))
            } else {
                Ok(())
            }
        };

        CloseHandle(token);
        result
    }
}
