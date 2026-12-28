use gpui::{Div, ParentElement, Pixels, Styled, div};

use super::{Icon, icon};
use crate::ui::theme::{Fill, Glow, Materials, Theme, sheen};

/// A lit square that carries an icon.
pub fn tile(glyph: Icon, size: Pixels, fill: &Fill, theme: &Theme) -> Div {
    let radius = size * 0.25;
    div()
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(size)
        .rounded(radius)
        .lit(fill, Glow::REST, theme)
        .child(sheen(radius))
        .child(icon(glyph, size * 0.55, fill.on_solid))
}
