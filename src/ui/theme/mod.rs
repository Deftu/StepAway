//! The subset of Defign v4 tokens this app uses.

mod color;
mod material;
mod motion;
mod palette;
mod shadows;
mod text;

use gpui::{Pixels, Rgba, Window, WindowAppearance, px};

pub use color::vertical;
pub use material::{Glow, Materials, sheen};
pub use motion::{BASE, STRETCH, STRETCH_TRAIL, ease, settle, snappy};
pub use text::TextStyles;

use shadows::Shadows;

pub const FONT: &str = "Figtree";

pub const RADIUS_INNER: Pixels = px(7.);
pub const RADIUS_CONTROL: Pixels = px(10.);
pub const RADIUS_PAGE: Pixels = px(12.);
pub const RADIUS_CARD: Pixels = px(14.);

pub const CONTROL_SM: Pixels = px(28.);
pub const CONTROL_MD: Pixels = px(34.);

#[derive(Clone, Copy)]
pub struct Theme {
    pub frame: Rgba,
    pub page: Rgba,
    pub page_top: Rgba,
    pub surface: Rgba,
    pub surface_top: Rgba,
    pub float: Rgba,
    /// Flattened onto the surface, because GPUI also paints a shadow behind the element itself.
    pub well: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub accent: Fill,
    pub accent_ring: Rgba,
    pub danger: Fill,
    pub brand_glow: Rgba,
    pub quiet: Rgba,
    pub quiet_top: Rgba,
    #[allow(
        dead_code,
        reason = "only the Windows setup window has segmented controls"
    )]
    pub raised: Rgba,
    pub thumb: Rgba,
    pub thumb_shade: Rgba,
    pub border_subtle: Rgba,
    pub state_hover: Rgba,
    pub state_pressed: Rgba,
    pub error_text: Rgba,
    pub selection: Rgba,
    shadows: &'static Shadows,
}

/// The colors of a lit control.
#[derive(Clone, Copy)]
pub struct Fill {
    pub solid: Rgba,
    pub top: Rgba,
    pub bottom: Rgba,
    pub on_solid: Rgba,
    pub glow: Rgba,
}

impl Theme {
    pub fn of(window: &Window) -> Self {
        match window.appearance() {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
        }
    }
}
