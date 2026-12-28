# Step Away

A small tray app that puts your computer to sleep, locks it or shuts it down after you walk away. Built with Rust and GPUI.

Step Away watches how long it has been since you last touched the mouse or keyboard. When the time you set runs out, it shows a short warning and then runs the action you picked. Moving the mouse during the warning cancels it.

It can also wait while an app is keeping the screen on, so it won't lock you out halfway through a film. On Windows and Linux, any fullscreen app can hold it off too.

---

[![Discord Badge](https://raw.githubusercontent.com/intergrav/devins-badges/v2/assets/cozy/social/discord-singular_64h.png)](https://s.deftu.dev/discord)
[![Ko-Fi Badge](https://raw.githubusercontent.com/intergrav/devins-badges/v2/assets/cozy/donate/kofi-singular_64h.png)](https://s.deftu.dev/kofi)

---

## Installation

### Download Release

You can download the latest pre-compiled installer for your operating system from the [Releases page](../../releases/latest).

On Windows, get the file that ends in `-setup.exe`. It installs Step Away just for you unless you pick everyone, so you don't need an administrator. To install it without a window, run it with `/S`, and add `/R` to start the app afterwards. The `.msi` is there for managed computers. It has no window of its own, and updating from inside the app moves that copy over to the setup file. Windows asks for permission when that happens.

### Files

| | Settings (`settings.json`) | Logs (`logs/`) |
| --- | --- | --- |
| Windows | `%APPDATA%\dev.deftu.step-away` | `%LOCALAPPDATA%\dev.deftu.step-away` |
| macOS | `~/Library/Application Support/dev.deftu.step-away` | `~/Library/Application Support/dev.deftu.step-away` |
| Linux | `~/.local/share/dev.deftu.step-away` | `~/.local/share/dev.deftu.step-away` |

## Building

You need Rust 1.101 or newer. On Ubuntu, install these packages first:

```sh
sudo apt-get install libfontconfig-dev libwayland-dev libx11-xcb-dev libxkbcommon-x11-dev
```

Then start the app:

```sh
cargo run
```

Debug builds keep their own settings and are named "Step Away (Debug)", so they can run next to an installed copy.

To make installers, install [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) and pass the formats for your system: `nsis,wix` on Windows, `app,dmg` on macOS, `appimage,deb` on Linux.

```sh
cargo install cargo-packager --version 0.11.8 --locked
cargo build --release
cargo packager --release --formats nsis,wix
```

On Windows, the setup file only unpacks `step-away.exe` and runs it with `--setup`, so the installer is part of the app. `step-away.exe --uninstall` removes it again.

---

[![BisectHosting](https://www.bisecthosting.com/partners/custom-banners/8fb6621b-811a-473b-9087-c8c42b50e74c.png)](https://s.deftu.dev/bisect)

---

**This project is licensed under [LGPL-3.0][lgpl]**\
**&copy; 2026 Deftu**

[lgpl]: https://www.gnu.org/licenses/lgpl-3.0.en.html
