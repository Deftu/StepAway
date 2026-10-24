use serde::{Deserialize, Serialize};

use crate::sys;

/// Conditions that hold off the idle action even though no input has arrived.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Inhibitors {
    pub fullscreen: bool,
    pub wake_locks: bool,
}

impl Default for Inhibitors {
    fn default() -> Self {
        Self {
            fullscreen: true,
            wake_locks: true,
        }
    }
}

impl Inhibitors {
    pub fn any_active(&self) -> bool {
        (self.fullscreen && sys::SUPPORTS_FULLSCREEN && sys::fullscreen_app_active())
            || (self.wake_locks && sys::SUPPORTS_WAKE_LOCKS && sys::display_wake_lock_active())
    }
}

#[tauri::command]
pub fn get_supported_inhibitors() -> Inhibitors {
    Inhibitors {
        fullscreen: sys::SUPPORTS_FULLSCREEN,
        wake_locks: sys::SUPPORTS_WAKE_LOCKS,
    }
}
