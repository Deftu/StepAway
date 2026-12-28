use gpui::{Div, ParentElement, Pixels, Styled, div, relative};

use crate::ui::theme::{Glow, Materials, Theme};

/// A bar that is filled up to `fraction`.
pub fn progress(fraction: f32, height: Pixels, theme: &Theme) -> Div {
    div().w_full().h(height).rounded_full().well(theme).child(
        div()
            .h_full()
            .w(relative(fraction.clamp(0., 1.)))
            .rounded_full()
            .lit(&theme.accent, Glow::SWITCH, theme),
    )
}
