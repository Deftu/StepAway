use serde::Serialize;
use std::time::Duration;
use system_idle_time::get_idle_time;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::state::AppState;
use crate::sys::{self, Action};

const OVERLAY: &str = "overlay";

#[derive(Clone, Serialize)]
struct WarningTick {
    remaining: u64,
    action: Action,
}

pub fn init_background_worker(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_raw_idle = 0;
        // Idle time is measured from this point instead of the last input, so that pausing or an
        // inhibitor restarts the countdown rather than letting it fire the moment they end.
        let mut baseline = 0;
        let mut last_idle = 0;
        let mut warning_active = false;
        let mut action_triggered = false;

        loop {
            std::thread::sleep(Duration::from_secs(1));

            let settings = app.state::<AppState>().settings();
            let raw_idle = get_idle_time().map(|t| t.as_secs()).unwrap_or(0);
            let input_received = raw_idle < last_raw_idle;
            let away_secs = last_raw_idle;
            last_raw_idle = raw_idle;

            if input_received || raw_idle < baseline || settings.paused {
                baseline = raw_idle;
            }

            let timeout_secs = settings.timeout_minutes.max(1) * 60;
            let warning_secs = settings.action.warning_secs().min(timeout_secs / 2);

            // Inhibitors are only polled while the warning is up, since some of them spawn processes.
            let in_warning_window =
                (raw_idle - baseline) + warning_secs >= timeout_secs && last_idle < timeout_secs;
            if in_warning_window && settings.inhibitors.any_active() {
                baseline = raw_idle;
            }

            let idle_secs = raw_idle - baseline;
            let remaining_secs = timeout_secs.saturating_sub(idle_secs);

            if warning_active && idle_secs < last_idle {
                warning_active = false;
                let _ = app.emit_to(OVERLAY, "warning-hide", ());
            }

            if remaining_secs <= warning_secs && remaining_secs > 0 && idle_secs > 0 {
                if !warning_active {
                    warning_active = true;
                    if let Some(overlay) = app.get_webview_window(OVERLAY) {
                        let _ = overlay.set_ignore_cursor_events(true);
                        let _ = overlay.show();
                    }
                }

                let _ = app.emit_to(
                    OVERLAY,
                    "warning-tick",
                    WarningTick {
                        remaining: remaining_secs,
                        action: settings.action,
                    },
                );
            }

            if idle_secs >= timeout_secs && last_idle < timeout_secs {
                action_triggered = true;

                warning_active = false;
                if let Some(overlay) = app.get_webview_window(OVERLAY) {
                    let _ = overlay.hide();
                }

                sys::perform(settings.action);
            }

            if action_triggered && input_received {
                let minutes_away = away_secs / 60;
                let unit = if minutes_away == 1 {
                    "minute"
                } else {
                    "minutes"
                };

                let _ = app
                    .notification()
                    .builder()
                    .title("Welcome back!")
                    .body(format!("You were away for {minutes_away} {unit}."))
                    .show();

                action_triggered = false;
            }

            last_idle = idle_secs;
        }
    });
}
