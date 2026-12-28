use std::ffi::OsString;
use std::path::PathBuf;

use super::super::options::Scope;

#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    Install {
        scope: Scope,
        location: PathBuf,
        desktop_shortcut: bool,
    },
    Uninstall {
        scope: Scope,
        location: PathBuf,
    },
}

const INSTALL: &str = "install";
const INSTALL_WITH_DESKTOP_SHORTCUT: &str = "install-with-desktop-shortcut";
const UNINSTALL: &str = "uninstall";
const CURRENT_USER: &str = "current-user";
const ALL_USERS: &str = "all-users";

impl Task {
    pub fn to_args(&self) -> [String; 3] {
        let (name, scope, location) = match self {
            Self::Install {
                scope,
                location,
                desktop_shortcut: false,
            } => (INSTALL, scope, location),
            Self::Install {
                scope, location, ..
            } => (INSTALL_WITH_DESKTOP_SHORTCUT, scope, location),
            Self::Uninstall { scope, location } => (UNINSTALL, scope, location),
        };
        let scope = match scope {
            Scope::CurrentUser => CURRENT_USER,
            Scope::AllUsers => ALL_USERS,
        };
        [
            name.into(),
            scope.into(),
            location.to_string_lossy().into_owned(),
        ]
    }

    pub fn from_args(args: impl IntoIterator<Item = OsString>) -> Option<Self> {
        let mut args = args.into_iter();
        let (name, scope) = (args.next()?, args.next()?);
        let location = PathBuf::from(args.next()?);
        let scope = match scope.to_str()? {
            CURRENT_USER => Scope::CurrentUser,
            ALL_USERS => Scope::AllUsers,
            _ => return None,
        };
        match name.to_str()? {
            name @ (INSTALL | INSTALL_WITH_DESKTOP_SHORTCUT) => Some(Self::Install {
                scope,
                location,
                desktop_shortcut: name == INSTALL_WITH_DESKTOP_SHORTCUT,
            }),
            UNINSTALL => Some(Self::Uninstall { scope, location }),
            _ => None,
        }
    }
}
