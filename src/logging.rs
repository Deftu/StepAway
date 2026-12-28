//! Logs to stderr and to a file, since release builds have no console to read.

use env_logger::{Builder, Env, Target};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::panic;
use std::path::Path;

use crate::identity::APP_NAME;
use crate::paths;

const LOG_FILE: &str = "step-away.log";
const OLD_LOG_FILE: &str = "step-away.old.log";

/// A log past this size is set aside at startup, and the one set aside before it is dropped.
const MAX_LOG_BYTES: u64 = 1024 * 1024;

const DEFAULT_FILTER: &str = "warn,step_away=info";

pub fn init() {
    let file = paths::log_dir().map(|dir| open_log(&dir));

    let mut builder = Builder::from_env(Env::default().default_filter_or(DEFAULT_FILTER));
    if let Some(Ok(file)) = &file {
        match file.try_clone() {
            Ok(file) => {
                builder.target(Target::Pipe(Box::new(Tee(file))));
            }
            Err(err) => eprintln!("Could not write to the log file: {err}"),
        }
    }
    builder.init();

    if let Some(Err(err)) = file {
        log::warn!("Could not open the log file: {err}");
    }
    log_panics();
    log::info!("Starting {APP_NAME} {}", env!("CARGO_PKG_VERSION"));
}

fn open_log(dir: &Path) -> io::Result<File> {
    fs::create_dir_all(dir)?;

    let path = dir.join(LOG_FILE);
    if fs::metadata(&path).is_ok_and(|metadata| metadata.len() > MAX_LOG_BYTES) {
        fs::rename(&path, dir.join(OLD_LOG_FILE))?;
    }

    OpenOptions::new().create(true).append(true).open(path)
}

fn log_panics() {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        log::error!("{info}");
        default_hook(info);
    }));
}

struct Tee(File);

impl Write for Tee {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // Release builds on Windows have no stderr, which must not keep a line out of the file.
        let _ = io::stderr().write_all(bytes);
        self.0.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
