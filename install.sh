#!/usr/bin/env bash
# Niriel installer: installs, updates or removes the Niriel desktop shell for niri.
#
#   ./install.sh                  interactive menu (full / minimal / uninstall)
#   ./install.sh --full           everything: bar, launcher, notifications, dock, lock screen, idle, battery limit, themes
#   ./install.sh --minimal        bar, launcher, notifications and the settings app only
#   ./install.sh --uninstall      remove what was installed (offers to restore your old configs)
# Options: --yes (no questions) --no-deps (skip system packages) --no-config (keep your configs) --purge (uninstall: also delete settings) --dry-run --list
# One line from anywhere:  curl -fsSL https://raw.githubusercontent.com/rafaelnuansa/niriel-shell/main/install.sh | bash
set -euo pipefail

REPO="https://github.com/rafaelnuansa/niriel-shell"
STATE="${XDG_DATA_HOME:-$HOME/.local/share}/niriel"; MANIFEST="$STATE/manifest"
BIN="$HOME/.local/bin"; CONF="${XDG_CONFIG_HOME:-$HOME/.config}"
MODE=""; PROFILE=""; YES=0; DEPS=1; CONFIG=1; PURGE=0; DRY=0; LIST=0

c() { [ -t 1 ] && printf '\033[%sm' "$1" || true; }
say()  { printf '%s==>%s %s\n' "$(c '1;35')" "$(c 0)" "$*"; }
warn() { printf '%s!! %s%s\n' "$(c '1;33')" "$*" "$(c 0)" >&2; }
die()  { printf '%sxx %s%s\n' "$(c '1;31')" "$*" "$(c 0)" >&2; exit 1; }
run()  { if [ "$DRY" = 1 ]; then printf '   + %s\n' "$*"; else "$@"; fi; }
ask()  { # ask "question" [default y|n]
  [ "$YES" = 1 ] && return 0; local d="${2:-y}" a; local hint="[Y/n]"; [ "$d" = n ] && hint="[y/N]"
  if [ -r /dev/tty ]; then read -r -p "$1 $hint " a </dev/tty || a=""; else a=""; fi
  a="${a:-$d}"; [[ "$a" =~ ^[Yy] ]]
}
ask_root() { # system-wide changes are never answered by --yes
  local a; [ -r /dev/tty ] || return 1; read -r -p "$1 [y/N] " a </dev/tty || return 1; [[ "$a" =~ ^[Yy] ]]
}
as_root() { if [ "$(id -u)" = 0 ]; then run "$@"; else run sudo "$@"; fi; }

for a in "$@"; do case "$a" in
  --full) MODE=install; PROFILE=full;; --minimal) MODE=install; PROFILE=minimal;; --uninstall|uninstall) MODE=uninstall;;
  --yes|-y) YES=1;; --no-deps) DEPS=0;; --no-config) CONFIG=0;; --purge) PURGE=1;; --dry-run) DRY=1;; --list) LIST=1;;
  -h|--help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0;;
  *) die "unknown option: $a (try --help)";; esac; done

# ---------- where the sources are (works when piped from curl too) ----------
here="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd || true)"
if [ "$MODE" != uninstall ] && [ ! -d "$here/src/rsbar" ]; then
  command -v git >/dev/null || die "git is needed to download Niriel"
  here="${XDG_CACHE_HOME:-$HOME/.cache}/niriel-src"
  say "Downloading Niriel to $here"
  if [ -d "$here/.git" ]; then git -C "$here" pull -q --ff-only; else git clone -q --depth 1 "$REPO" "$here"; fi
fi

# ---------- distribution ----------
detect_distro() {
  [ -n "${NIRIEL_DISTRO:-}" ] && { echo "$NIRIEL_DISTRO"; return; }
  [ -r /etc/os-release ] || { echo unknown; return; }
  local ids; ids="$(. /etc/os-release; echo "${ID:-} ${ID_LIKE:-}")"
  for i in $ids; do case "$i" in
    arch|cachyos|manjaro|endeavouros|garuda|artix) echo arch; return;;
    debian|ubuntu|linuxmint|pop|neon|zorin) echo debian; return;;
    fedora|rhel|centos|nobara) echo fedora; return;;
    opensuse*|suse|sles) echo suse; return;; esac; done
  echo unknown
}
DISTRO="$(detect_distro)"

# package names per distribution. CORE builds and runs the shell, EXTRA adds what "full" uses.
case "$DISTRO" in
arch)
  CORE="niri swaybg jq brightnessctl pamixer networkmanager bluez bluez-utils gtk3 gtk4 libadwaita gtk-layer-shell gtk4-layer-shell rust pkgconf base-devel python-gobject librsvg grim slurp wl-clipboard polkit-gnome xdg-utils git"
  EXTRA="hyprlock swayidle kitty playerctl wlsunset cliphist power-profiles-daemon ttf-roboto ttf-jetbrains-mono-nerd ttf-maple" ;;
debian)
  CORE="niri swaybg jq brightnessctl pamixer network-manager bluez pkg-config build-essential libgtk-3-dev libgtk-4-dev libadwaita-1-dev libgtk-layer-shell-dev libgtk4-layer-shell-dev python3-gi gir1.2-gtklayershell-0.1 librsvg2-bin grim slurp wl-clipboard policykit-1-gnome xdg-utils git rustc cargo"
  EXTRA="hyprlock swayidle kitty playerctl wlsunset cliphist power-profiles-daemon fonts-roboto fonts-jetbrains-mono" ;;
fedora)
  CORE="niri swaybg jq brightnessctl pamixer NetworkManager bluez gcc pkgconf-pkg-config gtk3-devel gtk4-devel libadwaita-devel gtk-layer-shell-devel gtk4-layer-shell-devel python3-gobject librsvg2-tools grim slurp wl-clipboard polkit-gnome xdg-utils git rust cargo"
  EXTRA="hyprlock swayidle kitty playerctl wlsunset cliphist power-profiles-daemon google-roboto-fonts jetbrains-mono-fonts" ;;
suse)
  CORE="niri swaybg jq brightnessctl pamixer NetworkManager bluez gcc pkgconf-pkg-config gtk3-devel gtk4-devel libadwaita-devel gtk-layer-shell-devel gtk4-layer-shell-devel python3-gobject typelib-1_0-GtkLayerShell-0_1 rsvg-convert grim slurp wl-clipboard polkit-gnome xdg-utils git rust cargo"
  EXTRA="hyprlock swayidle kitty playerctl wlsunset cliphist power-profiles-daemon google-roboto-fonts jetbrains-mono-fonts" ;;
*) CORE=""; EXTRA="" ;;
esac

pkg_available() { # is this package in the distro's repositories?
  case "$DISTRO" in
    arch) pacman -Si "$1" >/dev/null 2>&1;;
    debian) apt-cache show "$1" >/dev/null 2>&1;;
    fedora) dnf -q list --available "$1" >/dev/null 2>&1 || rpm -q "$1" >/dev/null 2>&1;;
    suse) zypper -q info "$1" >/dev/null 2>&1;; esac
}
pkg_installed() {
  case "$DISTRO" in
    arch) pacman -Qq "$1" >/dev/null 2>&1;; debian) dpkg -s "$1" >/dev/null 2>&1;; fedora|suse) rpm -q "$1" >/dev/null 2>&1;; esac
}
install_deps() {
  local want="$CORE"; [ "$PROFILE" = full ] && want="$CORE $EXTRA"
  if [ -z "$want" ]; then
    warn "Unknown distribution. Install by hand: niri, swaybg, jq, brightnessctl, pamixer, NetworkManager, GTK 3 + GTK 4 + libadwaita + gtk-layer-shell + gtk4-layer-shell (with development files), Rust, pkg-config, python-gobject, grim, slurp, wl-clipboard."
    warn "Then run this script again with --no-deps."; ask "Continue without installing packages?" n || exit 1; return
  fi
  local todo=() missing=() p
  for p in $want; do
    if [ "$DRY" = 0 ] && pkg_installed "$p"; then continue; fi
    if [ "$DRY" = 1 ] || pkg_available "$p"; then todo+=("$p"); else missing+=("$p"); fi
  done
  [ "${#missing[@]}" -gt 0 ] && warn "Not in your repositories (skipped, install them yourself if you need them): ${missing[*]}"
  [ "${#todo[@]}" -eq 0 ] && { say "All packages are already installed"; return; }
  say "Packages for $DISTRO ($PROFILE): ${todo[*]}"
  ask "Install them now? (asks for your password)" || { warn "Skipping packages"; return; }
  case "$DISTRO" in
    arch) as_root pacman -S --needed --noconfirm "${todo[@]}";;
    debian) as_root apt-get update; as_root apt-get install -y "${todo[@]}";;
    fedora) as_root dnf install -y "${todo[@]}";;
    suse) as_root zypper --non-interactive install "${todo[@]}";; esac
}
ensure_rust() {
  command -v cargo >/dev/null && return
  warn "Rust (cargo) was not found."
  if ask "Install it with rustup (https://rustup.rs) for your user?"; then
    run sh -c "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal"
    [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
  fi
  [ "$DRY" = 1 ] || command -v cargo >/dev/null || die "cargo is required to build Niriel"
}

# ---------- install ----------
track() { [ "$DRY" = 1 ] || echo "file $1" >> "$MANIFEST.new"; }
put_file() { # put_file src dest : copy, backing up a different file that is already there
  local src="$1" dest="$2"
  if [ "$DRY" = 1 ]; then printf '   + install %s\n' "$dest"; return; fi
  mkdir -p "$(dirname "$dest")"
  if [ -e "$dest" ] && ! cmp -s "$src" "$dest" && ! grep -qxF "file $dest" "$MANIFEST" 2>/dev/null; then
    mkdir -p "$BACKUP/$(dirname "${dest#/}")"; cp -a "$dest" "$BACKUP/${dest#/}"; echo "backup $dest" >> "$MANIFEST.new"
  fi
  cp -f "$src" "$dest"; track "$dest"
}
build() {
  say "Building (the first build takes a few minutes)"
  local log="$STATE/build.log"; mkdir -p "$STATE"
  for d in nirisettings-rs rsbar nirisettings-ui; do
    printf '   %s ... ' "$d"
    if [ "$DRY" = 1 ]; then echo "(dry run)"; continue; fi
    if (cd "$here/src/$d" && cargo build --release >>"$log" 2>&1); then echo ok; else echo failed; tail -n 25 "$log" >&2; die "Build failed. The full log is $log. Most often a development package (gtk4-layer-shell, libadwaita) is missing."; fi
  done
}
install_all() {
  [ "$DRY" = 1 ] || { mkdir -p "$STATE"; : > "$MANIFEST.new"; BACKUP="$STATE/backup-$(date +%Y%m%d-%H%M%S)"; }
  BACKUP="${BACKUP:-$STATE/backup}"
  say "Installing programs into $BIN"
  local bins="rsbar rslauncher rsnotify nirisettings"; [ "$PROFILE" = full ] && bins="$bins rsdock"
  for b in $bins; do
    local src; src="$(ls "$here"/src/*/target/release/"$b" 2>/dev/null | head -1 || true)"; [ "$DRY" = 1 ] && src=/dev/null
    [ -n "$src" ] || die "built program $b not found"
    put_file "$src" "$BIN/$b"; [ "$DRY" = 1 ] || chmod 755 "$BIN/$b"
  done
  local scripts="bar-run wbpanel wbmenu launcher osd powermenu system-menu projection displaymode fetch netspeed wbai niriel-capture rsdesktop niriel-files wsnum niriel-icons"
  [ "$PROFILE" = full ] && scripts="$scripts niri-idle battery-limit clipmenu"
  for s in $scripts; do put_file "$here/bin/$s" "$BIN/$s"; [ "$DRY" = 1 ] || chmod 755 "$BIN/$s"; done
  put_file "$here/assets/niriel.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/niriel.svg"
  put_file "$here/assets/niriel.desktop" "$HOME/.local/share/applications/niriel-settings.desktop"
  put_file "$here/assets/niriel-capture.desktop" "$HOME/.local/share/applications/niriel-capture.desktop"
  put_file "$here/assets/niriel-files.desktop" "$HOME/.local/share/applications/niriel-files.desktop"; [ "$DRY" = 1 ] || xdg-mime default niriel-files.desktop inode/directory 2>/dev/null || true
  [ "$DRY" = 1 ] || { gtk-update-icon-cache -q -f -t "$HOME/.local/share/icons/hicolor" 2>/dev/null || true; }
  local wp="$HOME/Pictures/Wallpapers/niriel-default.png"; [ -e "$wp" ] || put_file "$here/assets/wallpaper.png" "$wp"
  if [ "$CONFIG" = 1 ]; then
    say "Installing configuration into $CONF (anything you already have is backed up first)"
    local dirs="niri waybar fuzzel nirisettings wbpanel environment.d fontconfig"; [ "$PROFILE" = full ] && dirs="$dirs kitty gtk-3.0 gtk-4.0 mako"
    for d in $dirs; do
      while IFS= read -r f; do put_file "$here/config/$f" "$CONF/$f"; done < <(cd "$here/config" && find "$d" -type f ! -name '*.backup-*' ! -name '*.pre-clean' ! -name '*.prev' | sort)
    done
    put_file "$here/config/xdg-terminals.list" "$CONF/xdg-terminals.list"
    if [ "$DRY" = 0 ]; then
      local k="$CONF/niri/config.kdl"
      sed -i "s#\"/home/rafael/Pictures/Wallpapers/[^\"]*\"#\"$wp\"#" "$k"                       # the wallpaper of the author does not exist on your machine
      if [ "$PROFILE" = minimal ]; then sed -i -E 's#^(spawn-at-startup "(rsdock|niri-idle|battery-limit)")#// \1#; /hyprlock/s#^#// #' "$k"; fi
    fi
  fi
  if [ "$DRY" = 0 ]; then
    mv "$MANIFEST.new" "$MANIFEST.tmp"; { echo "profile $PROFILE"; echo "distro $DISTRO"; cat "$MANIFEST.tmp"; } > "$MANIFEST"; rm -f "$MANIFEST.tmp"
    [ -d "$BACKUP" ] && echo "backupdir $BACKUP" >> "$MANIFEST"
    case ":$PATH:" in *":$BIN:"*) ;; *) warn "$BIN is not in your PATH. Add it (the shipped environment.d file does that after you log in again)." ;; esac
  fi
  say "Done. Log out and choose the niri session, or run: niri msg action quit  (then log in again)."
  echo "   Settings app: nirisettings    Uninstall: ./install.sh --uninstall"
}

# ---------- uninstall ----------
uninstall_all() {
  [ -f "$MANIFEST" ] || die "Nothing to remove: $MANIFEST does not exist (Niriel was not installed with this installer)."
  say "This removes the Niriel programs, scripts and the configuration files it installed."
  ask "Continue?" || exit 0
  local restore=0; ask "Restore the configuration files you had before Niriel?" && restore=1
  while read -r kind path; do
    [ "$kind" = file ] || continue; run rm -f "$path"
  done < "$MANIFEST"
  if [ "$restore" = 1 ]; then
    while read -r kind path; do
      [ "$kind" = backup ] || continue
      bd="$(grep '^backupdir ' "$MANIFEST" | cut -d' ' -f2-)"; [ -n "$bd" ] && [ -e "$bd/${path#/}" ] && { run mkdir -p "$(dirname "$path")"; run cp -a "$bd/${path#/}" "$path"; }
    done < "$MANIFEST"
  fi
  # things the settings app can create with administrator rights
  [ -e /usr/share/sddm/themes/niri-rust ] && ask_root "Also remove the Niriel login screen (needs your password)?" && as_root rm -rf /usr/share/sddm/themes/niri-rust /etc/sddm.conf.d/zz-niri-rust.conf
  [ -e /etc/tmpfiles.d/battery-limit.conf ] && ask_root "Also remove the battery charge-limit permission rule (needs your password)?" && as_root rm -f /etc/tmpfiles.d/battery-limit.conf
  rmdir -p --ignore-fail-on-non-empty "$HOME/Pictures/Wallpapers" 2>/dev/null || true
  if [ "$PURGE" = 1 ] || ask "Delete your Niriel settings and caches too (~/.config/nirisettings, ~/.cache/niri-rust)?" n; then run rm -rf "$CONF/nirisettings" "$HOME/.cache/niri-rust" "$HOME/.cache/niriel-src"; fi
  [ "$DRY" = 1 ] || { rm -f "$MANIFEST"; rm -f "$STATE/build.log"; }
  say "Niriel was removed. Programs that are still running stop when you log out."
  say "Done. Your old niri session keeps working with whatever config is in $CONF/niri."
}

# ---------- main ----------
menu() {
  [ -r /dev/tty ] || die "Choose what to do: --full, --minimal or --uninstall (see --help)"
  printf '\n%sNiriel installer%s   detected: %s\n\n' "$(c '1;35')" "$(c 0)" "$DISTRO"
  echo "  1) Full      bar, launcher, notifications, dock, lock screen, idle, battery limit, terminal and GTK themes"
  echo "  2) Minimal   bar, launcher, notifications and the settings app"
  echo "  3) Uninstall remove Niriel"
  echo "  q) Quit"; echo
  local a; read -r -p "Choose [1]: " a </dev/tty || a=q
  case "${a:-1}" in 1) MODE=install; PROFILE=full;; 2) MODE=install; PROFILE=minimal;; 3) MODE=uninstall;; *) exit 0;; esac
}
if [ "$LIST" = 1 ]; then echo "distro: $DISTRO"; echo "core:   $CORE"; echo "extra (full): $EXTRA"; exit 0; fi
[ -n "$MODE" ] || menu
[ "$(id -u)" = 0 ] && [ "$DRY" = 0 ] && die "Run this as your normal user, not as root (it asks for sudo when it needs it)."
if [ "$MODE" = uninstall ]; then uninstall_all; exit 0; fi
say "Installing Niriel ($PROFILE) on $DISTRO"
[ "$DEPS" = 1 ] && install_deps
ensure_rust
build
install_all
