use gpui::{Background, Interpolate, Rgba, linear_color_stop, linear_gradient};

/// The share of `from` that `color-mix(in srgb, from share, to)` keeps.
pub fn mix(from: Rgba, to: Rgba, share: f32) -> Rgba {
    Rgba::interpolate(to, from, share)
}

pub fn brighten(color: Rgba, factor: f32) -> Rgba {
    Rgba {
        r: (color.r * factor).min(1.),
        g: (color.g * factor).min(1.),
        b: (color.b * factor).min(1.),
        a: color.a,
    }
}

/// Runs from `top` to `bottom` over the first `share` of the height.
pub fn vertical(top: Rgba, bottom: Rgba, share: f32) -> Background {
    linear_gradient(
        180.,
        linear_color_stop(top, 0.),
        linear_color_stop(bottom, share),
    )
}
