use gpui::{Context, IntoElement, ParentElement, Render, Styled, Task, Window, div, px};
use std::time::Duration;

use crate::action::Action;
use crate::power;
use crate::ui::components::{ActionButton, ButtonKind};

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
        let button = |id, label: &'static str, action| {
            ActionButton::new(id, label, ButtonKind::Neutral, move |_, _, cx| {
                power::run(action, cx);
            })
        };
        let (shutdown_label, shutdown_kind) = if self.shutdown_confirmation.is_some() {
            ("Click to confirm", ButtonKind::DangerSolid)
        } else {
            ("Shutdown", ButtonKind::Danger)
        };

        div()
            .flex()
            .gap(px(8.))
            .child(button("sleep", "Sleep Displays", Action::Sleep))
            .child(button("lock", "Lock", Action::Lock))
            .child(button(
                "lock-and-sleep",
                "Lock & Sleep",
                Action::LockAndSleep,
            ))
            .child(button("suspend", "Suspend", Action::Suspend))
            .child(ActionButton::new(
                "shutdown",
                shutdown_label,
                shutdown_kind,
                cx.listener(|this, _, _, cx| this.on_shutdown_click(cx)),
            ))
    }
}
