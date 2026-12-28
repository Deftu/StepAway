use anyhow::{Context, Result};
use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};
use std::path::Path;

use crate::app::MINIMIZED_FLAG;
use crate::identity::APP_NAME;
use crate::sys;

pub fn is_enabled() -> Result<bool> {
    Ok(entry(&sys::launch_path()?)?.is_enabled()?)
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    set_enabled_for(&sys::launch_path()?, enabled)
}

/// Like [`set_enabled`], but for the executable at `path` instead of this one.
pub fn set_enabled_for(path: &Path, enabled: bool) -> Result<()> {
    let entry = entry(path)?;
    if enabled {
        entry.enable()?;
    } else {
        entry.disable()?;
    }

    Ok(())
}

fn entry(path: &Path) -> Result<AutoLaunch> {
    let path = path.to_str().context("executable path is not UTF-8")?;

    Ok(AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(path)
        .set_args(&[MINIMIZED_FLAG])
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()?)
}
