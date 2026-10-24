use std::env;
use std::process::Command;

pub const SUPPORTS_FULLSCREEN: bool = true;
pub const SUPPORTS_WAKE_LOCKS: bool = true;

fn execute_first_available(commands: &[&[&str]]) -> Result<(), String> {
    for cmd_parts in commands {
        if let Some((executable, args)) = cmd_parts.split_first() {
            match Command::new(executable).args(args).status() {
                Ok(status) if status.success() => {
                    return Ok(());
                }
                _ => {
                    // Either it doesn't exist or it failed because the daemon isn't running.
                    // We just swallow the error and try the next one in the array.
                    continue;
                }
            }
        }
    }

    Err("No compatible power management backend found in current environment".into())
}

fn is_wayland() -> bool {
    env::var_os("WAYLAND_DISPLAY").is_some()
        || env::var("XDG_SESSION_TYPE").is_ok_and(|v| v == "wayland")
}

pub fn sleep_displays() {
    let mut commands: Vec<&[&str]> = vec![
        // KDE Plasma (X11 and Wayland)
        &["kscreen-doctor", "--dpms", "off"],
        // GNOME / Mutter (X11 and Wayland)
        &[
            "busctl",
            "--user",
            "set-property",
            "org.gnome.Mutter.DisplayConfig",
            "/org/gnome/Mutter/DisplayConfig",
            "org.gnome.Mutter.DisplayConfig",
            "PowerSaveMode",
            "i",
            "1",
        ],
        // niri
        &["niri", "msg", "action", "power-off-monitors"],
    ];

    // Under Wayland, xset only reaches XWayland and reports success without turning anything off.
    if !is_wayland() {
        commands.push(&["xset", "dpms", "force", "off"]);
    }

    let _ = execute_first_available(&commands);
}

pub fn lock() {
    let _ = execute_first_available(&[
        // systemd / elogind session lock
        &["loginctl", "lock-session"],
        // Cross-desktop standard (requires xdg-utils)
        &["xdg-screensaver", "lock"],
        // GNOME specific
        &["gnome-screensaver-command", "-l"],
        // KDE specific
        &[
            "qdbus",
            "org.freedesktop.ScreenSaver",
            "/ScreenSaver",
            "Lock",
        ],
        // Barebones X11 window managers (i3, sway, dwm)
        &["slock"],
        &["i3lock"],
    ]);
}

pub fn suspend() {
    let _ = execute_first_available(&[
        // Standard systemd
        &["systemctl", "suspend"],
        // elogind
        &["loginctl", "suspend"],
        // XFCE / generic DBus fallback
        &[
            "dbus-send",
            "--system",
            "--print-reply",
            "--dest=org.freedesktop.login1",
            "/org/freedesktop/login1",
            "org.freedesktop.login1.Manager.Suspend",
            "boolean:true",
        ],
    ]);
}

pub fn shutdown() {
    let _ = execute_first_available(&[
        // Standard systemd
        &["systemctl", "poweroff"],
        // elogind
        &["loginctl", "poweroff"],
        // Classic POSIX (Might require root/sudo depending on the distro's polkit rules)
        &["shutdown", "-h", "now"],
    ]);
}

/// Only sees X11 windows (including XWayland); native Wayland windows are not exposed to other clients.
pub fn fullscreen_app_active() -> bool {
    x11_active_window_fullscreen().unwrap_or(false)
}

fn x11_active_window_fullscreen() -> Result<bool, Box<dyn std::error::Error>> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
    use x11rb::rust_connection::RustConnection;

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

    let conn = zbus::blocking::Connection::session()?;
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
    let conn = zbus::blocking::Connection::session()?;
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
    let conn = zbus::blocking::Connection::system()?;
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
