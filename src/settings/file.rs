use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use super::{Settings, clamp_timeout};

/// Settings stored as a JSON object on disk.
pub struct SettingsFile {
    path: PathBuf,
}

impl SettingsFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Falls back to the defaults when there is no usable file.
    pub fn load(&self) -> Settings {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(err) => {
                if err.kind() != ErrorKind::NotFound {
                    log::error!("Could not read the settings: {err}");
                }
                return Settings::default();
            }
        };

        match serde_json::from_str(&text) {
            Ok(values) => from_json(&values),
            Err(err) => {
                log::error!("The settings file is damaged, starting from the defaults: {err}");
                self.keep_damaged_copy();
                Settings::default()
            }
        }
    }

    pub fn save(&self, settings: &Settings) -> Result<()> {
        let dir = self.path.parent().context("settings path has no parent")?;
        fs::create_dir_all(dir)?;

        // Renaming into place keeps the old file intact if the write is cut short by a shutdown.
        let temp_path = self.path.with_extension("json.tmp");
        let mut file = File::create(&temp_path)?;
        file.write_all(serde_json::to_string_pretty(&to_json(settings))?.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp_path, &self.path)?;
        Ok(())
    }

    /// The next save overwrites the file, which may still hold something worth recovering.
    fn keep_damaged_copy(&self) {
        if let Err(err) = fs::copy(&self.path, self.path.with_extension("json.damaged")) {
            log::warn!("Could not keep a copy of the damaged settings: {err}");
        }
    }
}

/// Reads each key on its own, so one bad value does not discard the rest.
fn from_json(values: &Map<String, Value>) -> Settings {
    let defaults = Settings::default();
    Settings {
        timeout_minutes: clamp_timeout(read(values, "timeout_minutes", defaults.timeout_minutes)),
        action: read(values, "action", defaults.action),
        paused: read(values, "is_paused", defaults.paused),
        inhibitors: read(values, "inhibitors", defaults.inhibitors),
    }
}

fn read<T: DeserializeOwned>(values: &Map<String, Value>, key: &str, default: T) -> T {
    let Some(value) = values.get(key) else {
        return default;
    };

    T::deserialize(value).unwrap_or_else(|err| {
        log::warn!("Ignoring the saved value for {key}: {err}");
        default
    })
}

fn to_json(settings: &Settings) -> Value {
    json!({
        "timeout_minutes": settings.timeout_minutes,
        "action": settings.action,
        "is_paused": settings.paused,
        "inhibitors": settings.inhibitors,
    })
}
