use gpui::{
    Animation, AnimationExt, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Subscription, Transformation, Window, div,
    ease_in_out, percentage, prelude::FluentBuilder, px, transparent_black,
};
use std::time::Duration;

use crate::ui::components::{Icon, TOOLTIP_DELAY, icon, tooltip};
use crate::ui::theme::{CONTROL_SM, TextStyles, Theme};
use crate::updater::Updater;

const SPIN: Duration = Duration::from_millis(1200);

/// Shows the version. Clicking it checks for updates, or installs the one that was found.
pub struct UpdateButton {
    updater: Entity<Updater>,
    _subscription: Subscription,
}

impl UpdateButton {
    pub fn new(updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
        Self {
            _subscription: cx.observe(&updater, |_, _, cx| cx.notify()),
            updater,
        }
    }
}

impl Render for UpdateButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let status = self.updater.read(cx).status();
        let has_update = status.has_update();
        let is_busy = status.is_busy();

        let (glyph, color) = if has_update {
            (Icon::Download, theme.brand_text)
        } else {
            (Icon::Refresh, theme.text_muted)
        };
        let glyph = icon(glyph, px(12.), color);

        div()
            .id("update")
            .role(Role::Button)
            .aria_label(status.description())
            .focusable()
            .tab_stop(true)
            .occlude()
            .flex()
            .items_center()
            .gap(px(6.))
            .h(CONTROL_SM)
            .px(px(8.))
            .border_2()
            .border_color(transparent_black())
            .rounded_full()
            .label_base()
            .text_color(color)
            .cursor_pointer()
            .focus_visible(|style| style.border_color(theme.border_focus))
            .map(|this| {
                if has_update {
                    this.bg(theme.brand_subtle)
                } else {
                    this.hover(|style| style.bg(theme.state_hover).text_color(theme.text_primary))
                        .active(|style| style.bg(theme.state_pressed))
                }
            })
            .tooltip(tooltip(status.description()))
            .tooltip_show_delay(TOOLTIP_DELAY)
            .map(|this| {
                if is_busy {
                    this.child(glyph.with_animation(
                        "spin",
                        Animation::new(SPIN).repeat().with_easing(ease_in_out),
                        |glyph, turn| {
                            glyph.with_transformation(Transformation::rotate(percentage(turn)))
                        },
                    ))
                } else {
                    this.child(glyph)
                }
            })
            .child(status.label())
            .on_click(cx.listener(|this, _, _, cx| {
                this.updater.update(cx, |updater, cx| updater.advance(cx));
            }))
    }
}
