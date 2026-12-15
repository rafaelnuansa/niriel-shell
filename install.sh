#!/bin/sh
# Installs these dotfiles: copies configs to ~/.config, builds the Rust tools (rsbar, rslauncher, rsnotify, rsdock, nirisettings) and installs the scripts.
set -e
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p ~/.config ~/.local/bin
cp -r "$here"/config/. ~/.config/
cp "$here"/bin/* ~/.local/bin/
mkdir -p ~/.local/share/icons/hicolor/scalable/apps ~/.local/share/applications
cp "$here"/assets/niriel.svg ~/.local/share/icons/hicolor/scalable/apps/
cp "$here"/assets/niriel.desktop ~/.local/share/applications/niriel-settings.desktop
(cd "$here/src/nirisettings-rs" && cargo build --release && install -m755 target/release/rslauncher target/release/rsnotify target/release/rsdock ~/.local/bin/)
(cd "$here/src/rsbar" && cargo build --release && install -m755 target/release/rsbar ~/.local/bin/)
(cd "$here/src/nirisettings-ui" && cargo build --release && install -m755 target/release/nirisettings ~/.local/bin/)
echo "done. Needs: niri kitty swaybg swayidle hyprlock jq brightnessctl pamixer networkmanager bluez rust gtk3 gtk4 libadwaita gtk-layer-shell gtk4-layer-shell"
