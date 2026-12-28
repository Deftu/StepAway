use gpui::{
    AnimationExt, App, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder,
    px,
};
use std::rc::Rc;

use crate::ui::components::{Focus, focus_ring};
use crate::ui::theme::{
    CONTROL_MD, CONTROL_SM, Materials, RADIUS_CONTROL, RADIUS_INNER, TextStyles, Theme, settle,
};

const INSET: f32 = 3.;

type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A choice between a few options that are all in view.
#[derive(IntoElement)]
pub struct Segmented {
    label: SharedString,
    options: &'static [&'static str],
    selected: usize,
    option_width: f32,
    on_select: SelectHandler,
}

impl Segmented {
    pub fn new(
        label: impl Into<SharedString>,
        options: &'static [&'static str],
        selected: usize,
        option_width: f32,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            options,
            selected,
            option_width,
            on_select: Rc::new(on_select),
        }
    }
}

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let focus = Focus::of(self.label.clone(), window, cx);
        let Self {
            selected,
            option_width,
            on_select,
            ..
        } = self;
        let last = self.options.len() - 1;

        let thumb = div()
            .absolute()
            .top(px(INSET))
            .w(px(option_width))
            .h(CONTROL_SM)
            .rounded(RADIUS_INNER)
            .bg(theme.raised)
            .shadow(theme.shadow_quiet())
            .with_spring("thumb", settle(selected as f32), move |thumb, position| {
                thumb.left(px(INSET + option_width * position))
            });

        let options = self.options.iter().enumerate().map(|(index, &option)| {
            let on_select = on_select.clone();
            div()
                .id(option)
                .role(Role::RadioButton)
                .aria_label(option)
                .aria_selected(index == selected)
                .flex()
                .items_center()
                .justify_center()
                .w(px(option_width))
                .h_full()
                .cursor_pointer()
                .text_color(if index == selected {
                    theme.text_primary
                } else {
                    theme.text_muted
                })
                .child(option)
                .on_click(move |_, window, cx| on_select(&index, window, cx))
        });

        div()
            .id(self.label.clone())
            .role(Role::RadioGroup)
            .aria_label(self.label)
            .track_focus(&focus.handle)
            .relative()
            .flex_none()
            .flex()
            .h(CONTROL_MD)
            .p(px(INSET))
            .rounded(RADIUS_CONTROL)
            .well(&theme)
            .label_sm()
            .on_key_down({
                let on_select = on_select.clone();
                move |event: &KeyDownEvent, window, cx| {
                    let index = match event.keystroke.key.as_str() {
                        "left" | "up" => selected.saturating_sub(1),
                        "right" | "down" => (selected + 1).min(last),
                        _ => return,
                    };
                    cx.stop_propagation();
                    on_select(&index, window, cx);
                }
            })
            .when(focus.visible, |this| {
                this.child(focus_ring(RADIUS_CONTROL, &theme))
            })
            .child(thumb)
            .children(options)
    }
}
