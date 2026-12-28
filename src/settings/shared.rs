use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::Settings;

/// The settings as seen by the idle worker, which runs on its own thread.
#[derive(Clone)]
pub struct SharedSettings(Arc<Mutex<Settings>>);

impl SharedSettings {
    pub fn new(settings: Settings) -> Self {
        Self(Arc::new(Mutex::new(settings)))
    }

    pub fn get(&self) -> Settings {
        self.lock().clone()
    }

    pub fn set(&self, settings: Settings) {
        *self.lock() = settings;
    }

    /// The lock is only held for a copy or an assignment, so a poisoned one still holds good data.
    fn lock(&self) -> MutexGuard<'_, Settings> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
