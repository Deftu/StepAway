use gpui::{App, Div, Entity, ParentElement, Styled, div, px};

use crate::ui::components::{Button, ButtonKind, progress};
use crate::ui::theme::{TextStyles, Theme};
use crate::updater::{Status, Updater};

/// The foot of the sidebar, which is empty unless there is an update.
pub fn render(updater: &Entity<Updater>, theme: &Theme, cx: &App) -> Option<Div> {
    let foot = div()
        .absolute()
        .left(px(12.))
        .right(px(12.))
        .bottom(px(14.))
        .flex()
        .flex_col();

    match updater.read(cx).status() {
        Status::Available(update) | Status::InstallFailed(update) => {
            let updater = updater.clone();
            Some(foot.child(Button::new(
                "sidebar-update",
                format!("Update to {}", update.version),
                ButtonKind::Lit(theme.accent),
                move |_, _, cx| updater.update(cx, |updater, cx| updater.advance(cx)),
            )))
        }
        Status::Downloading(percent) => Some(
            foot.gap(px(8.))
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .label_sm()
                        .text_color(theme.text_secondary)
                        .child("Updating")
                        .children(percent.map(|percent| {
                            div()
                                .tabular()
                                .text_color(theme.text_muted)
                                .child(format!("{percent}%"))
                        })),
                )
                .child(progress(
                    f32::from(percent.unwrap_or(0)) / 100.,
                    px(4.),
                    theme,
                )),
        ),
        _ => None,
    }
}
