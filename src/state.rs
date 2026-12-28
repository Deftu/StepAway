use anyhow::Result;
use gpui::{Context, Task};
use std::time::Duration;

use crate::autostart;
use crate::paths;
use crate::settings::{Settings, SettingsFile, SharedSettings, clamp_timeout};

/// The slider reports every step, and each save rewrites the settings file.
const SAVE_DELAY: Duration = Duration::from_millis(300);

/// What the settings window shows and edits.
pub struct AppState {
    settings: Settings,
    shared: SharedSettings,
    file: Option<SettingsFile>,
    pending_save: Option<Task<()>>,
    autostart: bool,
}

impl AppState {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let file = paths::data_dir().map(|dir| SettingsFile::new(dir.join("settings.json")));
        if file.is_none() {
            log::error!("There is no folder to keep the settings in, so changes will be lost");
        }
        let settings = file.as_ref().map(SettingsFile::load).unwrap_or_default();

        let autostart = autostart::is_enabled().unwrap_or_else(|err| {
            log::warn!("Failed to read the autostart entry: {err:#}");
            false
        });

        cx.on_app_quit(|this, _| {
            this.flush();
            async {}
        })
        .detach();

        Self {
            shared: SharedSettings::new(settings.clone()),
            settings,
            file,
            pending_save: None,
            autostart,
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn shared_settings(&self) -> SharedSettings {
        self.shared.clone()
    }

    pub fn autostart(&self) -> bool {
        self.autostart
    }

    pub fn set_timeout_minutes(&mut self, minutes: u64, cx: &mut Context<Self>) {
        self.change(
            |settings| settings.timeout_minutes = clamp_timeout(minutes),
            cx,
        );
    }

    pub fn change(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let mut settings = self.settings.clone();
        change(&mut settings);
        if settings == self.settings {
            return;
        }

        self.shared.set(settings.clone());
        self.settings = settings;
        self.pending_save = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let _ = this.update(cx, |this, _| this.flush());
        }));
        cx.notify();
    }

    pub fn set_autostart(&mut self, enabled: bool, cx: &mut Context<Self>) -> Result<()> {
        autostart::set_enabled(enabled)?;
        self.autostart = enabled;
        cx.notify();
        Ok(())
    }

    /// Writes any change that is still waiting on the save delay.
    pub fn flush(&mut self) {
        if self.pending_save.take().is_none() {
            return;
        }

        if let Some(file) = &self.file
            && let Err(err) = file.save(&self.settings)
        {
            log::error!("Failed to save the settings: {err:#}");
        }
    }
}
