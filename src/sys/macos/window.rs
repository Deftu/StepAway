use gpui::{App, KeyBinding, Menu, MenuItem, WindowKind};
use objc2_app_kit::{NSView, NSWorkspace};
use raw_window_handle::RawWindowHandle;

use crate::actions::Quit;
use crate::identity::APP_NAME;
use crate::sys::WindowControls;

pub const WINDOW_CONTROLS: WindowControls = WindowControls::System;
pub const SYSTEM_DRAGS_TITLE_BAR: bool = false;

pub fn prefers_reduced_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

/// The menu bar needs an app menu, which is also where people look for Quit.
pub fn install_app_menu(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
    cx.set_menus([Menu::new(APP_NAME).items([MenuItem::action(format!("Quit {APP_NAME}"), Quit)])]);
}

pub fn overlay_window_kinds(_: &App) -> Vec<WindowKind> {
    vec![WindowKind::PopUp]
}

pub fn make_click_through(window: RawWindowHandle) {
    let RawWindowHandle::AppKit(handle) = window else {
        return;
    };

    // SAFETY: the handle borrows the window's live content view, and this runs on the main thread.
    let view = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
    if let Some(window) = view.window() {
        window.setIgnoresMouseEvents(true);
    }
}
