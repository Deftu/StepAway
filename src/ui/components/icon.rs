use gpui::{Hsla, Pixels, Styled, Svg, svg};

#[derive(Clone, Copy)]
pub enum Icon {
    Check,
    ChevronDown,
    Download,
    Refresh,
    Minimize,
    Close,
}

impl Icon {
    fn data(self) -> &'static [u8] {
        match self {
            Icon::Check => include_bytes!("../../../assets/icons/check.svg"),
            Icon::ChevronDown => include_bytes!("../../../assets/icons/chevron-down.svg"),
            Icon::Download => include_bytes!("../../../assets/icons/download.svg"),
            Icon::Refresh => include_bytes!("../../../assets/icons/refresh.svg"),
            Icon::Minimize => include_bytes!("../../../assets/icons/minimize.svg"),
            Icon::Close => include_bytes!("../../../assets/icons/close.svg"),
        }
    }
}

pub fn icon(icon: Icon, size: Pixels, color: impl Into<Hsla>) -> Svg {
    svg()
        .data(icon.data())
        .size(size)
        .flex_none()
        .text_color(color.into())
}
