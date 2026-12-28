mod caption;
mod round;

use gpui::{
    Div, InteractiveElement, Role, Stateful, StatefulInteractiveElement, Styled, Window, div,
};

use crate::ui::components::{TOOLTIP_DELAY, tooltip};

pub use caption::caption;
pub use round::round;

#[derive(Clone, Copy)]
enum Control {
    Minimize,
    Close,
}

impl Control {
    fn label(self) -> &'static str {
        match self {
            Control::Minimize => "Minimize",
            Control::Close => "Close",
        }
    }

    fn run(self, window: &mut Window) {
        match self {
            Control::Minimize => window.minimize_window(),
            Control::Close => window.remove_window(),
        }
    }

    /// The parts of a button that every style shares.
    fn button(self) -> Stateful<Div> {
        div()
            .id(self.label())
            .role(Role::Button)
            .aria_label(self.label())
            .focusable()
            .tab_stop(true)
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .tooltip(tooltip(self.label()))
            .tooltip_show_delay(TOOLTIP_DELAY)
    }
}
