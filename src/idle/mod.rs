mod tracker;

#[cfg(test)]
mod tests;

use std::thread;
use std::time::Duration;
use system_idle_time::get_idle_time;

use crate::settings::SharedSettings;
use tracker::IdleTracker;

pub use tracker::IdleEvent;

const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// Watches for idle time on its own thread until `on_event` returns false.
pub fn start_worker(
    settings: SharedSettings,
    on_event: impl Fn(IdleEvent) -> bool + Send + 'static,
) {
    thread::spawn(move || {
        let mut tracker = IdleTracker::default();
        let mut clock = IdleClock::default();

        loop {
            thread::sleep(POLL_INTERVAL);

            let settings = settings.get();
            let events = tracker.tick(clock.seconds(), &settings, || {
                settings.inhibitors.any_active()
            });
            for event in events {
                if !on_event(event) {
                    return;
                }
            }
        }
    });
}

#[derive(Default)]
struct IdleClock {
    failing: bool,
}

impl IdleClock {
    /// Seconds since the last input. A failed reading counts as input, so that nothing runs on a
    /// guess.
    fn seconds(&mut self) -> u64 {
        match get_idle_time() {
            Ok(idle) => {
                self.failing = false;
                idle.as_secs()
            }
            Err(err) => {
                if !self.failing {
                    log::error!("Could not read the idle time, so the timer is on hold: {err}");
                }
                self.failing = true;
                0
            }
        }
    }
}
