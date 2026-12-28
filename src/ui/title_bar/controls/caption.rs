use gpui::{
    ClickEvent, Div, Font, FontFallbacks, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, WindowControlArea, div, font, prelude::FluentBuilder, px,
    rgb, transparent_black, white,
};

use super::Control;
use crate::ui::theme::Theme;

/// Windows 11 caption buttons: full title bar height, flush to the corner, glyphs from the system
/// icon font.
pub fn caption(theme: Theme) -> Div {
    let icon_font = Font {
        fallbacks: Some(FontFallbacks::from_fonts(vec!["Segoe MDL2 Assets".into()])),
        ..font("Segoe Fluent Icons")
    };

    div()
        .flex()
        .h_full()
        .font(icon_font)
        .text_size(px(10.))
        .line_height(px(10.))
        .child(button(Control::Minimize, theme))
        .child(button(Control::Close, theme))
}

fn button(control: Control, theme: Theme) -> impl IntoElement {
    let (area, glyph) = match control {
        Control::Minimize => (WindowControlArea::Min, "\u{e921}"),
        Control::Close => (WindowControlArea::Close, "\u{e8bb}"),
    };

    control
        .button()
        .window_control_area(area)
        .w(px(46.))
        .h_full()
        .text_color(theme.text_primary)
        .border_2()
        .border_color(transparent_black())
        .focus_visible(|style| style.border_color(theme.border_focus))
        .map(|this| match control {
            Control::Minimize => this
                .hover(|style| style.bg(theme.state_hover))
                .active(|style| style.bg(theme.state_pressed)),
            Control::Close => this
                .hover(|style| style.bg(rgb(0xc42b1c)).text_color(white()))
                .active(|style| style.bg(rgb(0xb22a1b)).text_color(white())),
        })
        // The system handles mouse clicks through the control area.
        .on_click(move |event, window, _| {
            if matches!(event, ClickEvent::Keyboard(_)) {
                control.run(window);
            }
        })
        .child(glyph)
}
