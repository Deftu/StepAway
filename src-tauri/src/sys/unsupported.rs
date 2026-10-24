pub const SUPPORTS_FULLSCREEN: bool = false;
pub const SUPPORTS_WAKE_LOCKS: bool = false;

pub fn sleep_displays() {
    eprintln!("Display sleep is not supported on this OS.");
}

pub fn lock() {
    eprintln!("Screen lock is not supported on this OS.");
}

pub fn suspend() {
    eprintln!("Suspend is not supported on this OS.");
}

pub fn shutdown() {
    eprintln!("Shutdown is not supported on this OS.");
}

pub fn fullscreen_app_active() -> bool {
    false
}

pub fn display_wake_lock_active() -> bool {
    false
}
