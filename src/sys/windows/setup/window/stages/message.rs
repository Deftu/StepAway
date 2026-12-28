use gpui::{Context, Div, ParentElement, SharedString, Styled, div, px};
use std::path::Path;

use super::{SetupWindow, Stage};
use crate::sys::platform::setup::launch_installed;
use crate::ui::components::{Button, ButtonKind};
use crate::ui::theme::{TextStyles, Theme};

impl SetupWindow {
    pub(super) fn render_installed(
        &self,
        location: &Path,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        let location = location.to_path_buf();
        let open = Button::new(
            "open",
            "Open Step Away",
            ButtonKind::Lit(theme.accent),
            cx.listener(
                move |this, _, window, cx| match launch_installed(&location, &[]) {
                    Ok(()) => window.remove_window(),
                    Err(err) => {
                        log::error!("{err:#}");
                        this.stage = Stage::Failed {
                            title: "Couldn't open Step Away".into(),
                            message: err.to_string().into(),
                            can_retry: false,
                        };
                        cx.notify();
                    }
                },
            ),
        );

        message(
            "Step Away is ready",
            "It stays in your tray, next to the clock. Click the moon to change its settings.",
            [close(), open],
            theme,
        )
    }

    pub(super) fn render_removed(&self, theme: &Theme) -> Div {
        let text = if self.keeps_settings {
            "Your settings are still here in case you come back."
        } else {
            "Its settings and logs are gone too."
        };
        message("Step Away is removed", text, [close()], theme)
    }

    pub(super) fn render_failure(
        &self,
        title: SharedString,
        text: SharedString,
        can_retry: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> Div {
        if !can_retry {
            return message(title, text, [close()], theme);
        }

        let back = Button::new(
            "back",
            "Back",
            ButtonKind::Quiet,
            cx.listener(|this, _, _, cx| {
                this.stage = Stage::first(this.request.mode);
                cx.notify();
            }),
        );
        let retry = Button::new(
            "retry",
            "Try again",
            ButtonKind::Lit(theme.accent),
            cx.listener(|this, _, window, cx| this.start(window, cx)),
        );
        message(title, text, [back, retry], theme)
    }
}

fn close() -> Button {
    Button::new("close", "Close", ButtonKind::Quiet, |_, window, _| {
        window.remove_window();
    })
}

fn message(
    title: impl Into<SharedString>,
    text: impl Into<SharedString>,
    buttons: impl IntoIterator<Item = Button>,
    theme: &Theme,
) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(8.))
        .px(px(48.))
        .pb(px(34.))
        .child(
            div()
                .heading_2()
                .text_color(theme.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .body_base()
                .text_color(theme.text_secondary)
                .child(text.into()),
        )
        .child(div().flex().gap(px(8.)).pt(px(12.)).children(buttons))
}
