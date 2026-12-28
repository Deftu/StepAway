use gpui::{App, WindowKind};
use raw_window_handle::RawWindowHandle;
use std::io;
use windows_sys::Win32::{
    Foundation::{HWND, POINT, RECT, TRUE},
    Graphics::Gdi::ClientToScreen,
    UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GWL_STYLE, GetClientRect, GetWindowLongPtrW, SPI_GETCLIENTAREAANIMATION,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos,
        SystemParametersInfoW, WS_CAPTION, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
        WS_POPUP,
    },
};

use super::check;
use crate::sys::WindowControls;

pub const WINDOW_CONTROLS: WindowControls = WindowControls::Caption;

/// Windows drags through the hit test of GPUI's drag area.
pub const SYSTEM_DRAGS_TITLE_BAR: bool = true;

/// The "Animation effects" setting of Windows.
pub fn prefers_reduced_motion() -> bool {
    let mut animates = TRUE;
    // SAFETY: this action writes one BOOL, which outlives the call.
    let read = unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animates).cast(), 0)
    };
    read != 0 && animates == 0
}

pub fn install_app_menu(_: &mut App) {}

pub fn overlay_window_kinds(_: &App) -> Vec<WindowKind> {
    vec![WindowKind::PopUp]
}

pub fn style_overlay(window: RawWindowHandle) {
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
    if let Err(err) = remove_frame(hwnd) {
        log::warn!("Could not remove the frame of the overlay: {err}");
    }
}

/// GPUI gives pop-ups a caption, and Windows draws a line along the top of every window with one.
fn remove_frame(hwnd: HWND) -> io::Result<()> {
    let mut client = RECT::default();
    let mut origin = POINT::default();
    // SAFETY: the caller passes a live window of this thread, and the pointers outlive the calls.
    unsafe {
        check(GetClientRect(hwnd, &mut client))?;
        check(ClientToScreen(hwnd, &mut origin))?;

        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let frameless = style & !(WS_CAPTION as isize) | WS_POPUP as isize;
        SetWindowLongPtrW(hwnd, GWL_STYLE, frameless);
        // The content fills a window without a frame, so this keeps the content where it is.
        check(SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            origin.x,
            origin.y,
            client.right,
            client.bottom,
            SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOZORDER,
        ))
    }
}
