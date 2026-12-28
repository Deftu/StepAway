use gpui::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px,
};

use crate::state::AppState;
use crate::sys;
use crate::ui::components::{Row, card};
use crate::ui::settings::controls::state_switch;
use crate::ui::theme::{TextStyles, Theme};

/// The conditions that keep the timer from running out.
pub struct HoldOffPage {
    state: Entity<AppState>,
    _subscription: Subscription,
}

impl HoldOffPage {
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        Self {
            _subscription: cx.observe(&state, |_, _, cx| cx.notify()),
            state,
        }
    }
}

impl Render for HoldOffPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let inhibitors = &self.state.read(cx).settings().inhibitors;

        let fullscreen = sys::SUPPORTS_FULLSCREEN.then(|| {
            Row::new(
                "An app is fullscreen",
                "Games, slideshows, fullscreen video.",
                state_switch(
                    "An app is fullscreen",
                    inhibitors.fullscreen,
                    &self.state,
                    |state, enabled, cx| {
                        state.change(|settings| settings.inhibitors.fullscreen = enabled, cx);
                    },
                ),
            )
        });
        let wake_locks = sys::SUPPORTS_WAKE_LOCKS.then(|| {
            Row::new(
                "An app keeps the screen on",
                "Video players and calls do this.",
                state_switch(
                    "An app keeps the screen on",
                    inhibitors.wake_locks,
                    &self.state,
                    |state, enabled, cx| {
                        state.change(|settings| settings.inhibitors.wake_locks = enabled, cx);
                    },
                ),
            )
        });

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .body_base()
                    .text_color(theme.text_secondary)
                    .child("Time away doesn't count while:"),
            )
            .child(card(
                fullscreen.into_iter().chain(wake_locks).collect(),
                &theme,
            ))
    }
}
