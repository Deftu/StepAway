mod file;
mod inhibitors;
mod shared;

#[cfg(test)]
mod tests;

use std::ops::RangeInclusive;

use crate::action::Action;

pub use file::SettingsFile;
pub use inhibitors::Inhibitors;
pub use shared::SharedSettings;

pub const TIMEOUT_MINUTES: RangeInclusive<u64> = 1..=120;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub timeout_minutes: u64,
    pub action: Action,
    pub paused: bool,
    pub inhibitors: Inhibitors,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            timeout_minutes: 5,
            action: Action::Sleep,
            paused: false,
            inhibitors: Inhibitors::default(),
        }
    }
}

pub fn clamp_timeout(minutes: u64) -> u64 {
    minutes.clamp(*TIMEOUT_MINUTES.start(), *TIMEOUT_MINUTES.end())
}
