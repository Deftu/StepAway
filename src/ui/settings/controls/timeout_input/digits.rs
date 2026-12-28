use gpui::{
    Animation, AnimationExt, FontWeight, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::FluentBuilder, px,
};
use std::time::Duration;

use super::draft::Draft;
use crate::ui::theme::{TextStyles, Theme};

/// The number being typed, with its caret or selection.
pub fn digits(draft: &Draft, focused: bool, theme: &Theme) -> impl IntoElement + use<> {
    let (before, after) = draft.digits.split_at(draft.caret);
    let caret = (focused && !draft.all_selected).then(|| {
        div()
            .w(px(1.))
            .h(px(16.))
            .bg(theme.text_primary)
            .with_animation(
                // A new ID per position restarts the blink, so the caret stays visible while typing.
                SharedString::from(format!("caret-{}-{}", draft.digits, draft.caret)),
                Animation::new(Duration::from_secs(1))
                    .repeat()
                    .with_steps(2),
                |caret, progress| caret.opacity(if progress < 0.5 { 1. } else { 0. }),
            )
    });

    div()
        .flex()
        .items_center()
        .label_lg()
        .font_weight(FontWeight(650.))
        .tabular()
        .text_color(theme.text_primary)
        .child(
            div()
                .flex()
                .items_center()
                .when(focused && draft.all_selected, |this| {
                    this.bg(theme.selection)
                })
                .child(before.to_owned())
                .children(caret)
                .child(after.to_owned()),
        )
}
