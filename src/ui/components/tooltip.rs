use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use std::time::Duration;

use crate::ui::theme::{FONT, Materials, RADIUS_CONTROL, TextStyles, Theme};

pub const TOOLTIP_DELAY: Duration = Duration::from_millis(400);

struct Tooltip(SharedString);

pub fn tooltip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| cx.new(|_| Tooltip(text.clone())).into()
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);

        div()
            .px(px(11.))
            .py(px(7.))
            .rounded(RADIUS_CONTROL)
            .float(&theme)
            .font_family(FONT)
            .label_sm()
            .text_color(theme.text_primary)
            .child(self.0.clone())
    }
}
