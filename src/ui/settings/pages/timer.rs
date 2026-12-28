use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window,
    div, px,
};

use crate::settings::{Settings, TIMEOUT_MINUTES};
use crate::state::AppState;
use crate::ui::components::{Row, Slider, card};
use crate::ui::settings::controls::{ActionSelect, QuickActions, TimeoutInput, state_switch};
use crate::ui::theme::{TextStyles, Theme};

pub struct TimerPage {
    state: Entity<AppState>,
    timeout_input: Entity<TimeoutInput>,
    action_select: Entity<ActionSelect>,
    quick_actions: Entity<QuickActions>,
    _subscription: Subscription,
}

impl TimerPage {
    pub fn new(state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            timeout_input: cx.new(|cx| TimeoutInput::new(state.clone(), window, cx)),
            action_select: cx.new(|cx| ActionSelect::new(state.clone(), window, cx)),
            quick_actions: cx.new(|_| QuickActions::default()),
            _subscription: cx.observe(&state, |_, _, cx| cx.notify()),
            state,
        }
    }
}

impl Render for TimerPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let settings = self.state.read(cx).settings();

        let auto_timer = state_switch(
            "Auto timer",
            !settings.paused,
            &self.state,
            |state, enabled, cx| state.change(|settings| settings.paused = !enabled, cx),
        );

        let state = self.state.clone();
        let timeout = Slider::new(
            "Time until it runs",
            settings.timeout_minutes,
            TIMEOUT_MINUTES,
            move |minutes, _, cx| {
                state.update(cx, |state, cx| state.set_timeout_minutes(minutes, cx));
            },
        );
        let timeout = div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(16.))
            .w(px(320.))
            .child(timeout)
            .child(self.timeout_input.clone());

        let rows = vec![
            Row::new("Auto timer", summary(settings), auto_timer),
            Row::new("Time away", "Any input starts it over.", timeout),
            Row::new(
                "When time runs out",
                "You get a warning first.",
                self.action_select.clone(),
            ),
        ];

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(card(rows, &theme))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(28.))
                            .px(px(4.))
                            .label_sm()
                            .text_color(theme.text_muted)
                            .child("Do it now"),
                    )
                    .child(self.quick_actions.clone()),
            )
    }
}

fn summary(settings: &Settings) -> String {
    if settings.paused {
        return "Off. Nothing happens while you're away.".into();
    }

    let minutes = settings.timeout_minutes;
    let unit = if minutes == 1 { "minute" } else { "minutes" };
    format!("{} after {minutes} {unit} away.", settings.action.effect())
}
