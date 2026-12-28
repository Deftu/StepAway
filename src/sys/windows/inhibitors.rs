use windows_sys::Win32::{
    System::Power::{CallNtPowerInformation, ES_DISPLAY_REQUIRED, SystemExecutionState},
    UI::Shell::{
        QUERY_USER_NOTIFICATION_STATE, QUNS_BUSY, QUNS_PRESENTATION_MODE,
        QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
    },
};

pub const SUPPORTS_FULLSCREEN: bool = true;
pub const SUPPORTS_WAKE_LOCKS: bool = true;

pub fn fullscreen_app_active() -> bool {
    let mut state: QUERY_USER_NOTIFICATION_STATE = 0;
    // SAFETY: `state` is valid for writes for the whole call.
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
    // SAFETY: this information level takes no input and writes one u32, which is the size passed.
    let status = unsafe {
        CallNtPowerInformation(
            SystemExecutionState,
            std::ptr::null(),
            0,
            (&raw mut state).cast(),
            size_of::<u32>() as u32,
        )
    };

    status == 0 && state & ES_DISPLAY_REQUIRED != 0
}
