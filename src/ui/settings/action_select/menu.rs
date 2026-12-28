use gpui::{
    Anchor, Context, InteractiveElement, IntoElement, MouseDownEvent, ParentElement, Role,
    StatefulInteractiveElement, Styled, anchored, deferred, div, point, prelude::FluentBuilder, px,
};

use super::ActionSelect;
use crate::action::Action;
use crate::ui::components::{Icon, icon};
use crate::ui::theme::{RADIUS_MD, RADIUS_SM, TextStyles, Theme};

impl ActionSelect {
    pub(super) fn render_menu(
        &self,
        highlighted: usize,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected(cx);

        let options = Action::ALL.iter().enumerate().map(|(index, &action)| {
            div()
                .id(action.label())
                .role(Role::ListBoxOption)
                .aria_label(action.label())
                .aria_selected(action == selected)
                .flex()
                .items_center()
                .justify_between()
                .min_h(px(32.))
                .px(px(8.))
                .py(px(6.))
                .rounded(RADIUS_SM)
                .text_color(theme.text_secondary)
                .when(index == highlighted, |this| {
                    this.bg(theme.state_hover).text_color(theme.text_primary)
                })
                .map(|this| {
                    if action == selected {
                        this.label_lg()
                            .text_color(theme.text_primary)
                            .child(action.label())
                            .child(icon(Icon::Check, px(14.), theme.brand_text))
                    } else {
                        this.body_base().child(action.label())
                    }
                })
                .on_mouse_move(cx.listener(move |this, _, _, cx| {
                    if this.highlighted != Some(index) {
                        this.highlighted = Some(index);
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, _, cx| this.select(action, cx)))
        });

        let trigger = self.trigger_bounds;
        deferred(
            anchored()
                .anchor(Anchor::TopLeft)
                .position(trigger.bottom_left() + point(px(0.), px(6.)))
                .snap_to_window_with_margin(px(8.))
                .child(
                    div()
                        .id("action-menu")
                        .role(Role::ListBox)
                        .occlude()
                        .w(trigger.size.width)
                        .p(px(4.))
                        .border_1()
                        .border_color(theme.border_default)
                        .rounded(RADIUS_MD)
                        .bg(theme.background_elevated)
                        .shadow(theme.shadow_md())
                        .on_mouse_down_out(cx.listener(
                            move |this, event: &MouseDownEvent, _, cx| {
                                // The trigger closes the menu itself; closing here too would reopen it.
                                if !trigger.contains(&event.position) {
                                    this.close(cx);
                                }
                            },
                        ))
                        .children(options),
                ),
        )
    }
}
