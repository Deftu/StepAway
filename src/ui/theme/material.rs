use gpui::{
    AbsoluteLength, Background, BoxShadow, Div, FontWeight, Styled, div, px, relative, rgba,
};

use super::color::{brighten, mix, vertical};
use super::shadows::halo;
use super::{Fill, RADIUS_CARD, RADIUS_CONTROL, Theme};

/// How strongly a lit control glows onto what is behind it.
#[derive(Clone, Copy)]
pub struct Glow(f32);

impl Glow {
    pub const REST: Self = Self(0.5);
    pub const HOVER: Self = Self(0.75);
    pub const PRESSED: Self = Self(0.2);
    pub const SWITCH: Self = Self(0.35);
}

/// Defign surfaces. Every one of them is lit from above.
pub trait Materials: Styled + Sized {
    /// A raised neutral control.
    fn quiet(self, theme: &Theme) -> Self {
        self.bg(vertical(theme.quiet_top, theme.quiet, 1.))
            .shadow(theme.shadow_quiet())
    }

    fn quiet_hovered(self, theme: &Theme) -> Self {
        self.bg(vertical(
            brighten(theme.quiet_top, 1.08),
            brighten(theme.quiet, 1.08),
            1.,
        ))
    }

    /// A filled control. Its [`sheen`] goes in as the first child.
    fn lit(self, fill: &Fill, glow: Glow, theme: &Theme) -> Self {
        self.bg(fill.gradient(1.)).shadow(fill.shadows(glow, theme))
    }

    fn lit_hovered(self, fill: &Fill, theme: &Theme) -> Self {
        self.bg(fill.gradient(1.06))
            .shadow(fill.shadows(Glow::HOVER, theme))
    }

    /// The recess that fields and tracks sit in.
    fn well(self, theme: &Theme) -> Self {
        self.bg(theme.well).shadow(theme.shadow_sink())
    }

    /// A menu, tooltip or toast.
    fn float(self, theme: &Theme) -> Self {
        self.bg(theme.float).shadow(theme.shadow_float())
    }

    /// A card, whose height has to be known because GPUI only takes gradient stops in percent.
    fn card(self, height: f32, theme: &Theme) -> Self {
        self.rounded(RADIUS_CARD)
            .bg(vertical(theme.surface_top, theme.surface, 48. / height))
            .shadow(theme.shadow_lift())
    }

    /// The sheet that holds the content of a window.
    fn page(self, height: f32, theme: &Theme) -> Self {
        self.bg(vertical(theme.page_top, theme.page, 48. / height))
            .shadow(theme.shadow_page())
    }

    fn control_text(self) -> Self {
        self.rounded(RADIUS_CONTROL)
            .text_size(px(13.5))
            .line_height(px(18.))
            .font_weight(FontWeight(650.))
            .whitespace_nowrap()
    }
}

impl<T: Styled> Materials for T {}

impl Fill {
    pub fn gradient(&self, brightness: f32) -> Background {
        vertical(
            brighten(mix(self.top, self.solid, 0.75), brightness),
            brighten(mix(self.solid, self.bottom, 0.5), brightness),
            1.,
        )
    }

    fn shadows(&self, glow: Glow, theme: &Theme) -> Vec<BoxShadow> {
        let Glow(strength) = glow;
        let mut shadows = vec![halo(
            self.glow,
            6. * strength,
            18. * strength,
            -4. * strength,
        )];
        shadows.extend(theme.shadow_lit());
        shadows
    }
}

/// The light on the upper half of a lit control, which needs the radius of that control.
pub fn sheen(radius: impl Into<AbsoluteLength>) -> Div {
    let radius = radius.into();
    div()
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h(relative(0.5))
        .rounded_t(radius)
        .bg(vertical(rgba(0xFFFFFF17), rgba(0xFFFFFF03), 1.))
}
