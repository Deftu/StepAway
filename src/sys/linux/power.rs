use anyhow::{Result, bail};
use std::env;

use crate::sys::unix::run;

pub fn sleep_displays() -> Result<()> {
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

    run_first_available(&commands)
}

pub fn lock() -> Result<()> {
    run_first_available(&[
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
    ])
}

pub fn suspend() -> Result<()> {
    run_first_available(&[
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
    ])
}

pub fn shutdown() -> Result<()> {
    run_first_available(&[
        // Standard systemd
        &["systemctl", "poweroff"],
        // elogind
        &["loginctl", "poweroff"],
        // Classic POSIX (Might require root/sudo depending on the distro's polkit rules)
        &["shutdown", "-h", "now"],
    ])
}

/// Tries each command in turn, since no single one works on every desktop.
fn run_first_available(commands: &[&[&str]]) -> Result<()> {
    for command in commands {
        let Some((program, args)) = command.split_first() else {
            continue;
        };
        match run(program, args) {
            Ok(()) => return Ok(()),
            Err(err) => log::debug!("{err:#}"),
        }
    }

    bail!("none of the supported commands worked on this desktop")
}

fn is_wayland() -> bool {
    env::var_os("WAYLAND_DISPLAY").is_some()
        || env::var("XDG_SESSION_TYPE").is_ok_and(|session| session == "wayland")
}
