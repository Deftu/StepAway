mod controls;

use gpui::{
    Div, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Styled,
    WindowControlArea, div, prelude::FluentBuilder, px,
};

use crate::sys::{self, WindowControls};
use crate::ui::theme::Theme;

pub const HEIGHT: Pixels = px(40.);

/// Stands in for the system title bar: the name and the window controls. `closable` is false while
/// closing the window would do harm, which leaves the controls out.
pub fn title_bar(brand: Option<Div>, closable: bool, theme: &Theme) -> impl IntoElement + use<> {
    let (has_room, controls) = match sys::WINDOW_CONTROLS {
        // The system draws its controls where the name would go.
        WindowControls::System => (false, None),
        WindowControls::Caption => (true, Some(controls::caption(*theme))),
        WindowControls::Round => (true, Some(controls::round(*theme))),
    };

    drag_area()
        .relative()
        .flex_none()
        .flex()
        .items_stretch()
        .h(HEIGHT)
        .children(brand.filter(|_| has_room))
        .child(div().flex_1())
        .children(controls.filter(|_| closable))
}

/// Moves the window when it is dragged.
pub fn drag_area() -> Div {
    div()
        .window_control_area(WindowControlArea::Drag)
        .when(!sys::SYSTEM_DRAGS_TITLE_BAR, |this| {
            this.on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
        })
}
