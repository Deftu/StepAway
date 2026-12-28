use gpui::{Context, IntoElement, ParentElement, Render, Styled, Task, Window, div, px};
use std::time::Duration;

use crate::action::Action;
use crate::power;
use crate::ui::action_icon;
use crate::ui::components::ActionTile;

const SHUTDOWN_CONFIRM: Duration = Duration::from_secs(3);

/// Buttons that run an action right away. Shutting down takes a second click.
#[derive(Default)]
pub struct QuickActions {
    /// Set while the shutdown button waits for its second click.
    shutdown_confirmation: Option<Task<()>>,
}

impl QuickActions {
    fn on_shutdown_click(&mut self, cx: &mut Context<Self>) {
        if self.shutdown_confirmation.take().is_some() {
            power::run(Action::Shutdown, cx);
        } else {
            self.shutdown_confirmation = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SHUTDOWN_CONFIRM).await;
                let _ = this.update(cx, |this, cx| {
                    this.shutdown_confirmation = None;
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }
}

impl Render for QuickActions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tile = |label: &'static str, action| {
            ActionTile::new(label, action_icon(action), label, move |_, _, cx| {
                power::run(action, cx);
            })
        };
        let armed = self.shutdown_confirmation.is_some();

        div()
            .flex()
            .gap(px(8.))
            .child(tile("Sleep displays", Action::Sleep))
            .child(tile("Lock", Action::Lock))
            .child(tile("Lock and sleep", Action::LockAndSleep))
            .child(tile("Suspend", Action::Suspend))
            .child(
                ActionTile::new(
                    "shutdown",
                    action_icon(Action::Shutdown),
                    if armed { "Click again" } else { "Shut down" },
                    cx.listener(|this, _, _, cx| this.on_shutdown_click(cx)),
                )
                .danger(armed),
            )
    }
}
