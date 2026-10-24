use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

use crate::inhibitors::Inhibitors;
use crate::sys::Action;

const STORE_FILE: &str = "settings.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub timeout_minutes: u64,
    pub action: Action,
    pub paused: bool,
    pub inhibitors: Inhibitors,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            timeout_minutes: 5,
            action: Action::Sleep,
            paused: false,
            inhibitors: Inhibitors::default(),
        }
    }
}

pub struct AppState {
    settings: Mutex<Settings>,
}

impl AppState {
    pub fn new(app: &AppHandle) -> Self {
        let mut settings = Settings::default();

        if let Ok(store) = app.store(STORE_FILE) {
            if let Some(v) = store.get("timeout_minutes").and_then(|v| v.as_u64()) {
                settings.timeout_minutes = v.max(1);
            }

            if let Some(v) = store
                .get("action")
                .and_then(|v| serde_json::from_value(v).ok())
            {
                settings.action = v;
            }

            if let Some(v) = store.get("is_paused").and_then(|v| v.as_bool()) {
                settings.paused = v;
            }

            if let Some(v) = store
                .get("inhibitors")
                .and_then(|v| serde_json::from_value(v).ok())
            {
                settings.inhibitors = v;
            }
        }

        Self {
            settings: Mutex::new(settings),
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }
}

#[tauri::command]
pub fn get_settings(state: tauri::State<AppState>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn update_settings(app: AppHandle, state: tauri::State<AppState>, mut settings: Settings) {
    settings.timeout_minutes = settings.timeout_minutes.max(1);

    if let Ok(store) = app.store(STORE_FILE) {
        store.set("timeout_minutes", json!(settings.timeout_minutes));
        store.set("action", json!(settings.action));
        store.set("is_paused", json!(settings.paused));
        store.set("inhibitors", json!(settings.inhibitors));
        let _ = store.save();
    }

    *state.settings.lock().unwrap() = settings;
}
