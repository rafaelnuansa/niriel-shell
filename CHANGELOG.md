# Changelog

## Unreleased

## 2.11.0
- Bar popups (Resources, clock, volume, …) open under the module you clicked, on the screen of that bar: the popup used to open on whichever screen had focus while the position was measured on the clicked bar, so with two screens it landed in the wrong place. Resources has a search box for the Apps list.
- Screen layout: preset thumbnails now carry the same screen numbers as the preview, so Flip order and Stacked, flipped are visibly different; the alignment presets (Top/Bottom/Left/Right aligned) only show when the screens differ in size (with equal screens they were identical); the made-up "PRIMARY" tag that overlapped the screen name is gone.
- Icon themes: new `niriel-icons` installer (MacTahoe = the latest macOS look, WhiteSur, Tela, Colloid, Fluent) and an "Install" button on Settings → Icons & cursor. The themes are downloaded from their upstream repos into `~/.local/share/icons` instead of being shipped here (hundreds of MB).
- Changing the wallpaper no longer hides the desktop widgets: the widgets were on the same background layer as the wallpaper, and the freshly started wallpaper surface landed on top of them. They now sit on the layer above (still under windows), and rsdesktop restarts to pick up the new wallpaper for its glass.
- Top bar edit mode: dragging shows the real module under the pointer, the original dims, a bar marks where it will land (before/after a module, or the whole section when dropped on empty space), and the drop is applied in place instead of restarting the bar, so nothing flashes or jumps. Edit outlines and the toolbar now use your Widget corner radius and accent.
- Top bar: text, icons, tray, app icons and the distro logo scale with "Bar height" (1× at 28px, between 0.6× and 1.6×), and content that is still taller than the bar is clipped evenly top and bottom. The battery gauge drawing is the only part that keeps its size.
- Top bar: "Bar height" now really shrinks the bar. The bar used to stay at the height its font and padding asked for (about 40px) whatever the setting; it follows the setting now and clips the extra, so lower the bar font/padding too if content looks cut.
- Desktop widgets: drag the corner grip to resize freely (8px steps, snaps to Small/Medium/Large when close); the S/M/L buttons reset it.
- Dock: after the separator come Downloads and Settings (before Trash). Choose them with `dock.extras` in settings.json: any of `downloads`, `files`, `settings`, `terminal`; `[]` hides them.
- Dock glass follows light/dark and the accent: light = a #cecece veil fading from the top, dark = black, with a bright edge and highlight. Material values come from the published presets of macos-golden-gate-liquid-kde (GPL-3.0, https://github.com/lestercorderomurillo/macos-golden-gate-liquid-kde); no code or artwork was copied.
- Dock: closer to macOS. The launcher button is your distro logo (the one set for the bar logo, else detected from /etc/os-release); right-click it → Change icon… to pick another logo. Trash at the end after a separator (click opens it, right-click empties it).
- Dock glass: the frosted pill is its own surface that is exactly the size of the pill (niri blurs a whole layer surface, and the icon surface is much taller, so the blur used to cover the empty headroom too). Light frosted tint, bright 1px edge and a top highlight. The niri glass rules now cover `dock-glass` (Niriel rewrites them at the next apply).
- Desktop widgets: no borders and no shadows on the cards; Glass cards now really look frosted: they show a heavily blurred copy of the wallpaper behind them with a light or dark tint (niri cannot blur a background layer per card, so it is drawn by the widget).
- Bar: the media module shows a small animated equalizer instead of the player icon (still while paused). The + Add panel no longer scrolls sideways.
- Bar media: clicking no longer pauses, it opens a player panel (cover, title, artist, seekable progress, previous / play-pause / next); middle click pauses, right click skips. With nothing playing the module hides itself (Settings → Modules can show a placeholder instead).
- Desktop widgets: Now playing has four looks (Card, Cover with album art, Minimal, Equalizer); with nothing playing it shows no text. Glass and Clear cards pick dark or white text from the wallpaper behind them, and no text has a shadow anymore. The large clock and the large calendar draw a real month grid with today in an accent circle.
- Bar: the + Add panel in bar edit mode is a tidy two-column panel that scrolls, instead of one long menu.
- Bar: the media module showed Nothing playing for players without an artist (browsers); fixed.
- Desktop widgets: in edit mode the delete and resize handles sit on the real corners (top right and bottom right), so Remove works; the card padding moved to the content. Finished timers of removed widgets stop.
- Notifications: the body is cut at 2 lines.
- Bar: the media module stays visible with a dim "Nothing playing" when no player runs (Settings → Modules → "Hide media when nothing plays" hides it instead).
- Desktop widgets: new Now playing widget (title, artist, previous, play/pause, next).
- Desktop: every screen has its own desktop layer, so the right-click menu works on all monitors; the Edit widgets sheet opens on the screen you are on, and widgets you add land on that screen. Existing widgets stay on the laptop screen.
- Files: icon size changes live: Ctrl+scroll, Ctrl+plus, Ctrl+minus, Ctrl+0, or the new zoom button in the header (slider plus Small, Medium, Large and Huge presets). The list view icons scale with it too.
- Files: the icon theme set in Niriel (Appearance → Icon theme) is applied to the file manager live, and the sidebar uses the theme's full-colour icons when it has them.
- Files: clicking the address bar (or the pencil) now really switches to typing a path; the Preferences window opens again (it crashed); Open With submenu in the right-click menu (default app first, Other Application… too); Overview pane (F3 or the header button) describing the selected item or the folder; the window is see-through with a faint desktop wallpaper behind it, both set in Preferences → Appearance. The blur behind the window comes from Glass & blur → Windows.
- Desktop widgets: cards no longer overflow their size (CPU and memory, Disk, Battery and Calendar grew past Small/Medium/Large after the extra padding).
- Top bar settings: bar padding now takes effect (rsbar was forcing it to 0), and the numeric options (height, padding, margin, text size, icon sizes, workspace dot sizes) are sliders with the value shown.
- Bar: the workspace indicator is global too: every monitor shows all workspaces with the same numbers as Mod+N, and clicking one goes there (`"ws_global": false` returns to per-monitor).
- Workspaces count across monitors: Mod+N and Mod+Shift+N use one global number (laptop screen first, then the others left to right), via the new `wsnum` helper. Set `"ws_global": false` in settings.json for niri's per-monitor numbering.
- Desktop: the right-click menu opens upward or leftward when it would be cut off, and the menu and widget sheet use the system font at normal weight; the sheet has proper padding.
- Shortcuts: Mod+Alt+Arrows (or H/L) move just the focused window to the monitor in that direction (Mod+Shift+Ctrl still moves the whole column).
- Bar: the window title can show the app icon (Settings → Modules → Widget options).
- Bar: the media module (`custom/media`) is native now: player icon or play/pause symbol, artist and title, hidden when nothing plays; click pauses, middle click skips, right click goes back, scroll skips; options for label, length and icon.
- Desktop widgets: the Edit widgets sheet is now a bottom sheet that slides up (size, style and clock face of the selected widget, and a row of widget cards to add). Removing a widget (✕, the Remove button, or the Delete key) no longer destroys cards inside the gesture that asked for it.
- Clock widget: five faces, Digital, Analog, Stacked, Minimal and Day bar, each with a preview.
- Top bar: new Island style, the bar is see-through and the left, centre and right sections are separate rounded pills.
- Desktop widgets: the Edit widgets sheet is full height with more padding, cards have roomier padding, and dragging or resizing a widget no longer jitters (one gesture on the window measures the pointer instead of the moving card).
- Desktop widgets are macOS-style cards in three sizes (Small, Medium, Large; drag the corner grip to snap between them) and four styles (Glass, Solid, Accent, Clear). Click a widget in edit mode to change its size and style in the sheet, which previews each style; the catalog shows a preview of every widget. CPU, memory, disk and battery are rings.
- The desktop right-click menu and the Edit widgets sheet follow the compositor glass: Glass & blur has a switch and an opacity slider for them.
- Display popup: shows a preview of every screen (click one to pick it), Resolution applies to the picked screen, brightness only for the built-in one.
- Dock: app launcher button (Settings → Dock → App launcher button: Hidden, Start or End).
- App launcher: brighter search icon, placeholder, section titles, descriptions and key hints.
- Glass & blur now applies to the dock (switch and opacity); the blur follows the dock corner roundness.
- Desktop widgets: seven kinds (clock, calendar, CPU and memory, disk, battery, uptime, sticky note). Edit mode opens a floating panel on the left with search and Add; widgets can be dragged, resized from a corner grip and removed. Modules page in Settings lists and edits them too.
- Fix: with a bar on each screen, every bar showed the first screen's workspaces and a click focused a workspace on the wrong screen; each bar now shows and switches its own screen.
- Files (`niriel-files`, Mod+E): a Finder-style file manager and the default for folders. Follows the Niriel theme live, disk-usage bars in the sidebar, breadcrumbs, icon and list views, Quick Look, Get Info, copy/move with progress, drag and drop, trash with restore, bookmarks, preferences.
- Top bar: Modules page split from Top bar settings; bars on every screen (Show on); dock on every screen.
- Desktop: right-click menu and draggable widgets (`rsdesktop`); Capture: dimmed area picker with annotation; Mod+P disables modes that need an external screen when none is plugged in.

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
