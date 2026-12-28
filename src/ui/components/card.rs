use gpui::{
    AnyElement, Div, IntoElement, ParentElement, SharedString, Styled, div, linear_color_stop,
    linear_gradient, px, relative,
};

use crate::ui::theme::{Materials, TextStyles, Theme};

const ROW_HEIGHT: f32 = 64.;

/// A setting: what it is on the left, its control on the right.
pub struct Row {
    title: SharedString,
    description: SharedString,
    control: AnyElement,
}

impl Row {
    pub fn new(
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        control: impl IntoElement,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            control: control.into_any_element(),
        }
    }
}

/// A raised list of settings.
pub fn card(rows: Vec<Row>, theme: &Theme) -> Div {
    let height = ROW_HEIGHT * rows.len() as f32;
    div()
        .flex()
        .flex_col()
        .flex_none()
        .card(height, theme)
        .children(rows.into_iter().enumerate().map(|(index, row)| {
            div()
                .relative()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .h(px(ROW_HEIGHT))
                .px(px(16.))
                .children((index > 0).then(|| divider(theme)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .label_lg()
                                .text_color(theme.text_primary)
                                .child(row.title),
                        )
                        .child(
                            div()
                                .body_sm()
                                .text_color(theme.text_muted)
                                .truncate()
                                .child(row.description),
                        ),
                )
                .child(row.control)
        }))
}

/// A hairline that fades out towards both ends.
fn divider(theme: &Theme) -> Div {
    let line = theme.border_subtle;
    let fade = |angle| {
        div().h_full().w(relative(0.15)).bg(linear_gradient(
            angle,
            linear_color_stop(line.opacity(0.), 0.),
            linear_color_stop(line, 1.),
        ))
    };

    div()
        .absolute()
        .top_0()
        .left(px(16.))
        .right(px(16.))
        .h(px(1.))
        .flex()
        .child(fade(90.))
        .child(div().h_full().flex_1().bg(line))
        .child(fade(270.))
}
