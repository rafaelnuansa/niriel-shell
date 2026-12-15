# dotfiles

A pure-niri desktop on CachyOS/Arch, with everything native and light:

- **niri** compositor, **kitty** terminal, **mako** notifications, **Maple Mono** font
- **rsbar**: top bar written in Rust (GTK3 + layer-shell, with a system tray). Reads `config/waybar/config.jsonc` and `style.css`
- **rslauncher**: shadcn-style command-palette launcher in Rust
- **nirisettings**: GTK4/libadwaita settings app in Rust. Search, dark/light mode, widgets editor, monitor layout, glass blur, fonts, input, wallpaper
- Python helpers: `wbpanel` (popup panels), `displaymode` (Win+P monitor modes)

Install: `./install.sh` (copies configs, builds the Rust tools).

By Rafael Nuansa Ramadhon, Indonesia.
