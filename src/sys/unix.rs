//! Shared by Linux and macOS.

use anyhow::{Context, Result, ensure};
use std::fs;
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::{Command, ExitCode};

use crate::app::AppEvent;
use crate::paths;

/// Packages for these systems do the installing, so every launch is a normal one.
pub fn run_setup() -> Option<ExitCode> {
    None
}

/// Runs a program to completion and fails unless it reports success.
pub fn run(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("could not start {program}"))?;
    ensure!(status.success(), "{program} failed with {status}");
    Ok(())
}

/// Returns false when another copy is already running, after telling that copy about this launch.
pub fn claim_instance(on_event: impl Fn(AppEvent) -> bool + Send + 'static) -> bool {
    let Some(dir) = paths::data_dir() else {
        return true;
    };
    let path = dir.join("instance.sock");

    // Connecting is the whole message. A socket left behind by a crash refuses the connection.
    if UnixStream::connect(&path).is_ok() {
        return false;
    }

    let _ = fs::create_dir_all(&dir);
    let _ = fs::remove_file(&path);
    match UnixListener::bind(&path) {
        Ok(listener) => {
            std::thread::spawn(move || {
                for connection in listener.incoming() {
                    if connection.is_ok() && !on_event(AppEvent::ShowSettings) {
                        break;
                    }
                }
            });
        }
        Err(err) => log::warn!("Could not listen for other launches: {err}"),
    }

    true
}
