use serde::{Deserialize, Serialize};
use std::time::Duration;

#[cfg(target_os = "windows")]
#[path = "windows.rs"]
mod platform;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;

#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
#[path = "unsupported.rs"]
mod platform;

pub use platform::{
    display_wake_lock_active, fullscreen_app_active, SUPPORTS_FULLSCREEN, SUPPORTS_WAKE_LOCKS,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Turns the displays off; the machine keeps running.
    Sleep,
    Lock,
    LockAndSleep,
    Suspend,
    Shutdown,
}

impl Action {
    pub fn warning_secs(self) -> u64 {
        match self {
            Action::Shutdown => 60,
            _ => 15,
        }
    }
}

pub fn perform(action: Action) {
    match action {
        Action::Sleep => platform::sleep_displays(),
        Action::Lock => platform::lock(),
        Action::LockAndSleep => {
            platform::lock();
            // Give the lock screen time to appear, or it can wake the displays right back up.
            std::thread::sleep(Duration::from_secs(2));
            platform::sleep_displays();
        }
        Action::Suspend => platform::suspend(),
        Action::Shutdown => platform::shutdown(),
    }
}
