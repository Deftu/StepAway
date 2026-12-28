use gpui::{IntoElement, ParentElement, Styled, div, px};

use crate::ui::components::{Icon, tile};
use crate::ui::theme::{TextStyles, Theme};

/// The app's mark, next to every page of setup.
pub fn render(theme: &Theme) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .w(px(220.))
        .h_full()
        // Centers the group on the window instead of the area below the title bar.
        .pb(px(34.))
        .child(tile(Icon::Mark, px(76.), &theme.accent, theme))
        .child(
            div()
                .pt(px(18.))
                .heading_4()
                .text_color(theme.text_primary)
                .child("Step Away"),
        )
        .child(
            div()
                .body_sm()
                .text_color(theme.text_muted)
                .child(concat!("Version ", env!("CARGO_PKG_VERSION"))),
        )
}
