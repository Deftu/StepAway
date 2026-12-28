use std::path::PathBuf;

use crate::identity::APP_ID;

/// Holds the settings.
pub fn data_dir() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join(APP_ID))
}

pub fn log_dir() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join(APP_ID).join("logs"))
}
