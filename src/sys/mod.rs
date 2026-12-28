//! Everything that differs between operating systems.
//!
//! Each platform module provides the same set of items, and the rest of the app only goes through
//! the ones exported here.

use anyhow::Result;
use std::time::Duration;

use crate::action::Action;

#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod platform;

#[cfg(target_os = "linux")]
#[path = "linux/mod.rs"]
mod platform;

#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod platform;

#[cfg(unix)]
mod unix;

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
compile_error!("Step Away only supports Windows, macOS and Linux");

// Conditions that hold off the idle action.
pub use platform::{
    SUPPORTS_FULLSCREEN, SUPPORTS_WAKE_LOCKS, display_wake_lock_active, fullscreen_app_active,
};
// Launching and updating.
pub use platform::{claim_instance, launch_path, prepare_restart, update_target};
// Installing and uninstalling.
pub use platform::run_setup;
// Windows and menus.
pub use platform::{
    SYSTEM_DRAGS_TITLE_BAR, WINDOW_CONTROLS, install_app_menu, make_click_through,
    overlay_window_kinds, prefers_reduced_motion,
};

/// The minimize and close buttons that belong on this platform's title bars.
#[derive(Clone, Copy)]
#[allow(dead_code, reason = "each platform only uses one of these")]
pub enum WindowControls {
    /// The system draws them over the left end of the title bar.
    System,
    /// Windows 11 caption buttons.
    Caption,
    /// Small circular buttons, as in GNOME.
    Round,
}

/// Blocks until the action has been handed to the system, which can take a few seconds.
pub fn perform(action: Action) -> Result<()> {
    match action {
        Action::Sleep => platform::sleep_displays(),
        Action::Lock => platform::lock(),
        Action::LockAndSleep => {
            platform::lock()?;
            // Give the lock screen time to appear, or it can wake the displays right back up.
            std::thread::sleep(Duration::from_secs(2));
            platform::sleep_displays()
        }
        Action::Suspend => platform::suspend(),
        Action::Shutdown => platform::shutdown(),
    }
}
