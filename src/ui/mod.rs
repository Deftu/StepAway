mod action_icon;
pub mod components;
mod fonts;
mod settings;
pub mod shell;
pub mod theme;

use gpui::{App, KeyBinding};

use crate::actions::{FocusNext, FocusPrevious};
use crate::sys;

pub use action_icon::action_icon;
pub use settings::SettingsWindow;

/// Has to run before the first window opens.
pub fn init(cx: &mut App) {
    fonts::load(cx);
    cx.set_reduce_motion(sys::prefers_reduced_motion());
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
}
