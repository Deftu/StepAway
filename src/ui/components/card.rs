use gpui::{
    AnyElement, Div, IntoElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder,
    px,
};

use crate::ui::theme::{RADIUS_LG, TextStyles, Theme};

/// A setting: what it is on the left, its control on the right.
pub struct Row {
    title: &'static str,
    description: &'static str,
    control: AnyElement,
}

impl Row {
    pub fn new(title: &'static str, description: &'static str, control: impl IntoElement) -> Self {
        Self {
            title,
            description,
            control: control.into_any_element(),
        }
    }
}

/// A titled block of the settings window.
pub fn section(title: &str, theme: Theme) -> Div {
    div().flex().flex_col().gap(px(8.)).child(
        div()
            .pl(px(4.))
            .overline()
            .text_color(theme.text_secondary)
            .child(SharedString::from(title.to_uppercase())),
    )
}

/// A bordered list with a divider between its rows.
pub fn card(rows: impl IntoIterator<Item = Row>, theme: Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .border_1()
        .border_color(theme.border_subtle)
        .rounded(RADIUS_LG)
        .bg(theme.background_surface)
        .children(rows.into_iter().enumerate().map(|(index, row)| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .min_h(px(56.))
                .px(px(16.))
                .py(px(12.))
                .when(index > 0, |this| {
                    this.border_t_1().border_color(theme.border_subtle)
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().body_base().child(row.title))
                        .child(
                            div()
                                .body_sm()
                                .text_color(theme.text_muted)
                                .child(row.description),
                        ),
                )
                .child(row.control)
        }))
}

/// Holds a control that needs a fixed share of the row.
pub fn row_control() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .w(px(280.))
}
