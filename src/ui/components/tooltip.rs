use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use std::time::Duration;

use crate::ui::theme::{FONT_SANS, RADIUS_SM, TextStyles, Theme};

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
            .px(px(8.))
            .py(px(4.))
            .border_1()
            .border_color(theme.border_default)
            .rounded(RADIUS_SM)
            .bg(theme.background_elevated)
            .shadow(theme.shadow_md())
            .font_family(FONT_SANS)
            .label_base()
            .text_color(theme.text_primary)
            .child(self.0.clone())
    }
}
