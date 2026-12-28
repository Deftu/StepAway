use super::components::Icon;
use crate::action::Action;

pub fn action_icon(action: Action) -> Icon {
    match action {
        Action::Sleep => Icon::DisplayOff,
        Action::Lock => Icon::Lock,
        Action::LockAndSleep => Icon::DisplayLock,
        Action::Suspend => Icon::Moon,
        Action::Shutdown => Icon::Power,
    }
}
