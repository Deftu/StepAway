use gpui::{Context, Entity, IntoElement, ParentElement, Render, Subscription, Window, div};

use crate::notifications;
use crate::state::AppState;
use crate::ui::components::{Button, ButtonKind, Row, card};
use crate::ui::settings::controls::state_switch;
use crate::ui::theme::Theme;
use crate::updater::Updater;

pub struct GeneralPage {
    state: Entity<AppState>,
    updater: Entity<Updater>,
    _subscriptions: [Subscription; 2],
}

impl GeneralPage {
    pub fn new(state: Entity<AppState>, updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
        Self {
            _subscriptions: [
                cx.observe(&state, |_, _, cx| cx.notify()),
                cx.observe(&updater, |_, _, cx| cx.notify()),
            ],
            state,
            updater,
        }
    }

    fn update_button(&self, cx: &mut Context<Self>) -> Option<Button> {
        let status = self.updater.read(cx).status();

        status.next_step().map(|label| {
            Button::new(
                "update",
                label,
                ButtonKind::Quiet,
                cx.listener(|this, _, _, cx| {
                    this.updater.update(cx, |updater, cx| updater.advance(cx));
                }),
            )
            .enabled(!status.is_busy())
        })
    }
}

impl Render for GeneralPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);

        let launch_on_boot = state_switch(
            "Start with your computer",
            self.state.read(cx).autostart(),
            &self.state,
            |state, enabled, cx| {
                if let Err(err) = state.set_autostart(enabled, cx) {
                    log::error!("Failed to change the autostart entry: {err:#}");
                    notifications::failure("Couldn't change the startup setting", cx);
                }
            },
        );
        let update_status = self.updater.read(cx).status().description();

        card(
            vec![
                Row::new(
                    "Start with your computer",
                    "Opens in the tray when you sign in.",
                    launch_on_boot,
                ),
                Row::new(
                    "Updates",
                    update_status,
                    div().children(self.update_button(cx)),
                ),
            ],
            &theme,
        )
    }
}
