use anyhow::{Result, anyhow};
use futures::channel::{mpsc, oneshot};
use std::path::PathBuf;
use std::thread;

use crate::sys::platform::setup::{Existing, Options, Progress, install, uninstall};

/// The work behind the progress page.
pub enum Job {
    Install(Options),
    Uninstall {
        existing: Existing,
        remove_settings: bool,
    },
}

pub struct RunningJob {
    pub progress: mpsc::UnboundedReceiver<Progress>,
    result: oneshot::Receiver<Result<PathBuf>>,
}

impl Job {
    /// Runs on a thread of its own, because it blocks for as long as the permission prompt is up.
    pub fn start(self) -> RunningJob {
        let (progress_sender, progress) = mpsc::unbounded();
        let (result_sender, result) = oneshot::channel();

        thread::spawn(move || {
            let report = move |progress| {
                let _ = progress_sender.unbounded_send(progress);
            };
            let _ = result_sender.send(self.run(&report));
        });

        RunningJob { progress, result }
    }

    /// Returns the folder it worked on.
    fn run(self, report: &dyn Fn(Progress)) -> Result<PathBuf> {
        match self {
            Job::Install(options) => {
                install(&options, report)?;
                Ok(options.location)
            }
            Job::Uninstall {
                existing,
                remove_settings,
            } => {
                uninstall(&existing, remove_settings, report)?;
                Ok(existing.location)
            }
        }
    }
}

impl RunningJob {
    pub async fn finish(self) -> Result<PathBuf> {
        self.result
            .await
            .unwrap_or_else(|_| Err(anyhow!("Setup stopped unexpectedly. Try again.")))
    }
}
