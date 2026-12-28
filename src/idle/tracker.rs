use crate::action::Action;
use crate::settings::Settings;

#[derive(Debug, PartialEq)]
pub enum IdleEvent {
    Warning { remaining: u64, action: Action },
    WarningCancelled,
    Triggered(Action),
    Returned { minutes_away: u64 },
}

/// Turns polls of the system idle time into events. Knows nothing about clocks or threads.
#[derive(Default)]
pub struct IdleTracker {
    started: bool,
    last_raw_idle: u64,
    /// Idle time is measured from this point instead of the last input, so that starting the app,
    /// pausing or an inhibitor restarts the countdown rather than letting it fire right away.
    baseline: u64,
    last_idle: u64,
    warning_active: bool,
    action_triggered: bool,
}

impl IdleTracker {
    /// Advances by one poll of the system idle time, in seconds.
    ///
    /// `inhibited` is only called while the warning is up, since some inhibitors spawn processes.
    pub fn tick(
        &mut self,
        raw_idle: u64,
        settings: &Settings,
        inhibited: impl FnOnce() -> bool,
    ) -> Vec<IdleEvent> {
        let mut events = Vec::new();

        let input_received = raw_idle < self.last_raw_idle;
        let away_secs = self.last_raw_idle;
        self.last_raw_idle = raw_idle;

        if !self.started || input_received || raw_idle < self.baseline || settings.paused {
            self.started = true;
            self.baseline = raw_idle;
        }

        let timeout_secs = settings.timeout_minutes.max(1) * 60;
        let warning_secs = settings.action.warning_secs().min(timeout_secs / 2);

        let in_warning_window = (raw_idle - self.baseline) + warning_secs >= timeout_secs
            && self.last_idle < timeout_secs;
        if in_warning_window && inhibited() {
            self.baseline = raw_idle;
        }

        let idle_secs = raw_idle - self.baseline;
        let remaining = timeout_secs.saturating_sub(idle_secs);

        if self.warning_active && idle_secs < self.last_idle {
            self.warning_active = false;
            events.push(IdleEvent::WarningCancelled);
        }

        if remaining <= warning_secs && remaining > 0 && idle_secs > 0 {
            self.warning_active = true;
            events.push(IdleEvent::Warning {
                remaining,
                action: settings.action,
            });
        }

        if idle_secs >= timeout_secs && self.last_idle < timeout_secs {
            self.action_triggered = true;
            self.warning_active = false;
            events.push(IdleEvent::Triggered(settings.action));
        }

        if self.action_triggered && input_received {
            self.action_triggered = false;
            events.push(IdleEvent::Returned {
                minutes_away: away_secs / 60,
            });
        }

        self.last_idle = idle_secs;
        events
    }
}
