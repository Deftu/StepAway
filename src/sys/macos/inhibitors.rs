use std::process::Command;

pub const SUPPORTS_FULLSCREEN: bool = false;
pub const SUPPORTS_WAKE_LOCKS: bool = true;

pub fn fullscreen_app_active() -> bool {
    false
}

pub fn display_wake_lock_active() -> bool {
    let output = match Command::new("pmset").args(["-g", "assertions"]).output() {
        Ok(output) => output,
        Err(err) => {
            log::warn!("Could not list the power assertions: {err}");
            return false;
        }
    };

    // The system-wide summary lists each assertion type followed by 0 or 1.
    String::from_utf8_lossy(&output.stdout).lines().any(|line| {
        let mut parts = line.split_whitespace();
        parts.next() == Some("PreventUserIdleDisplaySleep") && parts.next() == Some("1")
    })
}
