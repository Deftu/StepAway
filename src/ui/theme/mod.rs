//! The subset of Defign v2 tokens this app uses.

mod palette;
mod shadows;
mod text;

use gpui::{Pixels, Rgba, Window, WindowAppearance, px};

pub use shadows::ring;
pub use text::TextStyles;

use shadows::Layer;

pub const FONT_SANS: &str = "Inter";
pub const FONT_DISPLAY: &str = "Outfit";

pub const RADIUS_SM: Pixels = px(4.);
pub const RADIUS_MD: Pixels = px(6.);
pub const RADIUS_LG: Pixels = px(10.);

pub const CONTROL_SM: Pixels = px(28.);
pub const CONTROL_MD: Pixels = px(36.);
pub const CONTROL_LG: Pixels = px(44.);

#[derive(Clone, Copy)]
pub struct Theme {
    pub background_app: Rgba,
    pub background_sunken: Rgba,
    pub background_surface: Rgba,
    pub background_elevated: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub brand_solid: Rgba,
    pub brand_on_solid: Rgba,
    pub brand_text: Rgba,
    pub brand_subtle: Rgba,
    pub border_subtle: Rgba,
    pub border_default: Rgba,
    pub border_strong: Rgba,
    pub border_focus: Rgba,
    pub control_bg: Rgba,
    pub control_bg_hover: Rgba,
    pub control_bg_pressed: Rgba,
    pub control_track: Rgba,
    pub control_thumb: Rgba,
    pub state_hover: Rgba,
    pub state_pressed: Rgba,
    pub error_text: Rgba,
    pub error_solid: Rgba,
    pub error_solid_pressed: Rgba,
    pub error_on_solid: Rgba,
    pub error_border: Rgba,
    pub selection: Rgba,
    shadow_sm: [Layer; 1],
    shadow_md: [Layer; 2],
    shadow_lg: [Layer; 2],
}

impl Theme {
    pub fn of(window: &Window) -> Self {
        match window.appearance() {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
        }
    }
}
