use gpui::{AnimationExt, Div, ParentElement, Styled, div, px};

use super::SetupWindow;
use crate::sys::platform::setup::{Mode, Progress};
use crate::ui::components::progress as progress_bar;
use crate::ui::theme::{TextStyles, Theme, settle};

impl SetupWindow {
    pub(super) fn render_progress(&self, progress: Option<Progress>, theme: &Theme) -> Div {
        let title = match self.request.mode {
            Mode::Install => self.change().working_title(),
            Mode::Uninstall => "Removing Step Away",
        };
        let (label, fraction) = progress.map_or(("Getting ready", 0.), |progress| {
            (progress.step.label(), progress.fraction)
        });

        let bar = {
            let theme = *theme;
            div()
                .w_full()
                .with_spring("bar", settle(fraction), move |bar, fraction| {
                    bar.child(progress_bar(fraction, px(8.), &theme))
                })
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(16.))
            .px(px(48.))
            .pb(px(34.))
            .child(
                div()
                    .heading_2()
                    .text_color(theme.text_primary)
                    .child(title),
            )
            .child(bar)
            .child(
                div()
                    .body_base()
                    .text_color(theme.text_secondary)
                    .child(label),
            )
    }
}
