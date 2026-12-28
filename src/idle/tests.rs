use super::tracker::{IdleEvent, IdleTracker};
use crate::action::Action;
use crate::settings::Settings;

fn settings() -> Settings {
    Settings {
        timeout_minutes: 1,
        ..Settings::default()
    }
}

/// Ticks through `seconds` and returns the events along with the second they fired on.
fn run(
    tracker: &mut IdleTracker,
    seconds: impl IntoIterator<Item = u64>,
    settings: &Settings,
    inhibited: bool,
) -> Vec<(u64, IdleEvent)> {
    seconds
        .into_iter()
        .flat_map(|second| {
            tracker
                .tick(second, settings, || inhibited)
                .into_iter()
                .map(move |event| (second, event))
        })
        .collect()
}

#[test]
fn warns_then_triggers_once_then_welcomes_back() {
    let mut tracker = IdleTracker::default();
    let events = run(&mut tracker, 0..=200, &settings(), false);

    let warning = |remaining| IdleEvent::Warning {
        remaining,
        action: Action::Sleep,
    };
    assert_eq!(events.first(), Some(&(45, warning(15))));
    assert_eq!(events[14], (59, warning(1)));
    assert_eq!(events[15..], [(60, IdleEvent::Triggered(Action::Sleep))]);

    let events = run(&mut tracker, [0, 1, 2], &settings(), false);
    assert_eq!(events, [(0, IdleEvent::Returned { minutes_away: 3 })]);
}

#[test]
fn input_during_the_warning_cancels_it() {
    let mut tracker = IdleTracker::default();
    run(&mut tracker, 0..=50, &settings(), false);

    let events = run(&mut tracker, 0..=44, &settings(), false);
    assert_eq!(events, [(0, IdleEvent::WarningCancelled)]);
}

#[test]
fn starting_while_already_away_begins_a_full_countdown() {
    let mut tracker = IdleTracker::default();
    assert_eq!(run(&mut tracker, 500..=544, &settings(), false), []);

    let events = run(&mut tracker, 545..=560, &settings(), false);
    assert_eq!(
        events.last(),
        Some(&(560, IdleEvent::Triggered(Action::Sleep)))
    );
}

#[test]
fn unpausing_restarts_the_countdown() {
    let mut tracker = IdleTracker::default();
    let paused = Settings {
        paused: true,
        ..settings()
    };
    assert_eq!(run(&mut tracker, 1..=300, &paused, false), []);

    let events = run(&mut tracker, 301..=360, &settings(), false);
    assert_eq!(events.first().unwrap().0, 345);
    assert_eq!(
        events.last(),
        Some(&(360, IdleEvent::Triggered(Action::Sleep)))
    );
}

#[test]
fn an_inhibitor_holds_off_the_warning() {
    let mut tracker = IdleTracker::default();
    assert_eq!(run(&mut tracker, 1..=300, &settings(), true), []);
}
