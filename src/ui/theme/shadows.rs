use gpui::{BoxShadow, Rgba, px, rgba};

use super::Theme;

/// The first layer is on top, as in CSS.
type Layers = &'static [Layer];

pub(super) struct Shadows {
    lift: Layers,
    sink: Layers,
    page: Layers,
    quiet: Layers,
    lit: Layers,
    float: Layers,
    thumb: Layers,
}

struct Layer {
    offset_y: f32,
    blur: f32,
    spread: f32,
    color: u32,
    inset: bool,
}

const fn drop(offset_y: f32, blur: f32, spread: f32, color: u32) -> Layer {
    Layer {
        offset_y,
        blur,
        spread,
        color,
        inset: false,
    }
}

const fn inset(offset_y: f32, blur: f32, spread: f32, color: u32) -> Layer {
    Layer {
        inset: true,
        ..drop(offset_y, blur, spread, color)
    }
}

pub(super) static LIGHT: Shadows = Shadows {
    lift: &[
        inset(-10., 18., -14., 0x0000000D),
        drop(0., 1., 0., 0x00000033),
        drop(1., 2., 0., 0x0000001A),
        drop(8., 18., -8., 0x00000024),
    ],
    sink: &[
        inset(1., 3., 0., 0x00000024),
        inset(1., 1., 0., 0x00000014),
        drop(1., 0., 0., 0xFFFFFFCC),
    ],
    page: &[
        inset(1., 0., 0., 0xFFFFFF99),
        drop(0., 1., 0., 0x00000026),
        drop(1., 2., 0., 0x00000014),
        drop(12., 30., -12., 0x00000033),
    ],
    quiet: &[
        drop(0., 1., 0., 0x00000040),
        drop(1., 2., 0., 0x0000001F),
        drop(6., 12., -6., 0x00000026),
    ],
    lit: &[
        inset(1., 0., 0., 0xFFFFFF47),
        inset(-1., 0., 0., 0x00000033),
        drop(1., 2., 0., 0x00000040),
    ],
    float: &[inset(0., 0., 1., 0x0F0B0B14), drop(8., 16., 0., 0x0000001F)],
    thumb: &[
        drop(0., 1., 0., 0x00000040),
        drop(1., 2., 0., 0x00000033),
        drop(3., 6., -2., 0x00000026),
    ],
};

pub(super) static DARK: Shadows = Shadows {
    lift: &[
        inset(1., 0., 0., 0xFFFFFF0D),
        inset(-10., 18., -14., 0x0000003D),
        drop(1., 2., 0., 0x00000040),
        drop(8., 18., -8., 0x00000059),
    ],
    sink: &[
        inset(2., 4., 0., 0x00000059),
        inset(1., 1., 0., 0x00000040),
        drop(1., 0., 0., 0xFFFFFF0A),
    ],
    page: &[
        inset(1., 0., 0., 0xFFFFFF0D),
        drop(2., 4., 0., 0x0000002E),
        drop(12., 30., -12., 0x0000006B),
    ],
    quiet: &[
        inset(1., 0., 0., 0xFFFFFF14),
        drop(1., 2., 0., 0x0000004D),
        drop(6., 12., -6., 0x00000059),
    ],
    lit: &[
        inset(1., 0., 0., 0xFFFFFF47),
        inset(-1., 0., 0., 0x00000033),
        drop(1., 2., 0., 0x00000066),
    ],
    float: &[inset(0., 0., 1., 0xFFFFFF12), drop(8., 16., 0., 0x0000007A)],
    thumb: &[drop(1., 2., 0., 0x00000066), drop(3., 6., -2., 0x00000059)],
};

impl Theme {
    pub fn shadow_lift(&self) -> Vec<BoxShadow> {
        build(self.shadows.lift)
    }

    pub fn shadow_sink(&self) -> Vec<BoxShadow> {
        build(self.shadows.sink)
    }

    pub fn shadow_page(&self) -> Vec<BoxShadow> {
        build(self.shadows.page)
    }

    pub fn shadow_quiet(&self) -> Vec<BoxShadow> {
        build(self.shadows.quiet)
    }

    pub fn shadow_lit(&self) -> Vec<BoxShadow> {
        build(self.shadows.lit)
    }

    pub fn shadow_float(&self) -> Vec<BoxShadow> {
        build(self.shadows.float)
    }

    pub fn shadow_thumb(&self) -> Vec<BoxShadow> {
        build(self.shadows.thumb)
    }
}

/// GPUI paints later shadows over earlier ones, the opposite of CSS.
fn build(layers: Layers) -> Vec<BoxShadow> {
    layers
        .iter()
        .rev()
        .map(|layer| {
            let shadow = halo(rgba(layer.color), layer.offset_y, layer.blur, layer.spread);
            BoxShadow {
                inset: layer.inset,
                ..shadow
            }
        })
        .collect()
}

/// One drop shadow in CSS units.
pub(super) fn halo(color: Rgba, offset_y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        // GPUI takes the standard deviation of the blur, which is half of a CSS blur radius.
        blur_radius: px(blur / 2.),
        spread_radius: px(spread),
        ..BoxShadow::new(px(0.), px(offset_y), color.into())
    }
}
