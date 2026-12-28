//! The Windows installer and uninstaller, which are modes of the app itself.
//!
//! `step-away.exe --setup` installs the running executable and `step-away.exe --uninstall` removes
//! an installed one. The setup package only unpacks the executable and passes its arguments on.
//!
//! A window drives this module like so:
//!
//! 1. [`run_setup`] parses the command line into a [`Request`] and opens the [`window`].
//! 2. [`Request::find_existing`] tells whether there is a copy to update or remove, and
//!    [`Options::suggested`] fills in the choices from it. [`Scope::default_location`] gives the
//!    folder for the other scope, [`validate_location`] checks a folder the user picked, and
//!    [`needs_elevation`] tells whether Windows will ask for permission.
//! 3. [`install`] or [`uninstall`] does the work. Both block, so they belong on a background thread,
//!    and both report [`Progress`] on the thread that called them.
//! 4. [`launch_installed`] starts the app.
//!
//! An error's `to_string()` is written for the user and `{err:#}` adds the details for the log.
//! `err.is::<PermissionDeclined>()` tells a refused permission prompt from a failure.
//!
//! The calling process never elevates. What needs an administrator runs in a second, hidden copy of
//! the executable, see [`worker`].

mod command_line;
mod elevation;
mod existing;
mod files;
mod folders;
mod install;
mod launch;
mod location;
mod lock;
mod msi;
mod options;
mod progress;
mod registry;
mod running_app;
mod shortcuts;
mod temp_copy;
mod uninstall;
mod window;
mod worker;

use std::env;
use std::process::ExitCode;

use crate::logging;

use command_line::Invocation;
pub use command_line::{Mode, Request};
pub use elevation::PermissionDeclined;
pub use install::install;
pub use launch::launch_installed;
pub use location::validate_location;
pub use options::{Options, Scope};
pub use progress::Progress;
pub use uninstall::uninstall;
pub use {existing::Existing, install::needs_elevation};

// These match what NSIS installers return, which is what silent installs check for.
const EXIT_SUCCESS: u8 = 0;
const EXIT_DECLINED: u8 = 1;
const EXIT_FAILED: u8 = 2;

/// Returns `None` when this is a normal launch of the app.
pub fn run_setup() -> Option<ExitCode> {
    match command_line::parse(env::args_os().skip(1))? {
        Invocation::Worker { pipe, task } => Some(worker::run(&pipe, &task)),
        Invocation::Setup(request) => {
            logging::init();
            Some(run(&request))
        }
    }
}

fn run(request: &Request) -> ExitCode {
    if request.mode == Mode::Uninstall && temp_copy::is_needed(request) {
        return match temp_copy::hand_over(request) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => exit_code(&err),
        };
    }

    let code = if request.silent {
        run_silently(request)
    } else {
        ExitCode::from(window::show(request))
    };
    if request.installed_at.is_some() {
        temp_copy::delete_after_exit();
    }
    code
}

fn run_silently(request: &Request) -> ExitCode {
    let existing = request.find_existing();
    let report = |progress: Progress| {
        log::info!(
            "{} ({:.0}%)",
            progress.step.label(),
            progress.fraction * 100.0
        );
    };

    let result = match request.mode {
        Mode::Install => Options::suggested(existing.as_ref()).and_then(|options| {
            install(&options, &report)?;
            Ok(options.location)
        }),
        Mode::Uninstall => uninstall::remove_found(existing.as_ref(), false, &report),
    };

    // An updater has already closed the app, so a failed update has to bring the old one back.
    let location = match &result {
        Ok(location) => Some(location),
        Err(_) => existing.as_ref().map(|existing| &existing.location),
    };
    if request.relaunch
        && let Some(location) = location
        && let Err(err) = launch_installed(location, &request.relaunch_args)
    {
        log::error!("{err:#}");
    }

    match result {
        Ok(_) => ExitCode::SUCCESS,
        Err(err) => exit_code(&err),
    }
}

fn exit_code(err: &anyhow::Error) -> ExitCode {
    log::error!("Setup did not finish: {err:#}");
    ExitCode::from(if err.is::<PermissionDeclined>() {
        EXIT_DECLINED
    } else {
        EXIT_FAILED
    })
}
