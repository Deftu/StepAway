use gpui::{BoxShadow, Hsla, Pixels, px, rgba};

use super::Theme;

/// Color, vertical offset and blur.
pub(super) type Layer = (u32, f32, f32);

impl Theme {
    pub fn shadow_sm(&self) -> Vec<BoxShadow> {
        shadows(&self.shadow_sm)
    }

    pub fn shadow_md(&self) -> Vec<BoxShadow> {
        shadows(&self.shadow_md)
    }

    pub fn shadow_lg(&self) -> Vec<BoxShadow> {
        shadows(&self.shadow_lg)
    }

    /// Only for opaque elements: a shadow is also painted behind the element it belongs to.
    pub fn focus_ring(&self) -> Vec<BoxShadow> {
        ring(self.border_focus, px(2.))
    }
}

fn shadows(layers: &[Layer]) -> Vec<BoxShadow> {
    layers
        .iter()
        .map(|&(color, offset_y, blur)| BoxShadow {
            blur_radius: px(blur),
            ..BoxShadow::new(px(0.), px(offset_y), rgba(color).into())
        })
        .collect()
}

/// A solid outline around an opaque element, which does not take part in layout.
pub fn ring(color: impl Into<Hsla>, width: Pixels) -> Vec<BoxShadow> {
    vec![BoxShadow {
        spread_radius: width,
        ..BoxShadow::new(px(0.), px(0.), color.into())
    }]
}
