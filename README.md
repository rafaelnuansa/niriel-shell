<p align="center"><img src="assets/niriel.svg" width="112" alt="Niriel logo"></p>

<h1 align="center">Niriel</h1>

**Niri Shell with Rust by Rafael**: a complete desktop shell for the niri compositor, written in Rust (bar, launcher, notifications and control center, dock, volume and brightness popups, login theme and a settings app).

A pure-niri desktop on CachyOS/Arch, with the shell written in Rust:

| Program | What it is |
|---|---|
| **rsbar** | Top bar (GTK4 + gtk4-layer-shell, system tray). Styles: glass, solid, floating, minimal. Dark/light, accent, Nerd Font or Material Symbols icons |
| **rslauncher** | Command-palette launcher |
| **rsnotify** | Notification daemon (replaces mako) and control center: `rsnotify toggle` or `Super+N`. Popups can sit in any corner |
| **rsdock** | Dock: pinned apps, running windows, magnify on hover, bottom/left/right |
| **nirisettings** ("Niriel") | GTK4/libadwaita settings app for all of the above, plus niri itself |
| `wbpanel`, `displaymode` | Python popups (Wi-Fi, volume, battery, **resources** with quit-app, power), the **wallpaper bottom sheet** (`Super+Shift+W`) and the Win+P display switcher, themed from the same settings |
| `niri-idle` | Starts swayidle from the times saved in settings (locks with hyprlock, styled like the login screen) |
| `battery-limit` | Re-applies the charge limit chosen in Power at login |
| `sddm/niri-rust` | Login theme that follows your scheme, accent and wallpaper (installed from Lock & screensaver) |

Everything shares `~/.config/nirisettings/settings.json` (scheme, accent, bar style, dock, idle times), so one change in the settings app reaches every surface, GTK apps and the terminals (kitty, alacritty) included.

Settings pages: Overview (dashboard), Appearance, Layout, Glass, Wallpaper, Mouse & keyboard, Displays (macOS-style scaling, drag to arrange), Sound, Power, Network, Bluetooth, Notifications, Dock, Top bar, App launcher, Fonts, Behavior, Startup apps, Shortcuts, Date & language, Icons & cursor, Lock & screensaver, System, Niriel settings, About.

Everything **saves as you change it** (no Apply/Cancel). Every setting has a small reset arrow that appears when it differs from the shipped default. Search groups results by menu. Shortcuts can be re-recorded or added from the Shortcuts page. Power has a battery **charge limit**.

## What's new in 2.1

Popup modes (dropdown, floating, offcanvas, floating offcanvas, centered), a merged Resources bar widget, active-effect styles, a configurable control center (tiles, sliders, widths, size), centre notification positions. See [CHANGELOG.md](CHANGELOG.md).

## Screenshots

![Desktop](docs/screenshots/desktop.jpg)

| App launcher | Wallpaper bottom sheet (`Super+Shift+W`) |
|---|---|
| ![Launcher](docs/screenshots/launcher.jpg) | ![Wallpaper sheet](docs/screenshots/wallpaper-sheet.jpg) |
| **Control center** | **Resources dropdown** |
| ![Control center](docs/screenshots/control-center.jpg) | ![Resources](docs/screenshots/resources.jpg) |

![Niriel on the desktop](docs/screenshots/desktop-settings.jpg)

### Settings

| Overview | Appearance |
|---|---|
| ![Overview](docs/screenshots/overview.png) | ![Appearance](docs/screenshots/appearance.png) |
| **Wallpaper** | **Glass & blur** |
| ![Wallpaper](docs/screenshots/wallpaper.png) | ![Glass](docs/screenshots/glass.png) |
| **Shortcuts** | **Power** |
| ![Shortcuts](docs/screenshots/shortcuts.png) | ![Power](docs/screenshots/power.png) |
| **Lock & screensaver** | **Niriel settings** |
| ![Lock](docs/screenshots/lock.png) | ![Niriel settings](docs/screenshots/niriel.png) |

Website and docs: https://rafaelnuansa.github.io/niriel-shell/

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/rafaelnuansa/niriel-shell/main/install.sh | bash
```

Or `./install.sh` from a clone: a menu offers **Full**, **Minimal** or **Uninstall** (`--full`, `--minimal`, `--uninstall`, `--dry-run`, `--yes`, `--no-deps`). Arch (CachyOS, EndeavourOS, Manjaro), Debian/Ubuntu, Fedora and openSUSE are detected from `/etc/os-release`. Only Arch has been tested on a real machine. The installer backs up configs it replaces and records what it wrote, so `--uninstall` removes exactly that.

Other: `nirisettings --apply-theme` re-applies the theme from scripts.

## Light on resources

The bar listens to one `niri msg event-stream` instead of polling niri every second, reads brightness from sysfs, and the clock only ticks per second when its format shows seconds. Notification polling, volume, Wi-Fi and Bluetooth checks are throttled, and the Overview refreshes only while it is on screen. The bar and the settings app run on GTK4 (gtk4-rs 0.11, libadwaita 0.9); wallpapers are shown as shrunk thumbnails instead of full-size decodes (Overview went from 94 MB to 60 MB). Release builds use `lto`, one codegen unit and `panic = "abort"`.

By Rafael Nuansa Ramadhon, Indonesia.
