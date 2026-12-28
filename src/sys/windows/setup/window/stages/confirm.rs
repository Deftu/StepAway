use gpui::{Context, Div, ParentElement, Styled, div, px};

use super::SetupWindow;
use crate::ui::components::{Button, ButtonKind, Row, Switch, card};
use crate::ui::shell;
use crate::ui::theme::{TextStyles, Theme};

impl SetupWindow {
    pub(super) fn render_confirmation(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let this = cx.entity();
        let keep_settings =
            Switch::new("Keep my settings", self.keeps_settings, move |on, _, cx| {
                this.update(cx, |this, cx| {
                    this.keeps_settings = on;
                    cx.notify();
                });
            });

        shell::page("Remove Step Away?", theme)
            .child(
                div()
                    .body_base()
                    .text_color(theme.text_secondary)
                    .child("Your computer goes back to its own sleep settings."),
            )
            .child(card(
                vec![Row::new(
                    "Keep my settings",
                    "They'll be there if you install it again.",
                    keep_settings,
                )],
                theme,
            ))
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(Button::new(
                        "keep",
                        "Keep it",
                        ButtonKind::Quiet,
                        |_, window, _| window.remove_window(),
                    ))
                    .child(Button::new(
                        "remove",
                        "Remove",
                        ButtonKind::Lit(theme.danger),
                        cx.listener(|this, _, window, cx| this.start(window, cx)),
                    )),
            )
    }
}
