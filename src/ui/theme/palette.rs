use gpui::{rgb, rgba};

use super::Theme;

impl Theme {
    pub(super) fn light() -> Self {
        Self {
            background_app: rgb(0xF7F7F8),
            background_sunken: rgb(0xEBEBEF),
            background_surface: rgb(0xFFFFFF),
            background_elevated: rgb(0xFFFFFF),
            text_primary: rgb(0x1C1C1F),
            text_secondary: rgb(0x4D4D52),
            text_muted: rgb(0x68686D),
            brand_solid: rgb(0xC33F3F),
            brand_on_solid: rgb(0xF7F7F8),
            brand_text: rgb(0x9E3131),
            brand_subtle: rgb(0xFCEDED),
            border_subtle: rgb(0xD4D4D9),
            border_default: rgb(0xBDBDC2),
            border_strong: rgb(0x68686D),
            border_focus: rgb(0x9E3131),
            control_bg: rgba(0x1C1C1F0F),
            control_bg_hover: rgba(0x1C1C1F17),
            control_bg_pressed: rgba(0x1C1C1F24),
            control_track: rgb(0xBDBDC2),
            control_thumb: rgb(0xFFFFFF),
            state_hover: rgba(0x1C1C1F0F),
            state_pressed: rgba(0x1C1C1F17),
            error_text: rgb(0xC52929),
            error_solid: rgb(0xC52929),
            error_solid_pressed: rgb(0x9E2121),
            error_on_solid: rgb(0xF7F7F8),
            error_border: rgb(0xFFBAB1),
            selection: rgba(0xC33F3F40),
            shadow_sm: [(0x1010141A, 1., 2.)],
            shadow_md: [(0x1010141F, 4., 12.), (0x10101414, 1., 3.)],
            shadow_lg: [(0x10101429, 12., 32.), (0x10101414, 2., 6.)],
        }
    }

    pub(super) fn dark() -> Self {
        Self {
            background_app: rgb(0x28282B),
            background_sunken: rgb(0x1C1C1F),
            background_surface: rgb(0x363639),
            background_elevated: rgb(0x363639),
            text_primary: rgb(0xF7F7F8),
            text_secondary: rgb(0xBDBDC2),
            text_muted: rgb(0xA0A0A4),
            brand_solid: rgb(0xC33F3F),
            brand_on_solid: rgb(0xF7F7F8),
            brand_text: rgb(0xE7928F),
            brand_subtle: rgba(0xC33F3F29),
            border_subtle: rgb(0x4D4D52),
            border_default: rgb(0x68686D),
            border_strong: rgb(0xA0A0A4),
            border_focus: rgb(0xE7928F),
            control_bg: rgba(0xF7F7F81A),
            control_bg_hover: rgba(0xF7F7F824),
            control_bg_pressed: rgba(0xF7F7F833),
            control_track: rgb(0x4D4D52),
            control_thumb: rgb(0xBDBDC2),
            state_hover: rgba(0xF7F7F814),
            state_pressed: rgba(0xF7F7F81F),
            error_text: rgb(0xFD8F84),
            error_solid: rgb(0xC52929),
            error_solid_pressed: rgb(0x9E2121),
            error_on_solid: rgb(0xF7F7F8),
            error_border: rgba(0xE331315C),
            selection: rgba(0xC33F3F59),
            shadow_sm: [(0x00000066, 1., 2.)],
            shadow_md: [(0x00000052, 4., 12.), (0x00000033, 1., 3.)],
            shadow_lg: [(0x00000066, 12., 32.), (0x00000033, 2., 6.)],
        }
    }
}
