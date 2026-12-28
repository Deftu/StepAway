//! The names this build goes by.
//!
//! Debug builds get their own so they can run beside an installed copy without sharing its settings,
//! autostart entry or single instance lock.

pub const APP_ID: &str = if cfg!(debug_assertions) {
    "dev.deftu.step-away.debug"
} else {
    "dev.deftu.step-away"
};

pub const APP_NAME: &str = if cfg!(debug_assertions) {
    "Step Away (Debug)"
} else {
    "Step Away"
};
