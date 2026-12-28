//! The cards of settings, top to bottom.

use gpui::{App, Context, IntoElement, ParentElement};

use super::SettingsWindow;
use crate::settings::TIMEOUT_MINUTES;
use crate::state::AppState;
use crate::ui::components::{Row, Slider, Switch, card, row_control, section};
use crate::ui::theme::Theme;
use crate::{notifications, sys};

impl SettingsWindow {
    pub(super) fn render_timer(&self, theme: Theme, cx: &App) -> impl IntoElement {
        let settings = self.state.read(cx).settings();

        let auto_timer = self.switch("Auto Timer", !settings.paused, |state, enabled, cx| {
            state.change(|settings| settings.paused = !enabled, cx);
        });

        let state = self.state.clone();
        let timeout = Slider::new(
            "Idle Timeout",
            settings.timeout_minutes,
            TIMEOUT_MINUTES,
            move |minutes, _, cx| {
                state.update(cx, |state, cx| state.set_timeout_minutes(minutes, cx));
            },
        );

        section("Timer", theme).child(card(
            [
                Row::new(
                    "Auto Timer",
                    "Run an action once you've been idle",
                    auto_timer,
                ),
                Row::new(
                    "Idle Timeout",
                    "How long to wait without any input",
                    row_control()
                        .child(timeout)
                        .child(self.timeout_input.clone()),
                ),
                Row::new(
                    "Action on Timeout",
                    "What happens when the timer runs out",
                    row_control().child(self.action_select.clone()),
                ),
            ],
            theme,
        ))
    }

    /// Missing when the system can report none of these conditions.
    pub(super) fn render_hold_off(&self, theme: Theme, cx: &App) -> Option<impl IntoElement> {
        let inhibitors = &self.state.read(cx).settings().inhibitors;

        let fullscreen = sys::SUPPORTS_FULLSCREEN.then(|| {
            let switch = self.switch(
                "Fullscreen App",
                inhibitors.fullscreen,
                |state, enabled, cx| {
                    state.change(|settings| settings.inhibitors.fullscreen = enabled, cx);
                },
            );
            Row::new(
                "Fullscreen App",
                "Games, presentations, fullscreen video",
                switch,
            )
        });
        let wake_locks = sys::SUPPORTS_WAKE_LOCKS.then(|| {
            let switch = self.switch(
                "App Keeping Screen On",
                inhibitors.wake_locks,
                |state, enabled, cx| {
                    state.change(|settings| settings.inhibitors.wake_locks = enabled, cx);
                },
            );
            Row::new(
                "App Keeping Screen On",
                "Video playback, calls, media players",
                switch,
            )
        });

        let rows: Vec<Row> = fullscreen.into_iter().chain(wake_locks).collect();
        (!rows.is_empty()).then(|| section("Hold Off While", theme).child(card(rows, theme)))
    }

    pub(super) fn render_general(&self, theme: Theme, cx: &App) -> impl IntoElement {
        let launch_on_boot = self.switch(
            "Launch on Boot",
            self.state.read(cx).autostart(),
            |state, enabled, cx| {
                if let Err(err) = state.set_autostart(enabled, cx) {
                    log::error!("Failed to change the autostart entry: {err:#}");
                    notifications::failure("Couldn't change the startup setting", cx);
                }
            },
        );

        section("General", theme).child(card(
            [Row::new(
                "Launch on Boot",
                "Start in the tray when you sign in",
                launch_on_boot,
            )],
            theme,
        ))
    }

    /// A switch that writes one boolean of the application state.
    fn switch(
        &self,
        label: &'static str,
        checked: bool,
        set: impl Fn(&mut AppState, bool, &mut Context<AppState>) + 'static,
    ) -> Switch {
        let state = self.state.clone();
        Switch::new(label, checked, move |checked, _, cx| {
            state.update(cx, |state, cx| set(state, checked, cx));
        })
    }
}
