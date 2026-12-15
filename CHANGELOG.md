# Changelog

## 2.10.0
- Icon styles: Material rounded, outlined, sharp, filled and bold join Nerd Font and the icon theme, with previews.
- Themes: 24 Material palettes (12 new: Teal, Mint, Lime, Amber, Coral, Ruby, Magenta, Lavender, Indigo, Sky, Slate, Mocha).

## 2.9.1
- Settings is responsive: below ~780 px wide the page list folds into a button in the header and closes after you pick a page; the window can shrink to phone width.
- macOS square on-screen display: the icon is now centred.

## 2.9.0
- Notifications: five looks with previews (classic, macOS, Material, compact, side bar); each shows the app icon, screenshots and recordings show their picture.
- New Capture app (`niriel-capture`): screenshots (area, screen, window) and screen recording with optional sound; the control-center Screenshot tile opens it.
- Volume popup: per-app mute without closing, and send an app to another output.
- Glass & blur: on-screen display and control center get their own opacity and blur switch; popups, display and system panels follow the opacity setting.

## 2.8.1
- Sound settings: per-app volume, mute and output device for every app that is playing, and a list of apps using the microphone; the list follows apps as they start and stop.

## 2.8.0
- On-screen display (volume, brightness, keyboard backlight) has five looks with previews: macOS pill, macOS square, Material pill, Material card, minimal; plus position, duration and per-kind on/off (Notifications page).
- Volume popup: test buttons removed; every output and input device is listed and selectable, with their ports.
- Workspace numbers (and all workspace styles) no longer get the bar text shadow.

## 2.7.0
- Workspace dots follow the style settings (fixed box per dot, size, larger active size, accent colour, hover).
- Display popup is wider with tidy tiles for resolution and screen mode.
- Volume popup: boost to 150%, a short sound after you change the level, left and right test tones, input device and mic, and a slider per playing app.
- Wi-Fi popup: saved networks show their password and a QR code to join from a phone.
- Fix: the popup toggle could signal an unrelated process whose command line mentioned wbpanel.

## 2.6.2
- Popups open right under the bar widget that was clicked (dropdown and floating modes; offcanvas and centered keep their place).
- AI usage and Resources text now share the font, size and weight of the other bar widgets.

## 2.6.1
- Bar: wider gap between the AI and Resources icons and their text; the active effect now uses the Widget corner roundness setting and keeps its look while hovered, so Widget look, Hover effect and Active effect belong together.

## 2.6.0
- Calendar styles with previews: Round, Square, Outline, Underline, Cards.
- AI usage on the bar shows the percentage by default; "AI usage shows" in Top bar > Widget options picks percent, tokens, both or icon only; each provider can be hidden from the bar; providers with no usage and no limit stay off the bar.

## 2.5.0
- AI usage: optional "Use my Claude subscription usage" (off by default) shows the real 5-hour and weekly percent and reset time from Anthropic, using Claude Code's login token (sent only to api.anthropic.com). Manual limits stay as the fallback. Codex has no live source yet.

## 2.4.2
- Fix: the 2.4.1 tag had a broken `nirisettings-ui` Cargo.toml version line; use 2.4.2.

## 2.4.1
- AI usage: amber at 75% and red at 90% of a limit (bar widget and popup meters), percentages in the popup, bar label can be tokens, percent, both or icon only; Settings split into three plain groups (widget, custom commands, limits).

## 2.4.0
- AI usage: daily, 5-hour, weekly and monthly figures with a meter for every limit you set per provider (Settings > Top bar > AI usage); robot icon.
- Control center: XS is now a half-column, icon-only tile (S one column, M two, L three, XL full row); Keep awake state read correctly.

## 2.3.1
- Resources and AI usage now appear in Settings > Top bar > widget list (they were only in the on-bar editor).

## 2.3.0
- The Material theme now reaches everything: surfaces are tinted by the accent in this app, the bar, popups, dock, launcher, control center and terminals, and a managed block in `~/.config/gtk-4.0/gtk.css` and `gtk-3.0/gtk.css` themes every other GTK app.
- Animation styles (Default, Snappy, Smooth, Bouncy, Gentle, Minimal) with response-curve previews, written to niri's `animations` block.
- Calendar size has previews and two larger sizes (Extra large, Huge).
- New **AI usage** bar widget and popup (Claude Code, Codex, custom commands) with add/remove in the popup and in Settings, plus an optional 5-hour limit meter.
- Control center columns follow the panel width (0 = automatic).

## 2.2.0
- Material themes: 12 ready palettes with previews (light/dark aware) and "Follow the wallpaper" (Material You via matugen, five palette styles); the accent updates when the wallpaper changes.
- Control center: right-click any widget to resize (XS, S, M, L, XL), move or remove it; "+ Add widget" button in the panel; sizes also in Settings.

## 2.1.0
- Bar popups have modes: dropdown, floating, offcanvas, floating offcanvas, centered (Niriel > Top bar > Popup mode, with previews).
- New merged **Resources** bar widget (CPU, memory, temperature, disk) with choosable items and three looks.
- Active-effect choices for the widget whose popup is open: filled, soft, outline, underline, glow, none.
- Fix: opening another popup left two widgets marked active.
- Control center: add or remove tiles and sliders (Wi-Fi, Bluetooth, DND, airplane, night light, dark mode, keep awake, performance, screenshot, colour picker, lock, settings, power, volume, brightness, mic, now playing), per-tile width, columns, panel width, tile size.
- Notifications can appear top, centre or bottom; position picker has previews.
- Layout page: previews for window width and focused-window centring.
