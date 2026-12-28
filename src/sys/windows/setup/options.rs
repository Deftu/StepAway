use anyhow::Result;
use std::path::PathBuf;

use super::existing::Existing;
use super::{folders, shortcuts, validate_location};
use crate::autostart;
use crate::identity::APP_NAME;

/// Who the app is installed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    CurrentUser,
    AllUsers,
}

impl Scope {
    pub fn default_location(self) -> Result<PathBuf> {
        Ok(match self {
            Self::CurrentUser => folders::local_app_data()?.join("Programs").join(APP_NAME),
            Self::AllUsers => folders::program_files()?.join(APP_NAME),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub scope: Scope,
    pub location: PathBuf,
    pub desktop_shortcut: bool,
    pub launch_on_boot: bool,
}

impl Options {
    /// Keeps an existing install the way it is. New ones go into the user's own folder, which needs
    /// no administrator.
    pub fn suggested(existing: Option<&Existing>) -> Result<Self> {
        let Some(existing) = existing else {
            return Ok(Self {
                scope: Scope::CurrentUser,
                location: Scope::CurrentUser.default_location()?,
                desktop_shortcut: false,
                launch_on_boot: false,
            });
        };

        let location = match validate_location(&existing.location) {
            Ok(()) => existing.location.clone(),
            Err(reason) => {
                log::warn!("Not reusing {}: {reason}", existing.location.display());
                existing.scope.default_location()?
            }
        };
        Ok(Self {
            scope: existing.scope,
            location,
            desktop_shortcut: shortcuts::on_desktop(),
            launch_on_boot: autostart::is_enabled().unwrap_or_else(|err| {
                log::warn!("Failed to read the autostart entry: {err:#}");
                false
            }),
        })
    }
}
