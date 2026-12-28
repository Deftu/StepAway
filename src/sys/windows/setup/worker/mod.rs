//! The part of an install or uninstall that needs an administrator, run in a process of its own.
//!
//! The elevated process takes its task from the command line, which cannot change once Windows has
//! asked the user, and looks up everything it runs or removes by itself. It only ever writes to the
//! pipe.

mod pipe;
mod task;

use anyhow::{Context, Error, Result, anyhow, bail};
use log::{Level, LevelFilter, Log, Metadata, Record};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};

use super::command_line::WORKER_FLAG;
use super::elevation;
use super::progress::{Progress, Step};
use super::{install, uninstall};
use pipe::PipeServer;
pub use task::Task;

/// One line of JSON each.
#[derive(Serialize, Deserialize)]
enum Message {
    Progress(Progress),
    Log { level: Level, text: String },
    Done,
    Failed { message: String, details: String },
}

/// Runs `task` as an administrator and waits for it.
pub fn run_elevated(task: &Task, report: &dyn Fn(Progress), waiting: f32) -> Result<()> {
    const INTERRUPTED: &str = "Setup stopped before it was done. Try again.";

    let server = PipeServer::create().context(INTERRUPTED)?;
    let mut arguments = format!("{WORKER_FLAG} {}", server.name());
    for arg in task.to_args() {
        // Locations never contain quotes or end in a backslash, so they need no escaping.
        arguments.push_str(&format!(" \"{arg}\""));
    }

    report(Step::AskingPermission.at(waiting));
    let process = elevation::start_elevated(&arguments).map_err(|err| {
        if err.is::<elevation::PermissionDeclined>() {
            err
        } else {
            err.context("Windows couldn't start setup as an administrator. Try again.")
        }
    })?;

    let connection = server.accept(&process).context(INTERRUPTED)?;
    for line in BufReader::new(connection).lines() {
        let line = line.context(INTERRUPTED)?;
        match serde_json::from_str(&line).context(INTERRUPTED)? {
            Message::Progress(progress) => report(progress),
            Message::Log { level, text } => log::log!(level, "{text}"),
            Message::Done => return Ok(()),
            Message::Failed { message, details } if details.is_empty() => bail!(message),
            Message::Failed { message, details } => return Err(anyhow!(details).context(message)),
        }
    }
    Err(anyhow!("the elevated process exited early").context(INTERRUPTED))
}

/// The elevated side.
pub fn run(pipe: &str, task: &Task) -> ExitCode {
    let Ok(connection) = pipe::connect(pipe) else {
        return ExitCode::FAILURE;
    };
    let sender = Sender(Arc::new(Mutex::new(connection)));
    if log::set_boxed_logger(Box::new(sender.clone())).is_ok() {
        log::set_max_level(LevelFilter::Info);
    }

    let report = |progress| sender.send(&Message::Progress(progress));
    let result = match task {
        Task::Install {
            scope,
            location,
            desktop_shortcut,
        } => install::install_elevated(*scope, location, *desktop_shortcut, &report),
        Task::Uninstall { scope, location } => {
            uninstall::remove_elevated(*scope, location, &report)
        }
    };

    match result {
        Ok(()) => {
            sender.send(&Message::Done);
            ExitCode::SUCCESS
        }
        Err(err) => {
            sender.send(&failure(&err));
            ExitCode::FAILURE
        }
    }
}

fn failure(err: &Error) -> Message {
    Message::Failed {
        message: err.to_string(),
        details: err
            .chain()
            .skip(1)
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(": "),
    }
}

/// Writes messages to the pipe. The log goes there too, because the log file sits in a folder that
/// other programs of the user can redirect.
#[derive(Clone)]
struct Sender(Arc<Mutex<File>>);

impl Sender {
    /// Stopping halfway would leave a broken install, so the task carries on when nobody listens.
    fn send(&self, message: &Message) {
        if let Ok(mut line) = serde_json::to_string(message) {
            line.push('\n');
            let mut connection = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let _ = connection.write_all(line.as_bytes());
        }
    }
}

impl Log for Sender {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            self.send(&Message::Log {
                level: record.level(),
                text: record.args().to_string(),
            });
        }
    }

    fn flush(&self) {}
}
