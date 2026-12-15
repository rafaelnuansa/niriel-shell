#!/bin/sh
# Installs these dotfiles: copies configs to ~/.config, builds the Rust tools (rsbar, rslauncher, rsnotify, rsdock, nirisettings) and installs the scripts.
set -e
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p ~/.config ~/.local/bin
cp -r "$here"/config/. ~/.config/
cp "$here"/bin/* ~/.local/bin/
(cd "$here/src/nirisettings-rs" && cargo build --release && install -m755 target/release/rsbar target/release/rslauncher target/release/rsnotify target/release/rsdock ~/.local/bin/)
(cd "$here/src/nirisettings-ui" && cargo build --release && install -m755 target/release/nirisettings ~/.local/bin/)
echo "done. Needs: niri kitty swaybg swayidle swaylock jq brightnessctl pamixer networkmanager bluez rust gtk3 gtk4 libadwaita gtk-layer-shell"
