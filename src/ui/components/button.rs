use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::{Focus, focus_ring};
use crate::ui::theme::{CONTROL_MD, Fill, Glow, Materials, RADIUS_CONTROL, Theme, sheen};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
pub enum ButtonKind {
    Quiet,
    /// The one thing a view most wants to offer.
    Lit(Fill),
}

#[derive(IntoElement)]
pub struct Button {
    id: SharedString,
    label: SharedString,
    kind: ButtonKind,
    enabled: bool,
    on_click: ClickHandler,
}

impl Button {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        kind: ButtonKind,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            enabled: true,
            on_click: Box::new(on_click),
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);
        let focus = Focus::of(self.id.clone(), window, cx);

        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .track_focus(&focus.handle)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(CONTROL_MD)
            .px(px(16.))
            .control_text()
            .map(|this| match self.kind {
                ButtonKind::Quiet => this.quiet(&theme).text_color(theme.text_primary),
                ButtonKind::Lit(fill) => this
                    .lit(&fill, Glow::REST, &theme)
                    .text_color(fill.on_solid)
                    .child(sheen(RADIUS_CONTROL)),
            })
            .map(|this| {
                if !self.enabled {
                    return this.opacity(0.5);
                }
                this.cursor_pointer()
                    .hover(|style| match self.kind {
                        ButtonKind::Quiet => style.quiet_hovered(&theme),
                        ButtonKind::Lit(fill) => style.lit_hovered(&fill, &theme),
                    })
                    .active(|style| match self.kind {
                        ButtonKind::Quiet => style.top(px(1.)),
                        ButtonKind::Lit(fill) => {
                            style.top(px(1.)).lit(&fill, Glow::PRESSED, &theme)
                        }
                    })
                    .on_click(self.on_click)
            })
            .when(focus.visible, |this| {
                this.child(focus_ring(RADIUS_CONTROL, &theme))
            })
            .child(self.label)
    }
}
