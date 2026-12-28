#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::PathBuf;

use super::existing::{self, Existing};
use super::location;
use super::worker::Task;

const SETUP_FLAG: &str = "--setup";
pub const UNINSTALL_FLAG: &str = "--uninstall";
pub const WORKER_FLAG: &str = "--setup-worker";
/// Tells the temporary copy of the uninstaller which folder it came from.
pub const INSTALLED_AT_FLAG: &str = "--installed-at";
pub const SILENT_SWITCH: &str = "/S";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Install,
    Uninstall,
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub mode: Mode,
    /// Never show a window.
    pub silent: bool,
    /// Show progress, but ask nothing.
    pub passive: bool,
    /// Start the app afterwards.
    pub relaunch: bool,
    pub relaunch_args: Vec<OsString>,
    pub(super) installed_at: Option<PathBuf>,
}

impl Request {
    /// The copy to update or remove.
    pub fn find_existing(&self) -> Option<Existing> {
        let mut found = existing::find_all();
        if let Some(folder) = &self.installed_at {
            found.retain(|existing| location::same(&existing.location, folder));
        }
        found.into_iter().next()
    }
}

#[derive(Debug, PartialEq)]
pub enum Invocation {
    Setup(Request),
    /// The elevated half of another setup process.
    Worker {
        pipe: String,
        task: Task,
    },
}

/// Returns `None` unless the first argument selects one of the setup modes.
///
/// The switches after it are the ones NSIS and Tauri installers take, since updaters in released
/// versions pass those.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Option<Invocation> {
    let mut args = args.into_iter();
    let mode = match args.next()?.to_str()? {
        SETUP_FLAG => Mode::Install,
        UNINSTALL_FLAG => Mode::Uninstall,
        WORKER_FLAG => {
            let pipe = args.next()?.into_string().ok()?;
            let task = Task::from_args(args)?;
            return Some(Invocation::Worker { pipe, task });
        }
        _ => return None,
    };

    let mut request = Request {
        mode,
        silent: false,
        passive: false,
        relaunch: false,
        relaunch_args: Vec::new(),
        installed_at: None,
    };
    while let Some(arg) = args.next() {
        if arg.eq_ignore_ascii_case(SILENT_SWITCH) {
            request.silent = true;
        } else if arg.eq_ignore_ascii_case("/P") {
            request.passive = true;
        } else if arg.eq_ignore_ascii_case("/R") {
            request.relaunch = true;
        } else if arg.eq_ignore_ascii_case("/ARGS") {
            request.relaunch_args = args.by_ref().collect();
        } else if arg == INSTALLED_AT_FLAG {
            request.installed_at = args.next().map(PathBuf::from);
        }
        // Everything else is ignored, including `/UPDATE`: updates are recognized by themselves.
    }

    Some(Invocation::Setup(request))
}
