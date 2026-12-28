use anyhow::{Result, anyhow};
use gpui::{
    Animation, AnimationExt, App, AppContext, AsyncApp, Bounds, Context, IntoElement,
    ParentElement, Render, SharedString, Styled, Task, Window, WindowBackgroundAppearance,
    WindowBounds, WindowHandle, WindowKind, WindowOptions, div, px, size,
};
use raw_window_handle::HasWindowHandle;
use std::time::Duration;

use crate::action::Action;
use crate::identity::APP_ID;
use crate::sys;
use crate::ui::action_icon;
use crate::ui::components::{progress, tile};
use crate::ui::theme::{BASE, FONT, Materials, RADIUS_CARD, TextStyles, Theme, ease};

const SECOND: Duration = Duration::from_secs(1);

/// The countdown shown before an action runs. Clicks pass through to whatever is underneath.
pub struct Warning {
    remaining: u64,
    /// What the countdown started from.
    total: u64,
    action: Action,
    /// Closes the window once the fade out has played.
    closing: Option<Task<()>>,
}

impl Warning {
    pub async fn open(
        remaining: u64,
        action: Action,
        cx: &mut AsyncApp,
    ) -> Result<WindowHandle<Self>> {
        let mut last_error = anyhow!("there is no window kind to try");
        for kind in cx.update(|cx| sys::overlay_window_kinds(cx)) {
            match Self::open_as(kind, remaining, action, cx).await {
                Ok(window) => return Ok(window),
                Err(err) => {
                    log::debug!("Could not open this kind of overlay: {err:#}");
                    last_error = err;
                }
            }
        }
        Err(last_error)
    }

    async fn open_as(
        kind: WindowKind,
        remaining: u64,
        action: Action,
        cx: &mut AsyncApp,
    ) -> Result<WindowHandle<Self>> {
        cx.update(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(400.), px(160.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: None,
                focus: false,
                kind,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                window_background: WindowBackgroundAppearance::Transparent,
                app_id: Some(APP_ID.into()),
                ..Default::default()
            };

            cx.open_window(options, move |window, cx| {
                pass_clicks_through(window);
                cx.new(|_| Self {
                    remaining,
                    total: remaining,
                    action,
                    closing: None,
                })
            })
        })
        .await
    }

    pub fn count(&mut self, remaining: u64, action: Action, cx: &mut Context<Self>) {
        self.total = self.total.max(remaining);
        self.remaining = remaining;
        self.action = action;
        self.closing = None;
        cx.notify();
    }

    pub fn fade_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.closing = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(BASE).await;
            let _ = this.update_in(cx, |_, window, _| window.remove_window());
        }));
        cx.notify();
    }

    fn title(&self) -> String {
        let unit = if self.remaining == 1 {
            "second"
        } else {
            "seconds"
        };
        let verb = self.action.warning_verb();
        format!("{verb} in {} {unit}", self.remaining)
    }

    /// Empties at an even pace, although the seconds only arrive one at a time.
    fn render_countdown(&self, theme: Theme) -> impl IntoElement + use<> {
        let total = self.total as f32;
        let remaining = self.remaining as f32;
        div().w_full().with_animation(
            SharedString::from(format!("countdown-{}", self.remaining)),
            Animation::new(SECOND),
            move |this, elapsed| {
                this.child(progress((remaining - elapsed) / total, px(4.), &theme))
            },
        )
    }
}

fn pass_clicks_through(window: &mut Window) {
    window.set_input_region(Some(&[]));
    match window.window_handle() {
        Ok(handle) => sys::make_click_through(handle.as_raw()),
        Err(err) => log::warn!("Failed to make the overlay click-through: {err}"),
    }
}

impl Render for Warning {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let is_closing = self.closing.is_some();
        let fill = match self.action {
            Action::Shutdown => theme.danger,
            _ => theme.accent,
        };

        let toast = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(320.))
            .p(px(14.))
            .rounded(RADIUS_CARD)
            .float(&theme)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(tile(action_icon(self.action), px(40.), &fill, &theme))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .heading_4()
                                    .tabular()
                                    .text_color(theme.text_primary)
                                    .child(self.title()),
                            )
                            .child(
                                div()
                                    .body_sm()
                                    .text_color(theme.text_secondary)
                                    .child("Move your mouse to stay."),
                            ),
                    ),
            )
            .child(self.render_countdown(theme));

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(FONT)
            .child(toast)
            .with_animation(
                if is_closing { "fade-out" } else { "fade-in" },
                Animation::new(BASE).with_easing(ease),
                move |this, progress| {
                    this.opacity(if is_closing { 1. - progress } else { progress })
                },
            )
    }
}
