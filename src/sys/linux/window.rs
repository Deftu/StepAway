use anyhow::Result;
use gpui::{
    App, WindowKind,
    layer_shell::{KeyboardInteractivity, LayerShellOptions},
};
use raw_window_handle::RawWindowHandle;
use x11rb::protocol::shape::{ConnectionExt, SK, SO};
use x11rb::protocol::xproto::ClipOrdering;
use x11rb::rust_connection::RustConnection;

use crate::identity::APP_ID;
use crate::sys::WindowControls;

pub const WINDOW_CONTROLS: WindowControls = WindowControls::Round;
pub const SYSTEM_DRAGS_TITLE_BAR: bool = false;

/// There is no setting that every desktop shares.
pub fn prefers_reduced_motion() -> bool {
    false
}

pub fn install_app_menu(_: &mut App) {}

/// Wayland only lets layer shell surfaces sit above other windows. GNOME does not have them, so a
/// regular popup comes second.
pub fn overlay_window_kinds(cx: &App) -> Vec<WindowKind> {
    let mut kinds = vec![WindowKind::PopUp];
    if cx.compositor_name() == "Wayland" {
        let layer_shell = WindowKind::LayerShell(LayerShellOptions {
            namespace: APP_ID.into(),
            keyboard_interactivity: KeyboardInteractivity::None,
            ..Default::default()
        });
        kinds.insert(0, layer_shell);
    }
    kinds
}

/// Wayland surfaces are handled by GPUI's input region, so this only covers X11.
pub fn make_click_through(window: RawWindowHandle) {
    let window = match window {
        RawWindowHandle::Xcb(window) => window.window.get(),
        RawWindowHandle::Xlib(window) => window.window as u32,
        _ => return,
    };

    if let Err(err) = clear_x11_input_shape(window) {
        log::warn!("Failed to make the window click-through: {err:#}");
    }
}

fn clear_x11_input_shape(window: u32) -> Result<()> {
    let (conn, _) = RustConnection::connect(None)?;
    conn.shape_rectangles(
        SO::SET,
        SK::INPUT,
        ClipOrdering::UNSORTED,
        window,
        0,
        0,
        &[],
    )?
    .check()?;
    Ok(())
}
