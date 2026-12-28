use serde::{Deserialize, Serialize};

/// Something the app can do to the computer, either on timeout or from a quick action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Turns the displays off; the machine keeps running.
    Sleep,
    Lock,
    LockAndSleep,
    Suspend,
    Shutdown,
}

impl Action {
    pub const ALL: [Action; 5] = [
        Action::Sleep,
        Action::Lock,
        Action::LockAndSleep,
        Action::Suspend,
        Action::Shutdown,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::Sleep => "Sleep Displays",
            Action::Lock => "Lock OS",
            Action::LockAndSleep => "Lock OS & Sleep Displays",
            Action::Suspend => "Suspend System",
            Action::Shutdown => "Shutdown System",
        }
    }

    pub fn warning_verb(self) -> &'static str {
        match self {
            Action::Sleep => "Sleeping displays",
            Action::Lock | Action::LockAndSleep => "Locking",
            Action::Suspend => "Suspending",
            Action::Shutdown => "Shutting down",
        }
    }

    pub fn failure_message(self) -> &'static str {
        match self {
            Action::Sleep => "Couldn't turn off your displays",
            Action::Lock | Action::LockAndSleep => "Couldn't lock your computer",
            Action::Suspend => "Couldn't suspend your computer",
            Action::Shutdown => "Couldn't shut down your computer",
        }
    }

    /// How long the warning is up before the action runs.
    pub fn warning_secs(self) -> u64 {
        match self {
            Action::Shutdown => 60,
            _ => 15,
        }
    }
}
