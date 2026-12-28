use gpui::{
    App, ClickEvent, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
    transparent_black,
};

use crate::ui::theme::{CONTROL_LG, RADIUS_MD, TextStyles, Theme};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonKind {
    Neutral,
    /// Outlined until hovered.
    Danger,
    /// A danger button waiting for its second click.
    DangerSolid,
}

/// A large action button that fills the space its parent gives it.
#[derive(IntoElement)]
pub struct ActionButton {
    id: &'static str,
    label: SharedString,
    kind: ButtonKind,
    on_click: ClickHandler,
}

impl ActionButton {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        kind: ButtonKind,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            kind,
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for ActionButton {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let theme = Theme::of(window);

        div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .focusable()
            .tab_stop(true)
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .h(CONTROL_LG)
            .border_1()
            .border_color(transparent_black())
            .rounded(RADIUS_MD)
            .label_lg()
            .whitespace_nowrap()
            .cursor_pointer()
            .focus_visible(|style| style.border_2().border_color(theme.border_focus))
            .map(|this| match self.kind {
                ButtonKind::Neutral => this
                    .bg(theme.control_bg)
                    .text_color(theme.text_primary)
                    .hover(|style| style.bg(theme.control_bg_hover))
                    .active(|style| style.bg(theme.control_bg_pressed)),
                ButtonKind::Danger => this
                    .border_color(theme.error_border)
                    .text_color(theme.error_text)
                    .hover(|style| {
                        style
                            .bg(theme.error_solid)
                            .border_color(theme.error_solid)
                            .text_color(theme.error_on_solid)
                    })
                    .active(|style| style.bg(theme.error_solid_pressed)),
                ButtonKind::DangerSolid => this
                    .bg(theme.error_solid)
                    .text_color(theme.error_on_solid)
                    .active(|style| style.bg(theme.error_solid_pressed)),
            })
            .on_click(self.on_click)
            .px(px(8.))
            .child(self.label)
    }
}
