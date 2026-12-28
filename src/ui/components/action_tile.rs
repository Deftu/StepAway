use gpui::{
    App, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::{Focus, Icon, focus_ring, icon};
use crate::ui::theme::{Glow, Materials, RADIUS_CONTROL, TextStyles, Theme, sheen};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A large button with an icon over its label, which takes an equal share of its row.
#[derive(IntoElement)]
pub struct ActionTile {
    id: SharedString,
    icon: Icon,
    label: SharedString,
    danger: bool,
    armed: bool,
    on_click: ClickHandler,
}

impl ActionTile {
    pub fn new(
        id: impl Into<SharedString>,
        icon: Icon,
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            danger: false,
            armed: false,
            on_click: Box::new(on_click),
        }
    }

    /// Marks an action that loses work. It is `armed` while it waits for its second click.
    pub fn danger(mut self, armed: bool) -> Self {
        self.danger = true;
        self.armed = armed;
        self
    }
}

impl RenderOnce for ActionTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let focus = Focus::of(self.id.clone(), window, cx);
        let armed = self.armed;
        let (icon_color, label_color) = if armed {
            (theme.danger.on_solid, theme.danger.on_solid)
        } else if self.danger {
            (theme.error_text, theme.error_text)
        } else {
            (theme.text_secondary, theme.text_primary)
        };

        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .track_focus(&focus.handle)
            .relative()
            .flex_1()
            // Equal shares only work out when the labels do not widen their tiles.
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(px(72.))
            .rounded(RADIUS_CONTROL)
            .label_sm()
            .font_weight(FontWeight(650.))
            .text_color(label_color)
            .whitespace_nowrap()
            .cursor_pointer()
            .map(|this| {
                if armed {
                    this.lit(&theme.danger, Glow::REST, &theme)
                        .child(sheen(RADIUS_CONTROL))
                        .hover(|style| style.lit_hovered(&theme.danger, &theme))
                } else {
                    this.quiet(&theme)
                        .hover(|style| style.quiet_hovered(&theme))
                }
            })
            .active(|style| style.top(px(1.)))
            .on_click(self.on_click)
            .when(focus.visible, |this| {
                this.child(focus_ring(RADIUS_CONTROL, &theme))
            })
            .child(icon(self.icon, px(20.), icon_color))
            .child(self.label)
    }
}
