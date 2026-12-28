use gpui::{Div, ParentElement, Styled, div, px};

use super::title_bar::drag_area;
use crate::identity::APP_NAME;
use crate::ui::components::{Icon, tile};
use crate::ui::theme::{TextStyles, Theme};

/// The app's mark and name, which the window can be dragged by.
pub fn brand(theme: &Theme) -> Div {
    drag_area()
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(16.))
        .child(tile(Icon::Mark, px(24.), &theme.accent, theme))
        .child(
            div()
                .wordmark()
                .text_color(theme.text_primary)
                .child(APP_NAME),
        )
}
