use anyhow::Result;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
use x11rb::rust_connection::RustConnection;
use zbus::blocking;

pub const SUPPORTS_FULLSCREEN: bool = true;
pub const SUPPORTS_WAKE_LOCKS: bool = true;

/// Only sees X11 windows (including XWayland); native Wayland windows are not exposed to other clients.
pub fn fullscreen_app_active() -> bool {
    x11_active_window_fullscreen().unwrap_or(false)
}

fn x11_active_window_fullscreen() -> Result<bool> {
    let (conn, screen_num) = RustConnection::connect(None)?;
    let root = conn.setup().roots[screen_num].root;

    let active_atom = conn
        .intern_atom(false, b"_NET_ACTIVE_WINDOW")?
        .reply()?
        .atom;
    let state_atom = conn.intern_atom(false, b"_NET_WM_STATE")?.reply()?.atom;
    let fullscreen_atom = conn
        .intern_atom(false, b"_NET_WM_STATE_FULLSCREEN")?
        .reply()?
        .atom;

    let active = conn
        .get_property(false, root, active_atom, AtomEnum::WINDOW, 0, 1)?
        .reply()?;
    let Some(window) = active.value32().and_then(|mut v| v.next()) else {
        return Ok(false);
    };

    if window == 0 {
        return Ok(false);
    }

    let state = conn
        .get_property(false, window, state_atom, AtomEnum::ATOM, 0, 32)?
        .reply()?;
    Ok(state
        .value32()
        .is_some_and(|mut atoms| atoms.any(|atom| atom == fullscreen_atom)))
}

/// Checks the inhibitor registries that browsers and media players use to keep the screen on.
pub fn display_wake_lock_active() -> bool {
    gnome_idle_inhibited().unwrap_or(false)
        || freedesktop_power_inhibited().unwrap_or(false)
        || logind_idle_inhibited().unwrap_or(false)
}

fn gnome_idle_inhibited() -> zbus::Result<bool> {
    const INHIBIT_IDLE: u32 = 8;

    let conn = blocking::Connection::session()?;
    let reply = conn.call_method(
        Some("org.gnome.SessionManager"),
        "/org/gnome/SessionManager",
        Some("org.gnome.SessionManager"),
        "IsInhibited",
        &(INHIBIT_IDLE,),
    )?;

    reply.body().deserialize()
}

fn freedesktop_power_inhibited() -> zbus::Result<bool> {
    let conn = blocking::Connection::session()?;
    let reply = conn.call_method(
        Some("org.freedesktop.PowerManagement"),
        "/org/freedesktop/PowerManagement/Inhibit",
        Some("org.freedesktop.PowerManagement.Inhibit"),
        "HasInhibit",
        &(),
    )?;

    reply.body().deserialize()
}

fn logind_idle_inhibited() -> zbus::Result<bool> {
    let conn = blocking::Connection::system()?;
    let reply = conn.call_method(
        Some("org.freedesktop.login1"),
        "/org/freedesktop/login1",
        Some("org.freedesktop.login1.Manager"),
        "ListInhibitors",
        &(),
    )?;

    // (what, who, why, mode, uid, pid); `what` is a colon-separated list such as "idle:sleep".
    let inhibitors: Vec<(String, String, String, String, u32, u32)> = reply.body().deserialize()?;
    Ok(inhibitors
        .iter()
        .any(|(what, _, _, mode, _, _)| mode == "block" && what.split(':').any(|w| w == "idle")))
}
