//! What every window is made of: the frame, the title bar and the sheet that holds the content.

mod brand;
mod title_bar;

use gpui::{
    App, Bounds, Div, FocusHandle, InteractiveElement, IntoElement, ParentElement, SharedString,
    Styled, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, div,
    linear_color_stop, linear_gradient, point, px, size,
};

use super::theme::{FONT, Materials, RADIUS_PAGE, TextStyles, Theme};
use crate::actions::{FocusNext, FocusPrevious};

pub use brand::brand;
pub use title_bar::title_bar;

const WIDTH: f32 = 780.;
const HEIGHT: f32 = 430.;
/// The strip of frame around the sheet.
const FRAME: f32 = 6.;

pub fn window_options(title: &'static str, cx: &App) -> WindowOptions {
    let size = size(px(WIDTH), px(HEIGHT));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        window_min_size: Some(size),
        is_resizable: false,
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(16.), px(13.))),
        }),
        app_owns_titlebar_drag: true,
        window_decorations: Some(WindowDecorations::Client),
        ..Default::default()
    }
}

/// The root of a window. `focus` belongs to the window itself, so that Tab has a place to start.
pub fn frame(focus: &FocusHandle, theme: &Theme) -> Div {
    let brand_glow = linear_gradient(
        135.,
        linear_color_stop(theme.brand_glow, 0.),
        linear_color_stop(theme.brand_glow.opacity(0.), 0.4),
    );

    div()
        .track_focus(focus)
        .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
        .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .bg(theme.frame)
        .font_family(FONT)
        .body_base()
        .text_color(theme.text_primary)
        .child(div().absolute().top_0().left_0().size_full().bg(brand_glow))
}

/// Puts the sheet to the right of `side`, which is painted over it.
pub fn body(side: impl IntoElement, sheet: Div) -> Div {
    div()
        .relative()
        .flex()
        .flex_row_reverse()
        .flex_1()
        .min_h_0()
        .pr(px(FRAME))
        .pb(px(FRAME))
        .child(sheet)
        .child(side)
}

/// The raised page that holds the content.
pub fn sheet(theme: &Theme) -> Div {
    let height = HEIGHT - f32::from(title_bar::HEIGHT) - FRAME;
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .rounded(RADIUS_PAGE)
        .page(height, theme)
}

/// Lays out a page inside the sheet, below its heading.
pub fn page(title: impl Into<SharedString>, theme: &Theme) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(20.))
        .child(
            div()
                .heading_2()
                .text_color(theme.text_primary)
                .child(title.into()),
        )
}
