use cargo_packager_updater::semver::Version;
use gpui::SharedString;
use std::cmp::Ordering;
use std::path::PathBuf;

use crate::identity::APP_NAME;
use crate::sys::platform::setup::{Existing, Options, Scope, needs_elevation, validate_location};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The options on screen, along with what follows from them.
pub struct Choices {
    pub options: Options,
    /// Why the folder cannot be used.
    pub problem: Option<SharedString>,
    pub asks_permission: bool,
}

impl Choices {
    pub fn suggested(existing: Option<&Existing>) -> Self {
        match Options::suggested(existing) {
            Ok(options) => {
                let mut this = Self {
                    options,
                    problem: None,
                    asks_permission: false,
                };
                this.check();
                this
            }
            Err(err) => {
                log::error!("Could not suggest where to install to: {err:#}");
                Self {
                    options: Options {
                        scope: Scope::CurrentUser,
                        location: PathBuf::new(),
                        desktop_shortcut: false,
                        launch_on_boot: false,
                    },
                    problem: Some("Choose a folder to install to.".into()),
                    asks_permission: false,
                }
            }
        }
    }

    /// Also moves the folder along, unless the user picked one.
    pub fn set_scope(&mut self, scope: Scope) {
        let picked = self
            .options
            .scope
            .default_location()
            .is_ok_and(|location| location != self.options.location);
        if !picked && let Ok(location) = scope.default_location() {
            self.options.location = location;
        }
        self.options.scope = scope;
        self.check();
    }

    /// Takes a folder from the folder picker, and makes one for the app inside it.
    pub fn set_folder(&mut self, folder: PathBuf) {
        let is_own_folder = folder.file_name().is_some_and(|name| name == APP_NAME);
        self.options.location = if is_own_folder {
            folder
        } else {
            folder.join(APP_NAME)
        };
        self.check();
    }

    fn check(&mut self) {
        self.problem = validate_location(&self.options.location)
            .err()
            .map(SharedString::from);
        self.asks_permission = self.problem.is_none() && needs_elevation(&self.options);
    }
}

/// What installing does to the copy that is already there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    Install,
    Update,
    Reinstall,
    Downgrade,
}

impl Change {
    pub fn from(existing: Option<&Existing>) -> Self {
        let Some(existing) = existing else {
            return Self::Install;
        };

        let installed = existing.version.as_deref().and_then(parse);
        match (installed, parse(VERSION)) {
            (Some(installed), Some(new)) => match installed.cmp(&new) {
                Ordering::Less => Self::Update,
                Ordering::Equal => Self::Reinstall,
                Ordering::Greater => Self::Downgrade,
            },
            _ => Self::Update,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Install => "Install Step Away",
            Self::Update => "Update Step Away",
            Self::Reinstall => "Reinstall Step Away",
            Self::Downgrade => "Install an older version",
        }
    }

    pub fn button(self) -> &'static str {
        match self {
            Self::Install | Self::Downgrade => "Install",
            Self::Update => "Update",
            Self::Reinstall => "Reinstall",
        }
    }

    pub fn working_title(self) -> &'static str {
        match self {
            Self::Update => "Updating Step Away",
            _ => "Installing Step Away",
        }
    }
}

fn parse(version: &str) -> Option<Version> {
    Version::parse(version).ok()
}
