use gpui::{App, BoxShadow, Div, FocusHandle, Pixels, SharedString, Styled, Window, div, px};

use crate::ui::theme::Theme;

const RING_WIDTH: Pixels = px(1.5);
const RING_GAP: Pixels = px(2.);

/// Keyboard focus of a control that is built anew on every render.
pub struct Focus {
    pub handle: FocusHandle,
    /// Clicking a control focuses it too, but only the keyboard shows it.
    pub visible: bool,
}

impl Focus {
    pub fn of(id: impl Into<SharedString>, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state(id.into(), cx, |_, cx| cx.focus_handle().tab_stop(true));
        let handle = state.read(cx).clone();
        Self {
            visible: handle.is_focused(window) && window.last_input_was_keyboard(),
            handle,
        }
    }
}

/// Surrounds the element it is a child of, which has to be positioned.
pub fn focus_ring(radius: Pixels, theme: &Theme) -> Div {
    let outset = RING_WIDTH + RING_GAP;
    div()
        .absolute()
        .top(-outset)
        .left(-outset)
        .right(-outset)
        .bottom(-outset)
        .border(RING_WIDTH)
        .border_color(theme.accent_ring)
        .rounded(radius + outset)
}

/// The soft light around a focused control, for the end of its list of shadows.
pub fn focus_glow(theme: &Theme) -> BoxShadow {
    BoxShadow {
        blur_radius: px(6.),
        spread_radius: px(2.),
        ..BoxShadow::new(px(0.), px(0.), theme.accent.glow.opacity(0.5).into())
    }
}
