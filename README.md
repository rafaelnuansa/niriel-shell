# Niriel

**Niri Shell with Rust by Rafael**: a complete desktop shell for the niri compositor, written in Rust (bar, launcher, notifications and control center, dock, volume and brightness popups, login theme and a settings app).

A pure-niri desktop on CachyOS/Arch, with the shell written in Rust:

| Program | What it is |
|---|---|
| **rsbar** | Top bar (GTK3 + layer-shell, system tray). Styles: glass, solid, floating, minimal. Dark/light, accent, Nerd Font or Material Symbols icons |
| **rslauncher** | Command-palette launcher |
| **rsnotify** | Notification daemon (replaces mako) and control center: `rsnotify toggle` or `Super+N`. Popups can sit in any corner |
| **rsdock** | Dock: pinned apps, running windows, magnify on hover, bottom/left/right |
| **nirisettings** ("Niriel") | GTK4/libadwaita settings app for all of the above, plus niri itself |
| `wbpanel`, `displaymode` | Python popups (Wi-Fi, volume, battery, power) and the Win+P display switcher, themed from the same settings |
| `niri-idle` | Starts swayidle from the times saved in settings |
| `sddm/niri-rust` | Login theme that follows your scheme, accent and wallpaper (installed from Lock & screensaver) |

Everything shares `~/.config/nirisettings/settings.json` (scheme, accent, bar style, dock, idle times), so one change in the settings app reaches every surface, GTK apps and the terminals (kitty, alacritty) included.

Settings pages: Appearance, Layout, Glass, Wallpaper, Mouse & keyboard, Displays (macOS-style scaling, drag to arrange), Sound, Power, Network, Bluetooth, Notifications, Dock, Top bar, App launcher, Fonts, Behavior, Startup apps, Shortcuts, Date & language, Icons & cursor, Lock & screensaver, System, About.

Changes are live. **Apply** keeps them, **Cancel** (or closing and choosing Discard) puts the files back, **Default** loads the shipped config.

Install: `./install.sh` (copies configs, builds the Rust tools). `nirisettings --apply-theme` re-applies the theme from scripts.

By Rafael Nuansa Ramadhon, Indonesia.
