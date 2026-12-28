use anyhow::{Context, Result};
use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};

use crate::app::MINIMIZED_FLAG;
use crate::identity::APP_NAME;
use crate::sys;

pub fn is_enabled() -> Result<bool> {
    Ok(entry()?.is_enabled()?)
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    let entry = entry()?;
    if enabled {
        entry.enable()?;
    } else {
        entry.disable()?;
    }

    Ok(())
}

fn entry() -> Result<AutoLaunch> {
    let path = sys::launch_path()?;
    let path = path.to_str().context("executable path is not UTF-8")?;

    Ok(AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(path)
        .set_args(&[MINIMIZED_FLAG])
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()?)
}
