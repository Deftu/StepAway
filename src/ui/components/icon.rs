use gpui::{Hsla, Pixels, Styled, Svg, svg};

macro_rules! icons {
    ($($name:ident => $file:literal,)*) => {
        #[derive(Clone, Copy)]
        pub enum Icon {
            $($name,)*
        }

        impl Icon {
            fn data(self) -> &'static [u8] {
                match self {
                    $(Icon::$name => include_bytes!(concat!("../../../assets/icons/", $file, ".svg")),)*
                }
            }
        }
    };
}

icons! {
    Check => "check",
    ChevronDown => "chevron-down",
    Close => "close",
    DisplayLock => "display-lock",
    DisplayOff => "display-off",
    Lock => "lock",
    Mark => "mark",
    Minimize => "minimize",
    Minus => "minus",
    Moon => "moon",
    Pause => "pause",
    PauseFilled => "pause-filled",
    Plus => "plus",
    Power => "power",
    Sliders => "sliders",
    SlidersFilled => "sliders-filled",
    Timer => "timer",
    TimerFilled => "timer-filled",
}

pub fn icon(icon: Icon, size: Pixels, color: impl Into<Hsla>) -> Svg {
    svg()
        .data(icon.data())
        .size(size)
        .flex_none()
        .text_color(color.into())
}
