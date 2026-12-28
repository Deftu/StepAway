use gpui::{Rgba, rgb, rgba};

use super::shadows::{DARK, LIGHT};
use super::{Fill, Theme};

impl Theme {
    pub(super) fn light() -> Self {
        let surface = rgb(0xF4F1F0);

        Self {
            frame: rgb(0xE1DDDC),
            page: rgb(0xEEEAEA),
            page_top: rgb(0xF4F1F0),
            surface,
            surface_top: rgb(0xFAF8F7),
            float: rgb(0xFAF8F7),
            well: surface.blend(rgba(0x0F0B0B12)),
            text_primary: rgb(0x1B1616),
            text_secondary: rgb(0x3A3433),
            text_muted: rgb(0x5F5756),
            accent: accent(rgba(0xC33F3F99)),
            accent_ring: rgb(0xC33F3F),
            danger: danger(),
            brand_glow: rgba(0xC33F3F0F),
            quiet: rgb(0xEEEAEA),
            quiet_top: rgb(0xFAF8F7),
            raised: rgb(0xFAF8F7),
            thumb: rgb(0xFAF8F7),
            thumb_shade: rgb(0xE7E4E3),
            border_subtle: rgba(0x0F0B0B0F),
            state_hover: rgba(0x0F0B0B0A),
            state_pressed: rgba(0x0F0B0B12),
            error_text: rgb(0x6A1500),
            selection: rgba(0xC33F3F40),
            shadows: &LIGHT,
        }
    }

    pub(super) fn dark() -> Self {
        let surface = rgb(0x211C1B);

        Self {
            frame: rgb(0x0F0B0B),
            page: rgb(0x1B1616),
            page_top: rgb(0x211C1B),
            surface,
            surface_top: rgb(0x272221),
            float: rgb(0x0F0B0B),
            well: surface.blend(rgba(0x0F0B0B73)),
            text_primary: rgb(0xF4F1F0),
            text_secondary: rgb(0xCDC7C6),
            text_muted: rgb(0x928B89),
            accent: accent(rgba(0xC33F3FD9)),
            accent_ring: rgb(0xE16561),
            danger: danger(),
            brand_glow: rgba(0xC33F3F12),
            quiet: rgb(0x2C2726),
            quiet_top: rgb(0x302B2A),
            raised: rgb(0x3A3433),
            thumb: rgb(0xFFFFFF),
            thumb_shade: rgb(0xEEEAEA),
            border_subtle: rgba(0xFFFFFF0F),
            state_hover: rgba(0xF4F1F00A),
            state_pressed: rgba(0x0F0B0B26),
            error_text: rgb(0xFFB8A2),
            selection: rgba(0xC33F3F59),
            shadows: &DARK,
        }
    }
}

fn accent(glow: Rgba) -> Fill {
    Fill {
        solid: rgb(0xC33F3F),
        top: rgb(0xE16561),
        bottom: rgb(0xA62A2D),
        on_solid: rgb(0xFFFFFF),
        glow,
    }
}

fn danger() -> Fill {
    Fill {
        solid: rgb(0xA82B00),
        top: rgb(0xF55726),
        bottom: rgb(0x881F00),
        on_solid: rgb(0xFFFFFF),
        glow: rgba(0xA82B00B3),
    }
}
