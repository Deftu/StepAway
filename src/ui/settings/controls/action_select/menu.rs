use gpui::{
    Anchor, Animation, AnimationExt, Context, FontWeight, InteractiveElement, IntoElement,
    MouseDownEvent, ParentElement, Role, StatefulInteractiveElement, Styled, anchored, deferred,
    div, point, prelude::FluentBuilder, px,
};
use std::time::Duration;

use super::ActionSelect;
use crate::action::Action;
use crate::ui::action_icon;
use crate::ui::components::{Icon, icon};
use crate::ui::theme::{
    CONTROL_MD, Materials, RADIUS_CONTROL, RADIUS_INNER, TextStyles, Theme, ease,
};

const FADE_IN: Duration = Duration::from_millis(120);

impl ActionSelect {
    pub(super) fn render_menu(
        &self,
        highlighted: usize,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.selected(cx);

        let options = Action::ALL.iter().enumerate().map(|(index, &action)| {
            let is_danger = action == Action::Shutdown;
            let fill = if is_danger {
                theme.danger
            } else {
                theme.accent
            };
            let (text, glyph) = match (index == highlighted, is_danger) {
                (true, _) => (fill.on_solid, fill.on_solid),
                (false, true) => (theme.error_text, theme.error_text),
                (false, false) => (theme.text_primary, theme.text_muted),
            };

            div()
                .id(action.label())
                .role(Role::ListBoxOption)
                .aria_label(action.label())
                .aria_selected(action == selected)
                .flex()
                .items_center()
                .gap(px(10.))
                .h(CONTROL_MD)
                .px(px(10.))
                .rounded(RADIUS_INNER)
                .body_base()
                .font_weight(FontWeight(550.))
                .text_color(text)
                .cursor_pointer()
                .when(index == highlighted, |this| this.bg(fill.solid))
                .child(icon(action_icon(action), px(16.), glyph))
                .child(div().flex_1().child(action.label()))
                .children((action == selected).then(|| icon(Icon::Check, px(14.), glyph)))
                .on_mouse_move(cx.listener(move |this, _, _, cx| {
                    if this.highlighted != Some(index) {
                        this.highlighted = Some(index);
                        cx.notify();
                    }
                }))
                .on_click(cx.listener(move |this, _, _, cx| this.select(action, cx)))
        });

        let trigger = self.trigger_bounds;
        let menu = div()
            .id("action-menu")
            .role(Role::ListBox)
            .occlude()
            .w(trigger.size.width)
            .p(px(6.))
            .rounded(RADIUS_CONTROL)
            .float(&theme)
            .on_mouse_down_out(cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                // The trigger closes the menu itself; closing here too would reopen it.
                if !trigger.contains(&event.position) {
                    this.close(cx);
                }
            }))
            .children(options)
            .with_animation(
                "menu-in",
                Animation::new(FADE_IN).with_easing(ease),
                |menu, progress| menu.opacity(progress),
            );

        deferred(
            anchored()
                // There is more room above the trigger than below it.
                .anchor(Anchor::BottomLeft)
                .position(trigger.origin - point(px(0.), px(6.)))
                .snap_to_window_with_margin(px(8.))
                .child(menu),
        )
    }
}
