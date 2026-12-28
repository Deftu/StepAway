mod inhibitors;
mod instance;
mod launch;
mod power;
mod setup;
mod window;

use std::io;

pub use inhibitors::{
    SUPPORTS_FULLSCREEN, SUPPORTS_WAKE_LOCKS, display_wake_lock_active, fullscreen_app_active,
};
pub use instance::claim_instance;
pub use launch::{launch_path, prepare_restart, update_target};
pub use power::{lock, shutdown, sleep_displays, suspend};
pub use setup::run_setup;
pub use window::{
    SYSTEM_DRAGS_TITLE_BAR, WINDOW_CONTROLS, install_app_menu, overlay_window_kinds,
    prefers_reduced_motion, style_overlay,
};

/// Turns the BOOL returned by a Win32 call into a result carrying the last error.
fn check(succeeded: i32) -> io::Result<()> {
    if succeeded == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
