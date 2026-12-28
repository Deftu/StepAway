use crate::sys;
use crate::ui::components::Icon;

/// The entries of the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Timer,
    HoldOff,
    General,
}

impl Page {
    pub fn all() -> Vec<Page> {
        let mut pages = vec![Page::Timer, Page::General];
        if sys::SUPPORTS_FULLSCREEN || sys::SUPPORTS_WAKE_LOCKS {
            pages.insert(1, Page::HoldOff);
        }
        pages
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::Timer => "Timer",
            Page::HoldOff => "Hold off",
            Page::General => "General",
        }
    }

    pub fn icon(self, selected: bool) -> Icon {
        match (self, selected) {
            (Page::Timer, false) => Icon::Timer,
            (Page::Timer, true) => Icon::TimerFilled,
            (Page::HoldOff, false) => Icon::Pause,
            (Page::HoldOff, true) => Icon::PauseFilled,
            (Page::General, false) => Icon::Sliders,
            (Page::General, true) => Icon::SlidersFilled,
        }
    }
}
