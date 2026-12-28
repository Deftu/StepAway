use gpui::{App, WindowKind};
use raw_window_handle::RawWindowHandle;
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TRANSPARENT,
    },
};

use crate::sys::WindowControls;

pub const WINDOW_CONTROLS: WindowControls = WindowControls::Caption;

/// Windows drags through the hit test of GPUI's drag area.
pub const SYSTEM_DRAGS_TITLE_BAR: bool = true;

pub fn install_app_menu(_: &mut App) {}

pub fn overlay_window_kinds(_: &App) -> Vec<WindowKind> {
    vec![WindowKind::PopUp]
}

pub fn make_click_through(window: RawWindowHandle) {
    let RawWindowHandle::Win32(window) = window else {
        return;
    };

    let hwnd = window.hwnd.get() as HWND;
    // Windows only passes clicks through to other processes when the window is also layered.
    let click_through = (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) as isize;
    // SAFETY: the handle comes from a live window on this thread, and only style bits change.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | click_through);
    }
}
