mod controls;
mod update_button;

use gpui::{
    AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Render, Styled, Window, WindowControlArea, div, prelude::FluentBuilder, px,
};

use super::theme::{FONT_DISPLAY, Theme};
use crate::sys::{self, WindowControls};
use crate::updater::Updater;
use update_button::UpdateButton;

/// Stands in for the system title bar: the window controls, the name and the update button.
pub struct TitleBar {
    update_button: Entity<UpdateButton>,
}

impl TitleBar {
    pub fn new(updater: Entity<Updater>, cx: &mut Context<Self>) -> Self {
        Self {
            update_button: cx.new(|cx| UpdateButton::new(updater, cx)),
        }
    }
}

impl Render for TitleBar {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);

        // Controls drawn by the system take up the left end, which moves the button to the right.
        let update_button = self.update_button.clone();
        let sides = match sys::WINDOW_CONTROLS {
            WindowControls::System => [
                div(),
                div().flex().items_center().pr(px(8.)).child(update_button),
            ],
            WindowControls::Caption => [
                div().flex().items_center().pl(px(8.)).child(update_button),
                controls::caption(theme),
            ],
            WindowControls::Round => [
                div().flex().items_center().pl(px(8.)).child(update_button),
                controls::round(theme),
            ],
        };

        // Centered on the window rather than between the sides, which differ in width.
        let title = div()
            .absolute()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .font_family(FONT_DISPLAY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(16.))
            .line_height(px(24.))
            .child("Step Away");

        div()
            .relative()
            .flex_none()
            .flex()
            .items_stretch()
            .justify_between()
            .h(px(40.))
            .bg(theme.background_sunken)
            .window_control_area(WindowControlArea::Drag)
            .when(!sys::SYSTEM_DRAGS_TITLE_BAR, |this| {
                this.on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            })
            .child(title)
            .children(sides)
    }
}
