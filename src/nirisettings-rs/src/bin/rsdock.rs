//! Native Rust dock (GTK3 + layer-shell). Pinned apps + running windows from niri; settings live in
//! ~/.config/nirisettings/settings.json under "dock" and are picked up within a second (edit them in Niriel > Dock).
use gio::prelude::*;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, Layer, LayerShell};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::process::{Command, Stdio};
use std::rc::Rc;

fn home() -> String { std::env::var("HOME").unwrap_or_default() }
fn settings_path() -> String { format!("{}/.config/nirisettings/settings.json", home()) }
fn settings() -> Value { serde_json::from_str(&std::fs::read_to_string(settings_path()).unwrap_or_default()).unwrap_or(Value::Null) }
fn spawn(args: &[&str]) { let _ = Command::new(args[0]).args(&args[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|mut c| std::thread::spawn(move || { let _ = c.wait(); })); }
fn mtime() -> u64 { std::fs::metadata(settings_path()).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(0) }
fn mix(hex: &str, with: &str, t: f64) -> String {
    let p = |h: &str| { let h = h.trim_start_matches('#'); [0, 2, 4].map(|i| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0) as f64) };
    let (a, b) = (p(hex), p(with)); format!("#{:02x}{:02x}{:02x}", (a[0] + (b[0] - a[0]) * t) as u8, (a[1] + (b[1] - a[1]) * t) as u8, (a[2] + (b[2] - a[2]) * t) as u8)
}

struct Cfg { enabled: bool, pos: String, size: i32, magnify: bool, reserve: bool, running: bool, radius: i32, opacity: f64, style: String, layer: String, hide: String, pinned: Vec<String>, light: bool, accent: String, launcher: String }
fn load() -> Cfg {
    let st = settings(); let d = &st["dock"];
    let pinned = d["pinned"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_else(default_pins);
    Cfg { enabled: d["enabled"].as_bool().unwrap_or(true), pos: d["position"].as_str().unwrap_or("bottom").to_string(), size: d["size"].as_i64().unwrap_or(44) as i32, magnify: d["magnify"].as_bool().unwrap_or(true),
        reserve: d["reserve"].as_bool().unwrap_or(false), running: d["show_running"].as_bool().unwrap_or(true), radius: d["radius"].as_i64().unwrap_or(22) as i32, opacity: d["opacity"].as_f64().unwrap_or(0.85), style: d["style"].as_str().unwrap_or("floating").to_string(), layer: d["layer"].as_str().unwrap_or("above").to_string(), hide: d["hide"].as_str().unwrap_or("never").to_string(), pinned,
        light: st["scheme"].as_str() == Some("light"), accent: st["accent"].as_str().unwrap_or("#6750a4").to_string(), launcher: d["launcher"].as_str().unwrap_or("start").to_string() }
}
fn default_pins() -> Vec<String> {
    ["brave-browser.desktop", "Alacritty.desktop", "kitty.desktop", "thunar.desktop", "org.gnome.Nautilus.desktop", "nirirust.desktop"].iter().filter(|id| gio::DesktopAppInfo::new(id).is_some()).map(|s| s.to_string()).collect()
}
/// A launcher entry for Niriel itself, so it can be pinned like any app.
fn ensure_desktop_file() {
    let dir = format!("{}/.local/share/applications", home()); let f = format!("{dir}/nirirust.desktop");
    if !std::path::Path::new(&f).exists() { let _ = std::fs::create_dir_all(&dir); let _ = std::fs::write(f, "[Desktop Entry]\nType=Application\nName=Niriel\nComment=Settings for niri, the bar and the desktop\nExec=nirisettings\nIcon=preferences-system\nCategories=Settings;\nStartupWMClass=local.nirisettings\n"); }
}

struct Item { key: String, app: Option<gio::AppInfo>, wins: Vec<(u64, bool, String)>, pinned: bool }
fn norm(s: &str) -> String { s.to_lowercase().trim_end_matches(".desktop").to_string() }
fn app_matches(app: &gio::AppInfo, app_id: &str) -> bool {
    let a = norm(app_id); let id = app.id().map(|i| norm(i.as_str())).unwrap_or_default();
    id == a || id.rsplit('.').next() == Some(a.as_str()) || app.downcast_ref::<gio::DesktopAppInfo>().and_then(|d| d.startup_wm_class()).map(|c| c.to_lowercase() == a).unwrap_or(false)
}
fn windows() -> Vec<(u64, String, bool, String)> {
    let out = Command::new("niri").args(["msg", "--json", "windows"]).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    serde_json::from_str::<Value>(&out).ok().and_then(|v| v.as_array().map(|a| a.iter().map(|w| (w["id"].as_u64().unwrap_or(0), w["app_id"].as_str().unwrap_or("").to_string(), w["is_focused"].as_bool().unwrap_or(false), w["title"].as_str().unwrap_or("").to_string())).collect())).unwrap_or_default()
}
fn items(c: &Cfg, wins: &[(u64, String, bool, String)]) -> Vec<Item> {
    let all = gio::AppInfo::all(); let mut out: Vec<Item> = vec![];
    for id in &c.pinned { let app = gio::DesktopAppInfo::new(id).map(|d| d.upcast::<gio::AppInfo>()); out.push(Item { key: id.clone(), app, wins: vec![], pinned: true }); }
    for (wid, app_id, focused, title) in wins {
        if app_id.is_empty() { continue; }
        let hit = out.iter_mut().find(|i| i.app.as_ref().map(|a| app_matches(a, app_id)).unwrap_or(false) || (i.app.is_none() && norm(&i.key) == norm(app_id)));
        match hit { Some(i) => i.wins.push((*wid, *focused, title.clone())),
            None if c.running => { let app = all.iter().find(|a| app_matches(a, app_id)).cloned(); out.push(Item { key: app.as_ref().and_then(|a| a.id()).map(|i| i.to_string()).unwrap_or(app_id.clone()), app, wins: vec![(*wid, *focused, title.clone())], pinned: false }); }
            None => {} }
    }
    // the app launcher button sits at the start or the end of the dock (or is hidden)
    let l = Item { key: LAUNCHER.into(), app: None, wins: vec![], pinned: false };
    match c.launcher.as_str() { "off" => {} "end" => out.push(l), _ => out.insert(0, l) }
    let ex = settings()["dock"]["extras"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect::<Vec<_>>()).unwrap_or_else(|| vec!["downloads".into(), "settings".into()]);   // dock.extras: [] to hide them
    for e in ex.iter().filter_map(|n| EXTRAS.iter().find(|x| x.0 == n)) { out.push(Item { key: format!("__x:{}__", e.0), app: None, wins: vec![], pinned: false }); }
    if settings()["dock"]["trash"].as_bool().unwrap_or(true) { out.push(Item { key: TRASH.into(), app: None, wins: vec![], pinned: false }); }  // like macOS: after a separator, at the end
    out
}
const LAUNCHER: &str = "__launcher__";
const TRASH: &str = "__trash__";
/// built-in shortcuts after the separator, like the Downloads stack and System Settings in the macOS dock: (id, icon, label, command)
const EXTRAS: [(&str, &str, &str, &[&str]); 4] = [("downloads", "folder-download", "Downloads", &["niriel-files", "~/Downloads"]), ("files", "system-file-manager", "Files", &["niriel-files"]), ("settings", "preferences-system", "Settings", &["nirisettings"]), ("terminal", "utilities-terminal", "Terminal", &["kitty"])];
fn extra(key: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static [&'static str])> { EXTRAS.iter().find(|e| format!("__x:{}__", e.0) == key) }
thread_local! { static GLASS: RefCell<Option<gtk::Window>> = RefCell::new(None); }
/// Floating magnifying docks draw their frosted pill in a second surface that is exactly the pill: niri blurs a whole layer surface, and the icon surface is much taller (room for magnified icons).
/// Golden Gate's material, taken from its published preset values: light = a #cecece veil fading from the top, dark = black; both tinted a little by the accent so it follows the theme. Transparency comes from the Opacity slider.
fn glass_fill(c: &Cfg) -> String {
    let t = 1.0 - c.opacity; let h = c.accent.trim_start_matches('#'); let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(128) as f64;
    let (base, k) = if c.light { ([206.0, 206.0, 206.0], 0.10) } else { ([0.0, 0.0, 0.0], 0.06) };
    let m = |i: usize| (base[i / 2] * (1.0 - k) + v(i) * k).round() as u8;   // i = 0,2,4 into the hex string
    let (a1, a2) = if c.light { (0.45 + 0.45 * t, 0.20 + 0.40 * t) } else { (0.10 + 0.45 * t, 0.30 + 0.40 * t) };
    format!("linear-gradient(to bottom, rgba({},{},{},{:.2}), rgba({},{},{},{:.2}))", m(0), m(2), m(4), a1.min(0.92), m(0), m(2), m(4), a2.min(0.92))
}
fn glass_mode(c: &Cfg) -> bool { c.magnify && matches!(c.style.as_str(), "floating" | "tiles") }
/// code point of the distro logo in a Nerd Font: the one picked in Niriel (right-click the launcher), else the bar logo, else this distro's
fn distro_glyph() -> char {
    let st = settings(); let pick = |k: &str| st["bar_icon"][k].as_str().and_then(|v| v.strip_prefix("nf:")).and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32);
    if let Some(c) = pick("dock/launcher").or_else(|| pick("custom/distro")) { return c; }
    let id = std::fs::read_to_string("/etc/os-release").unwrap_or_default().lines().find_map(|l| l.strip_prefix("ID=").map(|v| v.trim_matches('"').to_string())).unwrap_or_default();
    let cp = match id.as_str() { "cachyos" => 0xf385, "arch" => 0xf303, "endeavouros" => 0xf322, "manjaro" => 0xf312, "garuda" => 0xf337, "debian" => 0xf306, "ubuntu" => 0xf31b, "linuxmint" => 0xf30e, "pop" => 0xf32a, "kali" => 0xf327, "fedora" => 0xf30a, "nixos" => 0xf313, "opensuse-tumbleweed" | "opensuse-leap" | "opensuse" => 0xf314, "gentoo" => 0xf30d, "alpine" => 0xf300, "artix" => 0xf31f, _ => 0xf17c };
    char::from_u32(cp).unwrap_or('\u{f17c}')
}
/// the distro logo on a rounded accent tile, drawn once per size so it matches the theme in light and dark
fn launcher_pixbuf(px: i32, accent: &str, light: bool) -> Option<gdk_pixbuf::Pixbuf> {
    let acc = if light { accent.to_string() } else { mix(accent, "#ffffff", 0.6) }; let h = acc.trim_start_matches('#'); let v = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(128) as f64 / 255.0;
    let sf = gtk::cairo::ImageSurface::create(gtk::cairo::Format::ARgb32, px, px).ok()?; let cr = gtk::cairo::Context::new(&sf).ok()?; let (s, r) = (px as f64, px as f64 * 0.24);
    cr.new_sub_path(); cr.arc(s - r, r, r, -1.5708, 0.0); cr.arc(s - r, s - r, r, 0.0, 1.5708); cr.arc(r, s - r, r, 1.5708, 3.1416); cr.arc(r, r, r, 3.1416, 4.7124); cr.close_path();
    let g = gtk::cairo::LinearGradient::new(0.0, 0.0, 0.0, s); g.add_color_stop_rgb(0.0, v(0) * 0.9 + 0.1, v(2) * 0.9 + 0.1, v(4) * 0.9 + 0.1); g.add_color_stop_rgb(1.0, v(0) * 0.45, v(2) * 0.45, v(4) * 0.45); let _ = cr.set_source(&g); let _ = cr.fill();
    cr.set_source_rgba(1.0, 1.0, 1.0, 0.97); cr.select_font_face("JetBrainsMono Nerd Font Mono", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Normal); cr.set_font_size(s * 0.62);
    let t = distro_glyph().to_string(); if let Ok(e) = cr.text_extents(&t) { cr.move_to((s - e.width()) / 2.0 - e.x_bearing(), (s - e.height()) / 2.0 - e.y_bearing()); let _ = cr.show_text(&t); }
    drop(cr); gdk::pixbuf_get_from_surface(&sf, 0, 0, px, px)
}
fn theme_pixbuf(name: &str, px: i32) -> Option<gdk_pixbuf::Pixbuf> { gtk::IconTheme::default()?.load_icon(name, px, gtk::IconLookupFlags::FORCE_SIZE).ok().flatten() }
fn set_pinned(pins: Vec<String>) {
    let mut st = settings(); if !st.is_object() { st = json!({}); } st["dock"]["pinned"] = json!(pins); let _ = std::fs::write(settings_path(), st.to_string());
}

fn rgba_of(hex: &str, a: f64) -> String { let h = hex.trim_start_matches('#'); let v = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0); format!("rgba({},{},{},{a})", v(0), v(2), v(4)) }
fn css(c: &Cfg) -> String {
    let sf = |l: bool| settings()["surf"][if l { "light" } else { "dark" }].as_str().map(String::from); let (bg, fg, line, hover) = if c.light { (sf(true).unwrap_or("254,247,255".into()), "#1d1b20", "rgba(0,0,0,.10)", "rgba(0,0,0,.08)") } else { (sf(false).unwrap_or("20,18,24".into()), "#e6e0e9", "rgba(255,255,255,.10)", "rgba(255,255,255,.12)") };
    let accl = if c.light { c.accent.clone() } else { mix(&c.accent, "#ffffff", 0.6) };
    let panel = match c.pos.as_str() { "left" => "border-width: 0 1px 0 0;", "right" => "border-width: 0 0 0 1px;", _ => "border-width: 1px 0 0 0;" };
    let glass_a = if c.light { (0.35 + 0.45 * (1.0 - c.opacity)).min(0.85) } else { 0.07 + 0.30 * (1.0 - c.opacity) }; // macOS: a light frosted tint, the compositor blur does the rest
    let look = match c.style.as_str() {
        "panel" => format!("#dock {{ background: rgba({bg},{:.2}); border-radius: 0; border: 1px solid {line}; {panel} padding: 6px 10px; }}", c.opacity),
        "minimal" => "#dock { background: transparent; border: none; padding: 4px 6px; }".to_string(),
        _ if glass_mode(c) => format!("#dock {{ background: transparent; border: none; padding: 8px 10px; }} #dockglass {{ background: {}; border-radius: {}px; border: 1px solid rgba(255,255,255,{:.2}); box-shadow: inset 0 1px 0 rgba(255,255,255,{:.2}), inset 0 -1px 0 rgba(255,255,255,{:.2}); }}", glass_fill(c), c.radius, if c.light { 0.8 } else { 0.28 }, if c.light { 0.95 } else { 0.40 }, if c.light { 0.25 } else { 0.06 }),
        "tiles" => format!("#dock {{ background: rgba({bg},{:.2}); border-radius: {}px; border: 1px solid {line}; padding: 8px 10px; }} .item.run {{ background: {hover}; }} .item.focus {{ background: {}; }} .item {{ padding: 6px; border-radius: 14px; }} .dot {{ color: transparent; font-size: 1px; margin: 0; padding: 0; min-height: 0; }}", c.opacity, c.radius, rgba_of(&accl, 0.35)),
        _ => format!("#dock {{ background: rgba(255,255,255,{:.2}); border-radius: {}px; border: 1px solid rgba(255,255,255,{:.2}); box-shadow: inset 0 1px 0 rgba(255,255,255,{:.2}); padding: 8px 10px; }}", glass_a, c.radius, if c.light { 0.75 } else { 0.30 }, if c.light { 0.9 } else { 0.35 }),
    };
    format!("* {{ color: {fg}; text-shadow: none; box-shadow: none; }} window {{ background: transparent; }} {look} \
        .item {{ border-radius: {}px; padding: 4px; }} .item:hover {{ background: {hover}; }} .dsep {{ background: rgba(255,255,255,.30); min-width: 1px; min-height: 1px; margin: 8px 5px; }} .dot {{ color: {accl}; font-size: 7px; }} .dot.off {{ color: transparent; }} .dot.focus {{ font-size: 9px; }}", (c.radius - 8).max(6))
}
fn menu_for(it: &Rc<Item>, c: &Rc<Cfg>) -> gtk::Menu {
    let m = gtk::Menu::new();
    let mut add = |label: &str, f: Box<dyn Fn()>| { let mi = gtk::MenuItem::with_label(label); mi.connect_activate(move |_| f()); m.append(&mi); };
    if let Some(a) = it.app.clone() { add(if it.wins.is_empty() { "Open" } else { "New window" }, Box::new(move || { let _ = a.launch(&[], None::<&gio::AppLaunchContext>); })); }
    for (id, _, title) in it.wins.iter().take(6) { let id = *id; let t: String = title.chars().take(36).collect(); add(&format!("Show: {t}"), Box::new(move || spawn(&["niri", "msg", "action", "focus-window", "--id", &id.to_string()]))); }
    if let Some((id, _, _)) = it.wins.first() { let id = *id; add("Close window", Box::new(move || spawn(&["niri", "msg", "action", "close-window", "--id", &id.to_string()]))); }
    let (key, pinned, pins) = (it.key.clone(), it.pinned, c.pinned.clone());
    if it.app.is_some() { add(if pinned { "Remove from dock" } else { "Keep in dock" }, Box::new(move || { let mut p = pins.clone(); if pinned { p.retain(|x| *x != key); } else { p.push(key.clone()); } set_pinned(p); })); }
    m.show_all(); m
}
/// Only the dock itself (its background and magnified icons) takes pointer input; the rest of the transparent surface lets clicks through to the windows below.
fn set_region(win: &gtk::Window, parts: &[&gtk::Widget]) {
    let Some(gw) = win.window() else { return };
    let rs: Vec<(i32, i32, i32, i32)> = parts.iter().filter_map(|w| w.translate_coordinates(win, 0, 0).map(|(x, y)| (x, y, w.allocated_width(), w.allocated_height()))).collect(); if rs.is_empty() { return; }
    let (x0, y0) = (rs.iter().map(|r| r.0).min().unwrap(), rs.iter().map(|r| r.1).min().unwrap()); let (x1, y1) = (rs.iter().map(|r| r.0 + r.2).max().unwrap(), rs.iter().map(|r| r.1 + r.3).max().unwrap());
    gw.input_shape_combine_region(&gdk::cairo::Region::create_rectangle(&gdk::cairo::RectangleInt::new(x0, y0, (x1 - x0).max(1), (y1 - y0).max(1))), 0, 0);
}
const MAXS: f64 = 1.9;
thread_local! { static ZONE: std::cell::Cell<i32> = std::cell::Cell::new(-1); } // exclusive zone of the dock when it reserves space (-1 = the whole window)
thread_local! { static HIDDEN: std::cell::Cell<bool> = std::cell::Cell::new(false); }
fn reserve_zone(win: &gtk::Window) { match ZONE.with(|z| z.get()) { -1 => win.auto_exclusive_zone_enable(), n => win.set_exclusive_zone(n) } } // icon scale right under the pointer
/// Magnify state: icons are scaled from one cached large pixbuf, easing towards a target that falls off like a bell curve around the pointer.
struct Mag { items: Vec<(gtk::Image, gdk_pixbuf::Pixbuf, gtk::EventBox)>, cur: Vec<f64>, tgt: Vec<f64>, last: Vec<i32>, centers: Vec<f64>, running: bool, fit: Option<Rc<dyn Fn()>> }
fn icon_pixbuf(app: &Option<gio::AppInfo>, px: i32) -> Option<gdk_pixbuf::Pixbuf> {
    let th = gtk::IconTheme::default()?; let f = gtk::IconLookupFlags::FORCE_SIZE;
    app.as_ref().and_then(|a| a.icon()).and_then(|ic| th.lookup_by_gicon(&ic, px, f)).and_then(|i| i.load_icon().ok()).or_else(|| th.load_icon("application-x-executable", px, f).ok().flatten())
}
fn kick(st: &Rc<RefCell<Mag>>, size: f64) {
    if st.borrow().running { return; } st.borrow_mut().running = true; let st = st.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
        let mut m = st.borrow_mut(); let mut moving = false;
        for i in 0..m.items.len() {
            let d = m.tgt[i] - m.cur[i]; if d.abs() > 0.004 { m.cur[i] += d * 0.35; moving = true; } else { m.cur[i] = m.tgt[i]; }
            let px = (size * m.cur[i]).round() as i32; if px != m.last[i] { m.last[i] = px; if let Some(p) = m.items[i].1.scale_simple(px, px, gdk_pixbuf::InterpType::Bilinear) { m.items[i].0.set_from_pixbuf(Some(&p)); } }
        }
        if let Some(f) = &m.fit { f(); }
        if moving { glib::ControlFlow::Continue } else { m.running = false; glib::ControlFlow::Break } });
}
/// Does a window of the active workspace reach the dock's strip of the screen? (tiled windows: roughly, when they are nearly full height)
fn covered(c: &Cfg) -> bool {
    let js = |a: &[&str]| { let mut v = vec!["msg", "--json"]; v.extend_from_slice(a); serde_json::from_str::<Value>(&Command::new("niri").args(v).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default()).unwrap_or(Value::Null) };
    let ws: Vec<u64> = js(&["workspaces"]).as_array().map(|a| a.iter().filter(|w| w["is_active"].as_bool() == Some(true)).filter_map(|w| w["id"].as_u64()).collect()).unwrap_or_default();
    let (sw, sh) = js(&["outputs"]).as_object().and_then(|o| o.values().find_map(|v| Some((v["logical"]["width"].as_f64()?, v["logical"]["height"].as_f64()?)))).unwrap_or((1920.0, 1080.0));
    let strip = c.size as f64 + 40.0; // the dock's thickness, roughly
    js(&["windows"]).as_array().map(|a| a.iter().any(|w| {
        if !ws.contains(&w["workspace_id"].as_u64().unwrap_or(u64::MAX)) { return false; }
        let (tw, th) = (w["layout"]["tile_size"][0].as_f64().unwrap_or(0.0), w["layout"]["tile_size"][1].as_f64().unwrap_or(0.0));
        match (w["layout"]["tile_pos_in_workspace_view"][0].as_f64(), w["layout"]["tile_pos_in_workspace_view"][1].as_f64()) {
            (Some(x), Some(y)) => match c.pos.as_str() { "left" => x < strip, "right" => x + tw > sw - strip, _ => y + th > sh - strip }, // floating window: real position
            _ => !c.reserve && th >= sh * 0.8 }
    })).unwrap_or(false)
}
fn build(win: &gtk::Window, c: &Rc<Cfg>, wins: &[(u64, String, bool, String)]) {
    if let Some(ch) = win.child() { win.remove(&ch); }
    let vertical = c.pos != "bottom"; let dock = gtk::Box::new(if vertical { gtk::Orientation::Vertical } else { gtk::Orientation::Horizontal }, 6); let bar = gtk::Box::new(gtk::Orientation::Horizontal, 0); bar.set_widget_name("dock"); let panel = c.style == "panel"; let mag = c.magnify && !panel; // panel: edge to edge, items centred, no magnify (it would resize the window)
    if panel { if vertical { dock.set_valign(gtk::Align::Center); } else { dock.set_halign(gtk::Align::Center); } } if !mag { bar.pack_start(&dock, true, true, 0); }
    let outer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let pad = if panel || mag { 0 } else { (c.size as f64 * 0.35) as i32 };
    let st = Rc::new(RefCell::new(Mag { items: vec![], cur: vec![], tgt: vec![], last: vec![], centers: vec![], running: false, fit: None }));
    let mut sep_done = false;
    for it in items(c, wins) {
        let it = Rc::new(it); let eb = gtk::EventBox::new(); eb.style_context().add_class("item"); if mag { if vertical { eb.set_halign(if c.pos == "right" { gtk::Align::End } else { gtk::Align::Start }); } else { eb.set_valign(gtk::Align::End); } } eb.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::ENTER_NOTIFY_MASK | gdk::EventMask::LEAVE_NOTIFY_MASK);
        let col = gtk::Box::new(if vertical { gtk::Orientation::Horizontal } else { gtk::Orientation::Vertical }, 2);
        let img = gtk::Image::new();
        let big = (c.size as f64 * MAXS).ceil() as i32; let is_l = it.key == LAUNCHER; let is_t = it.key == TRASH; let ex = extra(&it.key);
        if (is_t || ex.is_some()) && !sep_done { sep_done = true; let sep = gtk::Separator::new(if vertical { gtk::Orientation::Horizontal } else { gtk::Orientation::Vertical }); sep.style_context().add_class("dsep"); if mag { if vertical { sep.set_halign(gtk::Align::Fill); } else { sep.set_valign(gtk::Align::End); } } dock.pack_start(&sep, false, false, 0); }
        match (mag, if is_l { launcher_pixbuf(big, &c.accent, c.light) } else if is_t { theme_pixbuf(if std::fs::read_dir(format!("{}/.local/share/Trash/files", home())).map(|mut d| d.next().is_some()).unwrap_or(false) { "user-trash-full" } else { "user-trash" }, big) } else if let Some(e) = ex { theme_pixbuf(e.1, big) } else { icon_pixbuf(&it.app, big) }) {
            (true, Some(pb)) => { if let Some(p) = pb.scale_simple(c.size, c.size, gdk_pixbuf::InterpType::Bilinear) { img.set_from_pixbuf(Some(&p)); } let mut m = st.borrow_mut(); m.items.push((img.clone(), pb, eb.clone())); m.cur.push(1.0); m.tgt.push(1.0); m.last.push(c.size); }
            _ if is_l => { if let Some(p) = launcher_pixbuf(c.size, &c.accent, c.light) { img.set_from_pixbuf(Some(&p)); } }
            _ if ex.is_some() => { img.set_from_icon_name(ex.map(|e| e.1), gtk::IconSize::Dialog); img.set_pixel_size(c.size); }
            _ if is_t => { img.set_from_icon_name(Some("user-trash"), gtk::IconSize::Dialog); img.set_pixel_size(c.size); }
            _ => { match it.app.as_ref().and_then(|a| a.icon()) { Some(ic) => img.set_from_gicon(&ic, gtk::IconSize::Dialog), None => img.set_from_icon_name(Some("application-x-executable"), gtk::IconSize::Dialog) } img.set_pixel_size(c.size); } } col.pack_start(&img, false, false, 0);
        let dot = gtk::Label::new(Some("●")); let dc = dot.style_context(); dc.add_class("dot"); let ec = eb.style_context(); if it.wins.is_empty() { dc.add_class("off"); } else { ec.add_class("run"); } if it.wins.iter().any(|w| w.1) { dc.add_class("focus"); ec.add_class("focus"); }
        col.pack_start(&dot, false, false, 0); eb.add(&col);
        if is_l { eb.set_tooltip_text(Some("Apps")); } else if is_t { eb.set_tooltip_text(Some("Trash")); } else if let Some(e) = ex { eb.set_tooltip_text(Some(e.2)); } else if let Some(a) = &it.app { eb.set_tooltip_text(Some(a.name().as_str())); } else { eb.set_tooltip_text(Some(&it.key)); }
        let (it2, c2) = (it.clone(), c.clone());
        eb.connect_button_press_event(move |w, e| {
            if it2.key == LAUNCHER {
                if e.button() == 1 { spawn(&["rslauncher"]); } else if e.button() == 3 { let m = gtk::Menu::new(); let mi = gtk::MenuItem::with_label("Change icon…"); mi.connect_activate(|_| spawn(&["wbpanel", "iconpick", "dock/launcher"])); m.append(&mi); let o = gtk::MenuItem::with_label("Open launcher"); o.connect_activate(|_| spawn(&["rslauncher"])); m.append(&o); m.show_all(); m.popup_at_widget(w, gdk::Gravity::North, gdk::Gravity::South, None); }
                return glib::Propagation::Stop; }
            if let Some(e) = extra(&it2.key) { { let a: Vec<String> = e.3.iter().map(|x| x.replace("~", &home())).collect(); spawn(&a.iter().map(|x| x.as_str()).collect::<Vec<_>>()); } return glib::Propagation::Stop; }
            if it2.key == TRASH {
                if e.button() == 1 { spawn(&["niriel-files", "trash:///"]); } else if e.button() == 3 { let m = gtk::Menu::new(); let o = gtk::MenuItem::with_label("Open Trash"); o.connect_activate(|_| spawn(&["niriel-files", "trash:///"])); m.append(&o); let em = gtk::MenuItem::with_label("Empty Trash"); em.connect_activate(|_| spawn(&["gio", "trash", "--empty"])); m.append(&em); m.show_all(); m.popup_at_widget(w, gdk::Gravity::North, gdk::Gravity::South, None); }
                return glib::Propagation::Stop; }
            if e.button() == 1 {
                if it2.wins.is_empty() { if let Some(a) = &it2.app { let _ = a.launch(&[], None::<&gio::AppLaunchContext>); } }
                else { let i = it2.wins.iter().position(|x| x.1).map(|p| (p + 1) % it2.wins.len()).unwrap_or(0); spawn(&["niri", "msg", "action", "focus-window", "--id", &it2.wins[i].0.to_string()]); }
            } else if e.button() == 3 { menu_for(&it2, &c2).popup_at_widget(w, gdk::Gravity::North, gdk::Gravity::South, None); }
            glib::Propagation::Stop });
        dock.pack_start(&eb, false, false, 0);
    }
    let ev = gtk::EventBox::new(); ev.add_events(gdk::EventMask::POINTER_MOTION_MASK | gdk::EventMask::LEAVE_NOTIFY_MASK); ev.set_visible_window(false);
    if mag { // fixed-size surface so the window never resizes (and moves under the pointer) while icons grow
        let n = st.borrow().items.len() as i32; let slot = c.size + 14; let (len, cross) = (n * slot + 48 + ((MAXS - 1.0) * c.size as f64 * 3.3) as i32, (c.size as f64 * MAXS) as i32 + 52);
        if vertical { outer.set_size_request(cross, len); } else { outer.set_size_request(len, cross); }
        // like macOS: the background keeps its height and widens, the icons grow upwards out of it
        let (ha, va) = if vertical { (if c.pos == "right" { gtk::Align::End } else { gtk::Align::Start }, gtk::Align::Center) } else { (gtk::Align::Center, gtk::Align::End) };
        for x in [bar.upcast_ref::<gtk::Widget>(), dock.upcast_ref()] { x.set_halign(ha); x.set_valign(va); } dock.set_margin_start(11); dock.set_margin_end(11); dock.set_margin_top(9); dock.set_margin_bottom(9);
        dock.show_all(); // hidden widgets measure 0
        let (_, nat) = dock.preferred_size(); let (rw, rh) = (nat.width, nat.height); bar.set_size_request(rw, rh);
        // windows should stop right above the dock itself, not above the headroom magnified icons need
        ZONE.with(|z| z.set(if vertical { rw } else { rh } + if c.style == "panel" { 0 } else { 6 } + 4));
        let fit: Rc<dyn Fn()> = { let (bg, dk, w2) = (bar.clone(), dock.clone(), win.clone()); Rc::new(move || { let (_, n) = dk.preferred_size(); let (gw_, gh_) = if vertical { (rw, n.height) } else { (n.width, rh) }; bg.set_size_request(gw_, gh_); GLASS.with(|g| if let Some(g) = &*g.borrow() { g.set_size_request(gw_, gh_); g.resize(gw_.max(1), gh_.max(1)); }); set_region(&w2, &[bg.upcast_ref(), dk.upcast_ref()]); }) };
        st.borrow_mut().fit = Some(fit.clone()); glib::idle_add_local_once(move || fit());
        let (st1, ev1, size, w1) = (st.clone(), ev.clone(), c.size as f64, win.clone()); let (slot, vert) = (slot as f64, vertical);
        // the event position is relative to the icon under the pointer, so ask for the pointer in dock coordinates
        ev.connect_motion_notify_event(move |_, _| {
            let (x, y) = w1.window().zip(gdk::Display::default().and_then(|d| d.default_seat()).and_then(|s| s.pointer())).map(|(gw, d)| { let (_, x, y, _) = gw.device_position(&d); (x, y) }).unwrap_or((0, 0)); let p = if vert { y } else { x } as f64; { let mut m = st1.borrow_mut();
                if m.centers.is_empty() { let cs: Vec<f64> = m.items.iter().map(|i| i.2.translate_coordinates(&ev1, i.2.allocated_width() / 2, i.2.allocated_height() / 2).map(|(cx, cy)| if vert { cy } else { cx } as f64).unwrap_or(0.0)).collect(); m.centers = cs; }
                for i in 0..m.items.len() { let d = (p - m.centers[i]).abs() / slot; m.tgt[i] = 1.0 + (MAXS - 1.0) * (-d * d / (2.0 * 1.3 * 1.3)).exp(); } }
            kick(&st1, size); glib::Propagation::Proceed });
        let (st2, size) = (st.clone(), c.size as f64);
        ev.connect_leave_notify_event(move |_, e| { if e.detail() != gdk::NotifyType::Inferior { for t in st2.borrow_mut().tgt.iter_mut() { *t = 1.0; } kick(&st2, size); } glib::Propagation::Proceed });
    }
    if vertical { outer.set_border_width(0); outer.set_margin_start(pad); outer.set_margin_end(pad); } else { outer.set_margin_top(pad); }
    if mag { let ov = gtk::Overlay::new(); ov.add(&bar); ov.add_overlay(&dock); outer.pack_start(&ov, true, true, 0); }
    else { outer.pack_start(&bar, true, true, 0); let w2 = win.clone(); glib::idle_add_local_once(move || if let Some(gw) = w2.window() { gw.input_shape_combine_region(&gdk::cairo::Region::create_rectangle(&gdk::cairo::RectangleInt::new(0, 0, w2.allocated_width().max(1), w2.allocated_height().max(1))), 0, 0); }); }
    ev.add(&outer); win.add(&ev); win.show_all();
    if !mag { ZONE.with(|z| z.set(-1)); } if c.reserve && !HIDDEN.with(|h| h.get()) { reserve_zone(win); }
}

fn main() {
    gtk::init().expect("gtk"); ensure_desktop_file(); if !load().enabled { return; }
    // multi-monitor: one dock process per screen (`--monitor N`); the first one starts the others and takes them down with it. shortcut: screens plugged in later need a dock restart.
    let args: Vec<String> = std::env::args().collect(); let mon_idx = args.iter().position(|a| a == "--monitor").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<i32>().ok());
    let display = gdk::Display::default().expect("display"); let nmon = display.n_monitors();
    let mut kids: Vec<std::process::Child> = vec![];
    if mon_idx.is_none() && nmon > 1 && settings()["dock"]["monitors"].as_str() != Some("primary") {
        if let Ok(exe) = std::env::current_exe() { for i in 1..nmon { if let Ok(c) = Command::new(&exe).args(["--monitor", &i.to_string()]).spawn() { kids.push(c); } } }
    }
    let mon = display.monitor(mon_idx.unwrap_or(0).min(nmon - 1));
    let win = gtk::Window::new(gtk::WindowType::Toplevel); win.init_layer_shell(); if let Some(m) = &mon { win.set_monitor(m); } win.set_namespace(if glass_mode(&load()) { "dock-icons" } else { "dock" }); win.set_layer(Layer::Top); win.set_decorated(false); let started_glass = glass_mode(&load());
    if let Some(v) = gtk::prelude::WidgetExt::screen(&win).and_then(|s| s.rgba_visual()) { win.set_visual(Some(&v)); } win.set_app_paintable(true);
    if started_glass {
        let g = gtk::Window::new(gtk::WindowType::Toplevel); g.init_layer_shell(); if let Some(m) = &mon { g.set_monitor(m); } g.set_namespace("dock-glass"); g.set_layer(Layer::Top); g.set_decorated(false); g.set_exclusive_zone(-1);
        if let Some(v) = gtk::prelude::WidgetExt::screen(&g).and_then(|s| s.rgba_visual()) { g.set_visual(Some(&v)); } g.set_app_paintable(true); g.set_default_size(1, 1);
        let pill = gtk::Box::new(gtk::Orientation::Horizontal, 0); pill.set_widget_name("dockglass"); g.add(&pill); g.show_all();   // mapped before the icons, so it sits under them
        g.connect_realize(|w| if let Some(gw) = w.window() { gw.input_shape_combine_region(&gdk::cairo::Region::create(), 0, 0); });
        GLASS.with(|x| *x.borrow_mut() = Some(g));
    }
    let prov = gtk::CssProvider::new(); gtk::StyleContext::add_provider_for_screen(&gdk::Screen::default().unwrap(), &prov, gtk::STYLE_PROVIDER_PRIORITY_USER);
    // (settings mtime, window snapshot) decides when to rebuild
    let last: Rc<RefCell<(u64, String)>> = Rc::new(RefCell::new((0, String::new())));
    static NIRI_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    std::thread::spawn(|| loop {
        if let Ok(mut c) = std::process::Command::new("niri").args(["msg", "--json", "event-stream"]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn() {
            if let Some(o) = c.stdout.take() { for _ in std::io::BufRead::lines(std::io::BufReader::new(o)) { NIRI_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
            let _ = c.wait();
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    });
    let seen = Rc::new(std::cell::Cell::new(u64::MAX));
    // auto hide: `slide` 0 = shown .. 1 = hidden; a 1px strip on the edge brings the dock back when the pointer touches it
    let cur: Rc<RefCell<Option<Rc<Cfg>>>> = Rc::new(RefCell::new(None)); let hover = Rc::new(std::cell::Cell::new(false)); let slide = Rc::new(std::cell::Cell::new(0.0f64)); let want = Rc::new(std::cell::Cell::new(false));
    win.add_events(gdk::EventMask::ENTER_NOTIFY_MASK | gdk::EventMask::LEAVE_NOTIFY_MASK);
    { let h = hover.clone(); win.connect_enter_notify_event(move |_, _| { h.set(true); glib::Propagation::Proceed }); let h = hover.clone(); win.connect_leave_notify_event(move |_, e| { if e.detail() != gdk::NotifyType::Inferior { h.set(false); } glib::Propagation::Proceed }); }
    let trig = gtk::Window::new(gtk::WindowType::Toplevel); trig.init_layer_shell(); if let Some(m) = &mon { trig.set_monitor(m); } trig.set_namespace("dock-edge"); trig.set_layer(Layer::Top); trig.set_decorated(false); trig.set_exclusive_zone(0); trig.set_default_size(1, 1); trig.set_app_paintable(true);
    if let Some(v) = gtk::prelude::WidgetExt::screen(&trig).and_then(|s| s.rgba_visual()) { trig.set_visual(Some(&v)); }
    trig.add_events(gdk::EventMask::ENTER_NOTIFY_MASK); { let h = hover.clone(); trig.connect_enter_notify_event(move |_, _| { h.set(true); glib::Propagation::Proceed }); }
    {   let (win, cur, hover, slide, want, trig) = (win.clone(), cur.clone(), hover.clone(), slide.clone(), want.clone(), trig.clone()); let since = Rc::new(std::cell::Cell::new(std::time::Instant::now())); let gen = Rc::new(std::cell::Cell::new(u64::MAX)); let cov = Rc::new(std::cell::Cell::new(false));
        glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
            let Some(c) = cur.borrow().clone() else { return glib::ControlFlow::Continue };
            let g = NIRI_GEN.load(std::sync::atomic::Ordering::Relaxed); if c.hide == "smart" && gen.get() != g { gen.set(g); cov.set(covered(&c)); }
            let hide_now = match c.hide.as_str() { "always" => !hover.get(), "smart" => cov.get() && !hover.get(), _ => false };
            if !hide_now { since.set(std::time::Instant::now()); } let hidden_goal = hide_now && since.get().elapsed().as_millis() > 600; want.set(hidden_goal);
            let (s0, goal) = (slide.get(), if hidden_goal { 1.0 } else { 0.0 }); let s1 = if (goal - s0).abs() < 0.02 { goal } else { s0 + (goal - s0) * 0.22 }; if s1 == s0 && !(c.hide == "never" && s0 != 0.0) { return glib::ControlFlow::Continue; } slide.set(s1); HIDDEN.with(|h| h.set(s1 > 0.0));
            let edge = match c.pos.as_str() { "left" => Edge::Left, "right" => Edge::Right, _ => Edge::Bottom }; let base = if c.style == "panel" { 0 } else { 8 };
            let ext = if edge == Edge::Bottom { win.allocated_height() } else { win.allocated_width() } + 12;
            let mg = base - (s1 * (ext + base) as f64) as i32; win.set_layer_shell_margin(edge, mg); GLASS.with(|g| if let Some(g) = &*g.borrow() { g.set_layer_shell_margin(edge, mg); });
            if c.reserve { if s1 > 0.0 { win.set_exclusive_zone(0); } else { reserve_zone(&win); } }
            if s1 >= 1.0 { trig.set_anchor(edge, true); if edge == Edge::Bottom { trig.set_anchor(Edge::Left, true); trig.set_anchor(Edge::Right, true); } else { trig.set_anchor(Edge::Top, true); trig.set_anchor(Edge::Bottom, true); } trig.show_all(); } else { trig.hide(); }
            glib::ControlFlow::Continue }); }
    let tick = { let (win, last, seen, cur) = (win.clone(), last.clone(), seen.clone(), cur.clone()); move || {
        let mt = mtime(); let g = NIRI_GEN.load(std::sync::atomic::Ordering::Relaxed); // niri is asked only when it reported a change (or the settings file changed)
        if seen.get() == g && last.borrow().0 == mt { return glib::ControlFlow::Continue; } seen.set(g);
        let w = windows(); let snap = format!("{:?}", w);
        if last.borrow().0 == mt && last.borrow().1 == snap { return glib::ControlFlow::Continue; } let cfg_changed = last.borrow().0 != mt; *last.borrow_mut() = (mt, snap);
        let c = Rc::new(load()); if !c.enabled { gtk::main_quit(); return glib::ControlFlow::Break; } *cur.borrow_mut() = Some(c.clone());
        if cfg_changed && glass_mode(&c) != started_glass { if let Ok(exe) = std::env::current_exe() { let _ = Command::new(exe).args(std::env::args().skip(1)).spawn(); } gtk::main_quit(); return glib::ControlFlow::Break; }   // the surfaces differ: start over
        if cfg_changed { if let Err(e) = prov.load_from_data(css(&c).as_bytes()) { eprintln!("CSSERR {e}"); }
            GLASS.with(|g| if let Some(g) = &*g.borrow() { g.set_layer(if c.layer == "below" { Layer::Bottom } else { Layer::Top }); for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] { g.set_anchor(e, false); g.set_layer_shell_margin(e, 0); }
                let edge = match c.pos.as_str() { "left" => Edge::Left, "right" => Edge::Right, _ => Edge::Bottom }; g.set_anchor(edge, true); g.set_layer_shell_margin(edge, 8); }); win.set_layer(if c.layer == "below" { Layer::Bottom } else { Layer::Top });
            for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] { win.set_anchor(e, false); }
            let edge = match c.pos.as_str() { "left" => Edge::Left, "right" => Edge::Right, _ => Edge::Bottom }; win.set_anchor(edge, true);
            for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] { win.set_layer_shell_margin(e, 0); }
            if c.style == "panel" { for e in if c.pos == "bottom" { [Edge::Left, Edge::Right] } else { [Edge::Top, Edge::Bottom] } { win.set_anchor(e, true); } } else { win.set_layer_shell_margin(edge, 8); }
            win.set_exclusive_zone(0); }
        build(&win, &c, &w); glib::ControlFlow::Continue } };
    tick(); glib::timeout_add_local(std::time::Duration::from_millis(300), tick); gtk::main();
    for mut k in kids { let _ = k.kill(); }
}
