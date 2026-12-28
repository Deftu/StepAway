use gpui::{
    Div, InteractiveElement, IntoElement, MouseButton, ParentElement, StatefulInteractiveElement,
    Styled, div, px, transparent_black,
};

use super::Control;
use crate::ui::components::{Icon, icon};
use crate::ui::theme::Theme;

/// GNOME / libadwaita: small circular buttons with a resting background.
pub fn round(theme: Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(10.))
        .child(button(Control::Minimize, theme))
        .child(button(Control::Close, theme))
}

fn button(control: Control, theme: Theme) -> impl IntoElement {
    let glyph = match control {
        Control::Minimize => Icon::Minimize,
        Control::Close => Icon::Close,
    };

    control
        .button()
        .size(px(24.))
        .rounded_full()
        .bg(theme.state_hover)
        .hover(|style| style.bg(theme.state_pressed))
        .active(|style| style.bg(theme.text_primary.opacity(0.2)))
        .border_2()
        .border_color(transparent_black())
        .focus_visible(|style| style.border_color(theme.accent_ring))
        // Pressing a button must not start dragging the window.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, _| control.run(window))
        .child(icon(glyph, px(16.), theme.text_primary))
}
