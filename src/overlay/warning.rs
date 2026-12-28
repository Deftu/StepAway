use anyhow::{Result, anyhow};
use gpui::{
    Animation, AnimationExt, App, AppContext, AsyncApp, Bounds, Context, IntoElement,
    ParentElement, Render, Styled, Task, Window, WindowBackgroundAppearance, WindowBounds,
    WindowHandle, WindowKind, WindowOptions, div, ease_in_out, px, size,
};
use raw_window_handle::HasWindowHandle;
use std::time::Duration;

use crate::action::Action;
use crate::identity::APP_ID;
use crate::sys;
use crate::ui::theme::{FONT_SANS, RADIUS_LG, TextStyles, Theme};

const FADE: Duration = Duration::from_millis(300);

/// The countdown shown before an action runs. Clicks pass through to whatever is underneath.
pub struct Warning {
    remaining: u64,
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
                    action,
                    closing: None,
                })
            })
        })
        .await
    }

    pub fn count(&mut self, remaining: u64, action: Action, cx: &mut Context<Self>) {
        self.remaining = remaining;
        self.action = action;
        self.closing = None;
        cx.notify();
    }

    pub fn fade_out(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.closing = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(FADE).await;
            let _ = this.update_in(cx, |_, window, _| window.remove_window());
        }));
        cx.notify();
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
        let title = format!("{} in {}s", self.action.warning_verb(), self.remaining);

        let message = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(4.))
            .px(px(24.))
            .py(px(12.))
            .border_1()
            .border_color(theme.border_default)
            .rounded(RADIUS_LG)
            .bg(theme.background_elevated.opacity(0.92))
            .shadow(theme.shadow_lg())
            .child(div().heading_4().text_color(theme.error_text).child(title))
            .child(
                div()
                    .label_base()
                    .text_color(theme.text_muted)
                    .child("Wiggle mouse to cancel"),
            );

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(FONT_SANS)
            .child(message)
            .with_animation(
                if is_closing { "fade-out" } else { "fade-in" },
                Animation::new(FADE).with_easing(ease_in_out),
                move |this, progress| {
                    this.opacity(if is_closing { 1. - progress } else { progress })
                },
            )
    }
}
