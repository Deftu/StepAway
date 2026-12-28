use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Role,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use super::TimeoutInput;
use crate::ui::components::{Icon, icon};
use crate::ui::theme::{CONTROL_SM, Materials, RADIUS_INNER, Theme};

/// Left out of the tab order, because the arrow keys do the same from the field.
pub fn step_button(
    glyph: Icon,
    up: bool,
    enabled: bool,
    theme: Theme,
    cx: &mut Context<TimeoutInput>,
) -> impl IntoElement + use<> {
    div()
        .id(if up { "more" } else { "less" })
        .role(Role::Button)
        .aria_label(if up {
            "One minute more"
        } else {
            "One minute less"
        })
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(CONTROL_SM)
        .rounded(RADIUS_INNER)
        .quiet(&theme)
        .map(|this| {
            if enabled {
                this.cursor_pointer()
                    .hover(|style| style.quiet_hovered(&theme))
                    .active(|style| style.top(px(1.)))
                    // Focusing the field would select its text.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| this.step(up, cx)))
            } else {
                this.opacity(0.5)
            }
        })
        .child(icon(glyph, px(14.), theme.text_secondary))
}
