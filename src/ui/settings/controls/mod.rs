//! Controls that read and change the application state.

mod action_select;
mod quick_actions;
mod timeout_input;

use gpui::{Context, Entity, SharedString};

pub use action_select::ActionSelect;
pub use quick_actions::QuickActions;
pub use timeout_input::TimeoutInput;

use crate::state::AppState;
use crate::ui::components::Switch;

/// A switch that writes one boolean of the application state.
pub fn state_switch(
    label: impl Into<SharedString>,
    checked: bool,
    state: &Entity<AppState>,
    set: impl Fn(&mut AppState, bool, &mut Context<AppState>) + 'static,
) -> Switch {
    let state = state.clone();
    Switch::new(label, checked, move |checked, _, cx| {
        state.update(cx, |state, cx| set(state, checked, cx));
    })
}
