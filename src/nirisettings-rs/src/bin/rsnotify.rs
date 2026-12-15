//! Pure-Rust notification daemon + control center (replaces mako). GTK3 + layer-shell + zbus.
//! `rsnotify` runs the daemon (org.freedesktop.Notifications); `rsnotify toggle` slides the control center in from the right.
use gtk::prelude::*;
use gtk_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::{atomic::{AtomicU32, Ordering}, mpsc, Arc};
use std::time::{Duration, Instant};
#[path = "../icons.rs"]
mod icons;
use zbus::{blocking::{connection::Builder, Connection}, interface, zvariant::OwnedValue};

const W: i32 = 380; // panel width
const TOP: i32 = 8; // layer margins are measured below the bar (its exclusive zone), so this is just a small gap
const GAP: i32 = 12;
// a few px stay on screen at the start: niri sends no frame callbacks to a fully off-screen surface, so the slide would stall
const HIDDEN: i32 = -(W - 30);

fn home() -> String { std::env::var("HOME").unwrap_or_default() }
fn sh(c: &str) -> String { Command::new("sh").args(["-c", c]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default() }
fn spawn(c: &str) { let _ = Command::new("sh").args(["-c", c]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|mut ch| std::thread::spawn(move || { let _ = ch.wait(); })); }

#[derive(Clone)]
struct N { id: u32, app: String, icon: String, summary: String, body: String, urgency: u8, timeout: i32, default_action: bool, time: String }
enum Ev { Notify(N), Close(u32), Toggle, Osd(String, i32, bool) }

// ---------- D-Bus side ----------
struct Server { tx: mpsc::Sender<Ev>, next: Arc<AtomicU32> }
#[interface(name = "org.freedesktop.Notifications")]
impl Server {
    fn get_capabilities(&self) -> Vec<String> { ["body", "actions", "icon-static", "persistence"].iter().map(|s| s.to_string()).collect() }
    fn get_server_information(&self) -> (String, String, String, String) { ("rsnotify".into(), "niri-rust".into(), "1.0".into(), "1.2".into()) }
    #[allow(clippy::too_many_arguments)]
    fn notify(&self, app_name: String, replaces_id: u32, app_icon: String, summary: String, body: String, actions: Vec<String>, hints: HashMap<String, OwnedValue>, expire_timeout: i32) -> u32 {
        let id = if replaces_id != 0 { replaces_id } else { self.next.fetch_add(1, Ordering::SeqCst) };
        let urgency = hints.get("urgency").and_then(|v| u8::try_from(v.clone()).ok()).unwrap_or(1);
        let icon = if app_icon.is_empty() { hints.get("image-path").and_then(|v| String::try_from(v.clone()).ok()).unwrap_or_default() } else { app_icon };
        let time = gtk::glib::DateTime::now_local().ok().and_then(|d| d.format("%H:%M").ok()).map(|s| s.to_string()).unwrap_or_default();
        let default_action = actions.chunks(2).any(|a| a.first().map(|k| k == "default").unwrap_or(false));
        let _ = self.tx.send(Ev::Notify(N { id, app: app_name, icon, summary, body, urgency, timeout: expire_timeout, default_action, time }));
        id
    }
    fn close_notification(&self, id: u32) { let _ = self.tx.send(Ev::Close(id)); }
}
struct Ctl { tx: mpsc::Sender<Ev> }
#[interface(name = "local.rsnotify.Control")]
impl Ctl { fn toggle(&self) { let _ = self.tx.send(Ev::Toggle); } fn osd(&self, kind: String, value: i32, muted: bool) { let _ = self.tx.send(Ev::Osd(kind, value, muted)); } }

fn emit(conn: &Connection, name: &str, body: &(u32, u32)) { let _ = conn.emit_signal(None::<&str>, "/org/freedesktop/Notifications", "org.freedesktop.Notifications", name, body); }
fn emit_action(conn: &Connection, id: u32) { let _ = conn.emit_signal(None::<&str>, "/org/freedesktop/Notifications", "org.freedesktop.Notifications", "ActionInvoked", &(id, "default")); }

// ---------- helpers ----------
fn plain(s: &str) -> String { // notification bodies may carry a little markup: show it as plain text
    let mut out = String::new(); let mut tag = false;
    for c in s.chars() { match c { '<' => tag = true, '>' if tag => tag = false, _ if !tag => out.push(c), _ => {} } }
    out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'")
}
fn layer(ns: &str) -> gtk::Window {
    let w = gtk::Window::new(gtk::WindowType::Toplevel); w.init_layer_shell(); w.set_namespace(ns); w.set_layer(Layer::Overlay); w.set_decorated(false);
    if let Some(v) = gtk::prelude::WidgetExt::screen(&w).and_then(|s| s.rgba_visual()) { w.set_visual(Some(&v)); } w.set_app_paintable(true); w
}
fn cpu_pct(prev: &mut (u64, u64)) -> f64 {
    let s = std::fs::read_to_string("/proc/stat").unwrap_or_default();
    let v: Vec<u64> = s.lines().next().unwrap_or("").split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
    if v.len() < 5 { return 0.0; }
    let (total, idle) = (v.iter().sum::<u64>(), v[3] + v[4]); let (dt, di) = (total.saturating_sub(prev.0), idle.saturating_sub(prev.1)); *prev = (total, idle);
    if dt == 0 { 0.0 } else { 100.0 * (dt - di) as f64 / dt as f64 }
}
fn mem_pct() -> f64 {
    let s = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let get = |k: &str| s.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    let (t, a) = (get("MemTotal:"), get("MemAvailable:")); 100.0 * (t - a) / t.max(1.0)
}
fn icon_image(icon: &str, size: i32, app: &str) -> gtk::Image {
    let img = gtk::Image::new();
    if icon.starts_with('/') { if let Ok(pb) = gdk_pixbuf::Pixbuf::from_file_at_scale(icon, size, size, true) { img.set_from_pixbuf(Some(&pb)); return img; } }
    let theme = gtk::IconTheme::default(); let low = app.to_lowercase().replace(' ', "-");
    let name = if !icon.is_empty() { icon } else if theme.as_ref().map(|t| t.has_icon(&low)).unwrap_or(false) { &low } else { "preferences-system-notifications-symbolic" };
    img.set_from_icon_name(Some(name), gtk::IconSize::Dnd); img.set_pixel_size(size); img
}
fn font_family() -> String {
    std::fs::read_to_string(format!("{}/.config/fuzzel/fuzzel.ini", home())).unwrap_or_default().lines().find_map(|l| l.strip_prefix("font=")).and_then(|f| f.split(':').next().map(|s| s.trim().to_string())).unwrap_or_else(|| "sans".into())
}
fn settings() -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/.config/nirisettings/settings.json", home())).unwrap_or_default()).unwrap_or_default() }
fn wbpanel() -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(format!("{}/.config/wbpanel/config.json", home())).unwrap_or_default()).unwrap_or_default() }
fn toast_center() -> bool { wbpanel()["notif_pos"].as_str().unwrap_or("").ends_with("center") }
fn toast_pos() -> (bool, bool) { let p = wbpanel()["notif_pos"].as_str().unwrap_or("top-right").to_string(); (p.starts_with("top"), p.ends_with("right")) } // (top, right)
fn mix(hex: &str, with: &str, t: f64) -> String {
    let p = |h: &str| { let h = h.trim_start_matches('#'); [0, 2, 4].map(|i| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0) as f64) };
    let (a, b) = (p(hex), p(with)); format!("#{:02x}{:02x}{:02x}", (a[0] + (b[0] - a[0]) * t) as u8, (a[1] + (b[1] - a[1]) * t) as u8, (a[2] + (b[2] - a[2]) * t) as u8)
}
fn surf(light: bool) -> String { settings()["surf"][if light { "light" } else { "dark" }].as_str().map(String::from).unwrap_or_else(|| if light { "254,247,255".into() } else { "20,18,24".into() }) }
fn opacity() -> f64 { wbpanel()["notif_opacity"].as_f64().unwrap_or(0.9) }

// ---------- UI ----------
struct Ui {
    conn: Connection, hist: RefCell<Vec<N>>, toasts: RefCell<Vec<(u32, gtk::Window)>>, dnd: Cell<bool>, open: Cell<bool>,
    panel: gtk::Window, catcher: gtk::Window, list: gtk::Box, empty: gtk::Label, count: gtk::Label,
    syncing: Cell<bool>, clock: gtk::Label, date: gtk::Label, stats: gtk::Label, cpu: RefCell<(u64, u64)>,
    root: gtk::Box, cc: gtk::Box, nh: gtk::Box, sw: gtk::ScrolledWindow, width: Cell<i32>, updaters: RefCell<Vec<Rc<dyn Fn()>>>,
}

fn card(ui: &Rc<Ui>, n: &N, in_panel: bool) -> gtk::Widget {
    let eb = gtk::EventBox::new(); let row = gtk::Box::new(gtk::Orientation::Horizontal, 12); row.style_context().add_class("ncard"); if n.urgency == 2 { row.style_context().add_class("crit"); }
    let style = wbpanel()["notif_style"].as_str().unwrap_or("classic").to_string(); row.style_context().add_class(&format!("ns-{style}"));
    // a screenshot or a recording shows its picture; other apps show their own icon (the app name is tried when none is sent)
    let shot = (n.app == "Screenshot" || n.app == "Recorder") && n.icon.starts_with('/');
    let ic = icon_image(&n.icon, if shot { 72 } else if style == "material" { 40 } else if style == "compact" { 24 } else { 32 }, &n.app); ic.style_context().add_class(if shot { "nshot" } else { "nicon" });
    row.pack_start(&ic, false, false, 0);
    let col = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let t = gtk::Label::new(Some(&plain(&n.summary))); t.set_xalign(0.0); t.set_ellipsize(gtk::pango::EllipsizeMode::End); t.style_context().add_class("nsum"); top.pack_start(&t, true, true, 0);
    let meta = gtk::Label::new(Some(&format!("{}{}", n.app, if n.time.is_empty() { String::new() } else { format!(" · {}", n.time) }))); meta.style_context().add_class("nmeta"); top.pack_end(&meta, false, false, 0);
    col.pack_start(&top, false, false, 0);
    if !n.body.is_empty() && style != "compact" { let b = gtk::Label::new(Some(&plain(&n.body))); b.set_xalign(0.0); b.set_line_wrap(true); b.set_lines(2); b.set_ellipsize(gtk::pango::EllipsizeMode::End); b.set_max_width_chars(40); b.style_context().add_class("nbody"); col.pack_start(&b, false, false, 0); }
    row.pack_start(&col, true, true, 0);
    if in_panel {
        let x = gtk::Button::new(); { let l = gtk::Label::new(None); l.set_markup(&icons::markup("\u{F0156}")); x.add(&l); } x.style_context().add_class("flat"); x.set_valign(gtk::Align::Start); let (ui2, id) = (ui.clone(), n.id);
        x.connect_clicked(move |_| { ui2.hist.borrow_mut().retain(|h| h.id != id); emit(&ui2.conn, "NotificationClosed", &(id, 2)); render_list(&ui2); }); row.pack_end(&x, false, false, 0);
    }
    eb.add(&row); eb.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    let (ui2, id, da) = (ui.clone(), n.id, n.default_action);
    eb.connect_button_press_event(move |_, e| { if e.button() == 1 { if da { emit_action(&ui2.conn, id); } if !in_panel { remove_toast(&ui2, id); } } glib::Propagation::Stop });
    eb.upcast()
}
fn render_list(ui: &Rc<Ui>) {
    for c in ui.list.children() { ui.list.remove(&c); }
    let h = ui.hist.borrow(); ui.empty.set_visible(h.is_empty()); ui.count.set_text(&if h.is_empty() { String::new() } else { h.len().to_string() });
    for n in h.iter().rev() { ui.list.pack_start(&card(ui, n, true), false, false, 0); } ui.list.show_all();
}
fn relayout(ui: &Rc<Ui>) { let (top, _) = toast_pos(); let mut y = if top { TOP } else { GAP }; for (_, w) in ui.toasts.borrow().iter() { w.set_layer_shell_margin(if top { Edge::Top } else { Edge::Bottom }, y); y += w.allocated_height().max(64) + 10; } }
fn remove_toast(ui: &Rc<Ui>, id: u32) {
    let w = { let mut t = ui.toasts.borrow_mut(); t.iter().position(|x| x.0 == id).map(|i| t.remove(i).1) };
    if let Some(w) = w { w.close(); relayout(ui); }
}
fn show_toast(ui: &Rc<Ui>, n: &N) {
    if ui.dnd.get() || ui.open.get() { return; }
    load_css(); remove_toast(ui, n.id);
    let (top, right) = toast_pos(); let w = layer("notifications"); w.set_anchor(if top { Edge::Top } else { Edge::Bottom }, true); if !toast_center() { w.set_anchor(if right { Edge::Right } else { Edge::Left }, true); w.set_layer_shell_margin(if right { Edge::Right } else { Edge::Left }, GAP); }
    let c = card(ui, n, false); c.set_widget_name("toast"); c.set_size_request(W - 20, -1); w.add(&c); w.show_all();
    { let ui2 = ui.clone(); w.connect_size_allocate(move |_, _| { let u = ui2.clone(); glib::idle_add_local_once(move || relayout(&u)); }); }
    ui.toasts.borrow_mut().push((n.id, w)); relayout(ui);
    if n.urgency != 2 { let ms = if n.timeout > 0 { n.timeout as u64 } else { (wbpanel()["notif_timeout"].as_f64().unwrap_or(6.0) * 1000.0) as u64 }; let (ui2, id) = (ui.clone(), n.id);
        glib::timeout_add_local_once(Duration::from_millis(ms), move || remove_toast(&ui2, id)); }
}
fn on_notify(ui: &Rc<Ui>, n: N) {
    { let mut h = ui.hist.borrow_mut(); h.retain(|x| x.id != n.id); h.push(n.clone()); if h.len() > 60 { h.remove(0); } }
    show_toast(ui, &n); if ui.open.get() { render_list(ui); }
}

fn set_tile(b: &gtk::Button, on: bool) { let c = b.style_context(); if on { c.add_class("on") } else { c.remove_class("on") } }
fn refresh(ui: &Rc<Ui>) {
    ui.syncing.set(true); let ups: Vec<Rc<dyn Fn()>> = ui.updaters.borrow().clone(); for u in ups { u(); } ui.syncing.set(false); tick(ui);
}
fn tick(ui: &Rc<Ui>) {
    let now = gtk::glib::DateTime::now_local().ok();
    if let Some(d) = now { ui.clock.set_text(&d.format("%H:%M").map(|s| s.to_string()).unwrap_or_default()); ui.date.set_text(&d.format("%A, %d %B").map(|s| s.to_string()).unwrap_or_default()); }
    let bat = std::fs::read_to_string("/sys/class/power_supply/BAT0/capacity").ok().map(|s| format!("󰁹 {}%    ", s.trim())).unwrap_or_default();
    ui.stats.set_markup(&icons::markup(&format!("{bat} CPU {:.0}%    \u{F035B} RAM {:.0}%", cpu_pct(&mut ui.cpu.borrow_mut()), mem_pct())));
}
fn slide(ui: &Rc<Ui>, open: bool) {
    let hid = -(ui.width.get() - 30); let (from, to) = if open { (hid, GAP) } else { (GAP, hid) }; let t0 = Instant::now(); let ui = ui.clone();
    glib::timeout_add_local(Duration::from_millis(16), move || {
        let k = (t0.elapsed().as_secs_f64() / 0.22).min(1.0); let e = 1.0 - (1.0 - k).powi(3);
        ui.panel.set_layer_shell_margin(Edge::Right, from + ((to - from) as f64 * e) as i32);
        if k < 1.0 { return glib::ControlFlow::Continue; }
        if !open { ui.panel.hide(); ui.catcher.hide(); } glib::ControlFlow::Break
    });
}
fn libc_uid() -> u32 { std::fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m)).unwrap_or(1000) }
fn toggle(ui: &Rc<Ui>) {
    load_css(); // pick up a changed scheme/accent/opacity
    let mark = format!("/run/user/{}/rsnotify.open", libc_uid());
    if ui.open.get() { ui.open.set(false); let _ = std::fs::remove_file(&mark); slide(ui, false); return; }
    let _ = std::fs::write(&mark, "1");
    ui.open.set(true); let ids: Vec<u32> = ui.toasts.borrow().iter().map(|t| t.0).collect(); for id in ids { remove_toast(ui, id); }
    build_cc(ui); refresh(ui); render_list(ui); ui.panel.set_layer_shell_margin(Edge::Right, -(ui.width.get() - 30)); ui.catcher.show_all(); ui.panel.show_all();
    { let u = ui.clone(); glib::timeout_add_local_once(Duration::from_millis(120), move || if u.open.get() { slide(&u, true) }); } // let the surface map at its hidden position first
    let u = ui.clone(); glib::timeout_add_local(Duration::from_secs(2), move || { if !u.open.get() { return glib::ControlFlow::Break; } tick(&u); glib::ControlFlow::Continue });
}

/// every tile the control center can show: (id, glyph, label, is it a switch?)
pub const TILES: &[(&str, &str, &str, bool)] = &[("wifi", "\u{F05A9}", "Wi-Fi", true), ("bluetooth", "\u{F00AF}", "Bluetooth", true), ("dnd", "\u{F009B}", "Do not disturb", true), ("airplane", "\u{F001D}", "Airplane mode", true),
    ("night", "\u{F0594}", "Night light", true), ("dark", "\u{F050E}", "Dark mode", true), ("caffeine", "\u{F0176}", "Keep awake", true), ("profile", "\u{F04C5}", "Performance", true),
    ("screenshot", "\u{F0100}", "Screenshot", false), ("colorpicker", "\u{F0208}", "Colour picker", false), ("lock", "\u{F033E}", "Lock", false), ("settings", "\u{F0493}", "Settings", false), ("power", "\u{F0425}", "Power", false)];
fn tile_on(ui: &Ui, id: &str) -> bool { match id {
    "wifi" => sh("nmcli -t -f WIFI g").trim() == "enabled", "airplane" => sh("nmcli -t -f WIFI g").trim() == "disabled", "bluetooth" => sh("bluetoothctl show").contains("Powered: yes"), "dnd" => ui.dnd.get(),
    "night" => !sh("pgrep -x wlsunset").is_empty(), "dark" => settings()["scheme"].as_str() != Some("light"), "caffeine" => sh("systemd-inhibit --list --no-legend").contains("niriel-caffeine"), "profile" => sh("powerprofilesctl get") == "performance", _ => false } }
fn tile_click(ui: &Rc<Ui>, id: &str, on: bool) { match id {
    "wifi" => spawn(&format!("nmcli radio wifi {}", if on { "off" } else { "on" })), "airplane" => spawn(if on { "nmcli radio wifi on; bluetoothctl power on" } else { "nmcli radio wifi off; bluetoothctl power off" }),
    "bluetooth" => spawn(&format!("bluetoothctl power {}", if on { "off" } else { "on" })), "dnd" => ui.dnd.set(!on),
    "night" => spawn("pgrep -x wlsunset >/dev/null && pkill -x wlsunset || setsid wlsunset -t 4000 -T 4001 >/dev/null 2>&1 &"),
    "dark" => { let p = format!("{}/.config/nirisettings/settings.json", home()); let mut j = settings(); j["scheme"] = serde_json::json!(if on { "light" } else { "dark" }); let _ = std::fs::write(p, j.to_string()); spawn("nirisettings --apply-theme"); }
    "caffeine" => spawn(if on { "pkill -f niriel-caffeine" } else { "systemd-inhibit --what=idle --who=niriel-caffeine --why=Caffeine sleep infinity" }),
    "profile" => spawn(&format!("powerprofilesctl set {}", if on { "balanced" } else { "performance" })),
    "screenshot" => { toggle(ui); spawn("niriel-capture"); } "colorpicker" => { toggle(ui); spawn("sleep 0.3; hyprpicker -a"); } "lock" => { toggle(ui); spawn("hyprlock"); }
    "settings" => { toggle(ui); spawn("nirisettings"); } "power" => { toggle(ui); spawn("powermenu"); } _ => {} } }
const SIZES: &[(&str, &str)] = &[("xs", "XS"), ("s", "S"), ("m", "M"), ("l", "L"), ("xl", "XL")];
const SLIDERS: &[(&str, &str)] = &[("volume", "Volume slider"), ("brightness", "Brightness slider"), ("mic", "Microphone slider"), ("media", "Now playing")];
type Item = (String, String); // (id, size)
fn cc_items() -> Vec<Item> {
    settings()["cc"]["items"].as_array().map(|a| a.iter().filter_map(|x| Some((x["id"].as_str()?.to_string(), x["size"].as_str().map(String::from).unwrap_or_else(|| match x["span"].as_i64() { Some(2) => "m", Some(3) => "l", Some(n) if n >= 4 => "xl", _ => "s" }.into())))).collect())
        .unwrap_or_else(|| ["wifi", "bluetooth", "dnd", "volume", "brightness"].iter().map(|s| (s.to_string(), "s".to_string())).collect())
}
fn save_items(items: &[Item]) {
    let p = format!("{}/.config/nirisettings/settings.json", home()); let mut j = settings(); if !j["cc"].is_object() { j["cc"] = serde_json::json!({}); }
    j["cc"]["items"] = serde_json::json!(items.iter().map(|i| serde_json::json!({"id": i.0, "size": i.1})).collect::<Vec<_>>());
    let _ = std::fs::write(p, serde_json::to_string_pretty(&j).unwrap_or_default());
}
fn label_of(id: &str) -> String { TILES.iter().find(|t| t.0 == id).map(|t| t.2.to_string()).or_else(|| SLIDERS.iter().find(|t| t.0 == id).map(|t| t.1.to_string())).unwrap_or_else(|| id.into()) }
/// Right-click menu of a widget: resize (XS to XL), move, remove. Saves, then rebuilds the panel.
fn widget_menu(ui: &Rc<Ui>, w: &impl IsA<gtk::Widget>, id: &str) {
    let (u, id) = (ui.clone(), id.to_string()); let w = w.clone().upcast::<gtk::Widget>();
    w.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    w.connect_button_press_event(move |wd, e| {
        if e.button() != 3 { return glib::Propagation::Proceed; }
        let items = cc_items(); let Some(pos) = items.iter().position(|i| i.0 == id) else { return glib::Propagation::Proceed };
        let menu = gtk::Menu::new();
        let head = gtk::MenuItem::with_label(&format!("{} · size", label_of(&id))); head.set_sensitive(false); menu.append(&head);
        for (k, name) in SIZES { let it = gtk::CheckMenuItem::with_label(name); it.set_active(items[pos].1 == *k); it.set_draw_as_radio(true); let (u2, id2, k2) = (u.clone(), id.clone(), k.to_string());
            it.connect_activate(move |m| { if !m.is_active() && false { return; } let mut l = cc_items(); if let Some(x) = l.iter_mut().find(|x| x.0 == id2) { x.1 = k2.clone(); } save_items(&l); rebuild(&u2); }); menu.append(&it); }
        menu.append(&gtk::SeparatorMenuItem::new());
        for (name, d) in [("Move earlier", -1i32), ("Move later", 1)] { let it = gtk::MenuItem::with_label(name); let (u2, id2) = (u.clone(), id.clone());
            it.connect_activate(move |_| { let mut l = cc_items(); if let Some(i) = l.iter().position(|x| x.0 == id2) { let j = i as i32 + d; if j >= 0 && (j as usize) < l.len() { l.swap(i, j as usize); save_items(&l); rebuild(&u2); } } }); menu.append(&it); }
        let rm = gtk::MenuItem::with_label("Remove"); let (u2, id2) = (u.clone(), id.clone()); rm.connect_activate(move |_| { let mut l = cc_items(); l.retain(|x| x.0 != id2); save_items(&l); rebuild(&u2); }); menu.append(&rm);
        menu.show_all(); menu.popup_at_pointer(Some(e)); let _ = wd; glib::Propagation::Stop });
}
fn rebuild(ui: &Rc<Ui>) { let u = ui.clone(); glib::idle_add_local_once(move || { build_cc(&u); refresh(&u); }); }
/// Rebuilds the configurable part of the panel from settings.json ("cc": width, columns, density, items) every time it opens, so Niriel's changes show up at once.
fn build_cc(ui: &Rc<Ui>) {
    let cfg = settings()["cc"].clone(); let width = cfg["width"].as_i64().unwrap_or(W as i64).clamp(300, 640) as i32; ui.width.set(width); ui.panel.set_size_request(width, -1);
    let sc = ui.root.style_context(); for c in ["d-compact", "d-large"] { sc.remove_class(c); } match cfg["density"].as_str() { Some("compact") => sc.add_class("d-compact"), Some("large") => sc.add_class("d-large"), _ => {} }
    ui.stats.set_visible(cfg["stats"].as_bool().unwrap_or(true)); let notes = cfg["notifications"].as_bool().unwrap_or(true); ui.nh.set_visible(notes); ui.sw.set_visible(notes);
    for c in ui.cc.children() { ui.cc.remove(&c); } ui.updaters.borrow_mut().clear();
    let cols = match cfg["cols"].as_i64() { Some(c) if c > 0 => c.clamp(2, 6) as i32, _ => ((width - 40) / 115).clamp(2, 6) }; let items = cc_items(); // 0 or unset: columns follow the panel width
    let mut grid: Option<(gtk::Grid, i32, i32)> = None; // consecutive tiles share one grid
    for (id, size) in items.iter().cloned() {
        let units = cols * 2; let span = match size.as_str() { "xs" => 1, "m" => 4, "l" => 6, "xl" => units, _ => 2 }.min(units); // two grid units per column: XS is half a column, icon only
        if let Some(t) = TILES.iter().find(|t| t.0 == id) {
            let g = grid.get_or_insert_with(|| { let g = gtk::Grid::new(); g.set_column_spacing(10); g.set_row_spacing(10); g.set_column_homogeneous(true); (g, 0, 0) });
            if g.1 + span > units { g.1 = 0; g.2 += 1; }
            let b = tile(t.1, t.2, span > 2, size == "xs"); b.style_context().add_class(&format!("sz-{size}")); g.0.attach(&b, g.1, g.2, span, 1); g.1 += span; if g.1 >= units { g.1 = 0; g.2 += 1; }
            widget_menu(ui, &b, t.0);
            let (u, tid, sw) = (ui.clone(), t.0, t.3);
            if sw { set_tile(&b, tile_on(ui, tid)); let b2 = b.clone(); ui.updaters.borrow_mut().push(Rc::new({ let (u2, b3) = (ui.clone(), b.clone()); move || set_tile(&b3, tile_on(&u2, tid)) })); b.connect_clicked(move |b| { let on = b.style_context().has_class("on"); tile_click(&u, tid, on); set_tile(b, !on);
                let (u3, b4) = (u.clone(), b2.clone()); glib::timeout_add_local_once(Duration::from_millis(900), move || set_tile(&b4, tile_on(&u3, tid))); }); }
            else { b.connect_clicked(move |_| tile_click(&u, tid, false)); }
            continue;
        }
        if let Some((g, _, _)) = grid.take() { ui.cc.pack_start(&g, false, false, 0); }
        let row: Option<gtk::Widget> = match id.as_str() {
            "volume" | "brightness" | "mic" => {
                let (glyph, get, set): (&str, &'static str, &'static str) = match id.as_str() { "volume" => ("\u{F057E}", "pamixer --get-volume", "pamixer --set-volume"), "mic" => ("\u{F036C}", "pamixer --default-source --get-volume", "pamixer --default-source --set-volume"), _ => ("\u{F00E0}", "", "") };
                let (row, sc) = slider(glyph);
                if id == "brightness" {
                    ui.updaters.borrow_mut().push(Rc::new({ let sc = sc.clone(); move || { let (mx, now) = (sh("brightnessctl -c backlight max").parse::<f64>(), sh("brightnessctl -c backlight get").parse::<f64>()); if let (Ok(mx), Ok(now)) = (mx, now) { sc.set_value(now * 100.0 / mx); } else { sc.set_sensitive(false); } } }));
                    let u = ui.clone(); debounced(&sc, move || u.syncing.get(), |v| spawn(&format!("brightnessctl -c backlight set {}%", v.max(5))));
                } else {
                    ui.updaters.borrow_mut().push(Rc::new({ let sc = sc.clone(); move || { if let Ok(v) = sh(get).parse::<f64>() { sc.set_value(v); } } }));
                    let u = ui.clone(); debounced(&sc, move || u.syncing.get(), move |v| spawn(&format!("{set} {v}")));
                }
                Some(row.upcast())
            }
            "media" => {
                let card = gtk::Box::new(gtk::Orientation::Horizontal, 10); card.style_context().add_class("slider-row"); let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
                let (t, a) = (gtk::Label::new(None), gtk::Label::new(None)); t.set_xalign(0.0); a.set_xalign(0.0); t.set_ellipsize(gtk::pango::EllipsizeMode::End); a.set_ellipsize(gtk::pango::EllipsizeMode::End); t.style_context().add_class("nsum"); a.style_context().add_class("nmeta"); col.pack_start(&t, false, false, 0); col.pack_start(&a, false, false, 0);
                card.pack_start(&col, true, true, 0);
                for (g, cmd) in [("\u{F04AE}", "playerctl previous"), ("\u{F040A}", "playerctl play-pause"), ("\u{F04AD}", "playerctl next")] { let b = gtk::Button::new(); let l = gtk::Label::new(None); l.set_markup(&icons::markup(g)); b.add(&l); b.set_can_focus(false); b.connect_clicked(move |_| spawn(cmd)); card.pack_start(&b, false, false, 0); }
                card.set_no_show_all(true); let c2 = card.clone();
                ui.updaters.borrow_mut().push(Rc::new(move || { let m = sh("playerctl metadata --format '{{title}}|{{artist}}' 2>/dev/null"); let (ti, ar) = m.split_once('|').unwrap_or(("", "")); t.set_text(ti); a.set_text(ar); if ti.is_empty() { c2.hide() } else { c2.show_all() } }));
                Some(card.upcast())
            }
            _ => None };
        if let Some(row) = row { row.style_context().add_class(&format!("sz-{size}")); let ev = gtk::EventBox::new(); ev.add(&row); ev.set_visible_window(false); widget_menu(ui, &ev, &id); ui.cc.pack_start(&ev, false, false, 0); }
    }
    if let Some((g, _, _)) = grid.take() { ui.cc.pack_start(&g, false, false, 0); }
    // "+ Add widget": lists whatever is not on the panel yet
    let missing: Vec<(&str, String)> = TILES.iter().map(|t| (t.0, t.2.to_string())).chain(SLIDERS.iter().map(|t| (t.0, t.1.to_string()))).filter(|m| !items.iter().any(|i| i.0 == m.0)).collect();
    if !missing.is_empty() { let add = gtk::Button::with_label("+  Add widget"); add.style_context().add_class("addw"); add.set_can_focus(false); let u = ui.clone();
        add.connect_clicked(move |b| { let menu = gtk::Menu::new(); for (id, name) in &missing { let it = gtk::MenuItem::with_label(name); let (u2, id2) = (u.clone(), id.to_string()); it.connect_activate(move |_| { let mut l = cc_items(); l.push((id2.clone(), "s".into())); save_items(&l); rebuild(&u2); }); menu.append(&it); } menu.show_all(); menu.popup_at_widget(b, gdk::Gravity::SouthWest, gdk::Gravity::NorthWest, None); });
        ui.cc.pack_start(&add, false, false, 0); }
    ui.cc.show_all();
}
fn tile(glyph: &str, label: &str, wide: bool, icon_only: bool) -> gtk::Button {
    let b = gtk::Button::new(); b.style_context().add_class("tile"); let bx = gtk::Box::new(if wide { gtk::Orientation::Horizontal } else { gtk::Orientation::Vertical }, if wide { 10 } else { 4 }); if wide { bx.set_halign(gtk::Align::Start); }
    let g = gtk::Label::new(None); g.set_markup(&icons::markup(glyph)); g.style_context().add_class("glyph"); let l = gtk::Label::new(Some(label)); bx.pack_start(&g, false, false, 0); bx.pack_start(&l, false, false, 0); b.add(&bx); if icon_only { l.set_no_show_all(true); l.hide(); b.set_tooltip_text(Some(label)); } b
}
fn slider(glyph: &str) -> (gtk::Box, gtk::Scale) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12); row.style_context().add_class("slider-row");
    let g = gtk::Label::new(None); g.set_markup(&icons::markup(glyph)); g.style_context().add_class("glyph"); let s = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 1.0); s.set_draw_value(false);
    row.pack_start(&g, false, false, 0); row.pack_start(&s, true, true, 0); (row, s)
}
fn debounced(s: &gtk::Scale, syncing_get: impl Fn() -> bool + 'static, f: impl Fn(i32) + 'static) {
    let timer: Rc<RefCell<Option<glib::SourceId>>> = Rc::new(RefCell::new(None)); let f = Rc::new(f);
    s.connect_value_changed(move |s| { if syncing_get() { return; } if let Some(id) = timer.borrow_mut().take() { id.remove(); } let (v, f, t) = (s.value() as i32, f.clone(), timer.clone());
        *timer.borrow_mut() = Some(glib::timeout_add_local_once(Duration::from_millis(60), move || { t.borrow_mut().take(); f(v); })); });
}

fn css() -> String {
    let a = opacity(); let st = settings(); let light = st["scheme"].as_str() == Some("light"); let acc = st["accent"].as_str().unwrap_or("#6750a4").to_string();
    // same family as the top bar: translucent surface + hairline border
    let (bg, fg, dim, sub, tint, hover, accl) = if light { (format!("rgba({},{a:.2})", surf(true)), "#1d1b20", "#625b71", "#49454f", "rgba(0,0,0,.05)", "rgba(0,0,0,.07)", acc.clone()) }
        else { (format!("rgba({},{a:.2})", surf(false)), "#e6e0e9", "#938f99", "#cac4d0", "rgba(255,255,255,.07)", "rgba(255,255,255,.09)", mix(&acc, "#ffffff", 0.6)) };
    // each surface has its own opacity (Glass & blur), falling back to the notification one
    let (osd_a, cc_a) = (st["osd_opacity"].as_f64().unwrap_or(a), st["cc_opacity"].as_f64().unwrap_or(a)); let rgba = |al: f64| format!("rgba({},{al:.2})", surf(light));
    let (bg_osd, bg_cc) = (rgba(osd_a), rgba(cc_a));
    let line = if light { "rgba(0,0,0,.10)" } else { "rgba(255,255,255,.08)" }; let trough = if light { "rgba(0,0,0,.14)" } else { "rgba(255,255,255,.14)" };
    format!("* {{ font-family: \"{}\", \"JetBrainsMono Nerd Font\"; font-size: 13px; color: {fg}; text-shadow: none; box-shadow: none; -gtk-icon-shadow: none; }} window {{ background: transparent; }} \
      #panel {{ background: {bg_cc}; border-radius: 24px; border: 1px solid {line}; padding: 16px; }} \
      #toast .ncard {{ background: {bg}; border-radius: 18px; border: 1px solid {line}; padding: 12px 14px; }} \
      #panel .ncard {{ background: {tint}; border-radius: 16px; padding: 10px 12px; }} .ncard.crit {{ border: 1px solid #d93025; }} \
      #toast .ncard.ns-macos {{ border-radius: 20px; padding: 14px 16px; }} .ns-macos .nsum {{ font-size: 13px; }} .ns-macos .nmeta {{ font-size: 10px; }} .ns-macos .nicon {{ border-radius: 9px; }} \
      #toast .ncard.ns-material {{ border-radius: 28px; padding: 14px 18px; background: {tint}; border: none; }} .ns-material .nicon {{ background: {accl}; border-radius: 999px; padding: 8px; }} .ns-material .nsum {{ font-size: 15px; }} \
      #toast .ncard.ns-compact {{ border-radius: 999px; padding: 6px 16px; }} .ns-compact .nsum {{ font-size: 13px; }} \
      #toast .ncard.ns-bar {{ border-radius: 8px; border: none; border-left: 5px solid {accl}; padding: 12px 14px; }} .nshot {{ border-radius: 10px; }} \
      .nsum {{ font-weight: bold; }} .nmeta {{ color: {dim}; font-size: 11px; }} .nbody {{ color: {sub}; }} \
      .clock {{ font-size: 34px; font-weight: bold; }} .date {{ color: {sub}; }} .section {{ font-weight: bold; font-size: 14px; }} .stats {{ color: {sub}; font-size: 12px; }} \
      button {{ background: transparent; border: none; border-radius: 14px; padding: 4px 8px; min-height: 0; min-width: 0; }} button:hover {{ background: {hover}; }} \
      .tile {{ background: {tint}; border-radius: 18px; padding: 12px 8px; }} #panel.d-compact .tile {{ padding: 7px 6px; border-radius: 14px; }} #panel.d-large .tile {{ padding: 20px 10px; border-radius: 22px; }} #panel.d-compact .slider-row {{ padding: 6px 12px; }} #panel.d-large .slider-row {{ padding: 16px 16px; }} .tile.on {{ background: {acc}; }} .tile.sz-xs {{ padding: 5px 4px; border-radius: 12px; }} .tile.sz-xl, .tile.sz-l {{ padding: 16px 12px; }} .slider-row.sz-xs {{ padding: 4px 10px; }} .slider-row.sz-l, .slider-row.sz-xl {{ padding: 18px 16px; }} .addw {{ background: {tint}; border-radius: 14px; padding: 8px; color: {sub}; }} .tile.on label {{ color: #ffffff; }} .glyph {{ font-size: 18px; }} \
      scale trough {{ background: {trough}; border-radius: 8px; min-height: 10px; border: none; }} scale highlight {{ background: {accl}; border-radius: 8px; border: none; }} \
      scale slider {{ background: {}; border-radius: 12px; min-width: 20px; min-height: 20px; margin: -6px; border: none; }} \
      .slider-row {{ background: {tint}; border-radius: 18px; padding: 10px 14px; }} .empty {{ color: {dim}; padding: 24px; }} \
      #osd {{ background: {bg_osd}; border-radius: 22px; border: 1px solid {line}; padding: 14px 22px; }} #osd .oglyph {{ font-size: 24px; }} #osd .opct {{ font-weight: bold; font-size: 14px; }} \
      progressbar {{ min-height: 8px; padding: 0; margin: 0; }} progressbar trough {{ background: {trough}; border-radius: 8px; min-height: 8px; min-width: 190px; border: none; padding: 0; }} progressbar progress {{ background: {accl}; border-radius: 8px; min-height: 8px; border: none; }} \
      #osd.osd-tahoe {{ border-radius: 26px; padding: 26px 34px 24px 34px; }} .oglyph-big {{ font-size: 64px; }} #osd .blk-on {{ background: {fg}; border-radius: 2px; }} #osd .blk-off {{ background: {trough}; border-radius: 2px; }} \
      #osd.osd-material {{ border-radius: 34px; padding: 18px 10px 12px 10px; }} #osd.osd-material progressbar trough {{ min-width: 44px; min-height: 190px; border-radius: 22px; }} #osd.osd-material progressbar progress {{ min-width: 44px; border-radius: 22px; background: {accl}; }} \
      .oglyph-tonal {{ font-size: 22px; background: {tint}; border-radius: 999px; padding: 10px 12px; }} #osd.osd-card {{ border-radius: 28px; padding: 18px 22px; }} #osd.osd-card progressbar trough {{ min-height: 14px; min-width: 280px; border-radius: 14px; }} #osd.osd-card progressbar progress {{ min-height: 14px; border-radius: 14px; }} .otitle {{ font-weight: bold; font-size: 15px; }} \
      #osd.osd-minimal {{ border-radius: 999px; padding: 8px 18px; }} \
      scrolledwindow, viewport {{ background: transparent; }}", font_family(), if light { "#ffffff" } else { "#ffffff" })
}
fn load_css() {
    thread_local! { static PROV: gtk::CssProvider = { let p = gtk::CssProvider::new(); gtk::StyleContext::add_provider_for_screen(&gdk::Screen::default().unwrap(), &p, gtk::STYLE_PROVIDER_PRIORITY_USER); p }; }
    PROV.with(|p| { let _ = p.load_from_data(css().as_bytes()); });
}

/// One on-screen-display look: macos (pill), tahoe (square with blocks), material (vertical pill), card (Material card) or minimal
fn build_osd(style: &str, glyph: &str, title: &str, ptxt: &str, frac: f64) -> gtk::Box {
    let lab = |t: &str, c: &str| { let l = gtk::Label::new(Some(t)); l.style_context().add_class(c); l };
    let gl = |c: &str| { let l = gtk::Label::new(None); l.set_markup(&icons::markup(glyph)); l.style_context().add_class(c); l };
    let bar = |vertical: bool| { let b = gtk::ProgressBar::new(); b.set_fraction(frac); if vertical { b.set_orientation(gtk::Orientation::Vertical); b.set_inverted(true); b.set_size_request(44, 190); } else { b.set_valign(gtk::Align::Center); } b };
    let root = match style {
        "tahoe" => { let r = gtk::Box::new(gtk::Orientation::Vertical, 14); let blocks = gtk::Box::new(gtk::Orientation::Horizontal, 3); blocks.set_halign(gtk::Align::Center); let on = (frac * 16.0).round() as i32;
            for i in 0..16 { let b = gtk::Box::new(gtk::Orientation::Horizontal, 0); b.set_size_request(9, 8); b.style_context().add_class(if i < on { "blk-on" } else { "blk-off" }); blocks.pack_start(&b, false, false, 0); }
            let big = gl("oglyph-big"); big.set_halign(gtk::Align::Center); big.set_margin_end(22); big.set_justify(gtk::Justification::Center); r.set_size_request(200, -1); r.pack_start(&big, false, false, 0); r.pack_start(&blocks, false, false, 0); r }
        "material" => { let r = gtk::Box::new(gtk::Orientation::Vertical, 12); r.pack_start(&lab(ptxt, "opct"), false, false, 0); r.pack_start(&bar(true), false, false, 0); r.pack_start(&gl("oglyph-tonal"), false, false, 0); r }
        "card" => { let r = gtk::Box::new(gtk::Orientation::Vertical, 12); let h = gtk::Box::new(gtk::Orientation::Horizontal, 12); let t = lab(title, "otitle"); t.set_xalign(0.0);
            h.pack_start(&gl("oglyph-tonal"), false, false, 0); h.pack_start(&t, true, true, 0); h.pack_end(&lab(ptxt, "opct"), false, false, 0); let b = bar(false); b.set_size_request(280, 14); r.pack_start(&h, false, false, 0); r.pack_start(&b, false, false, 0); r }
        "minimal" => { let r = gtk::Box::new(gtk::Orientation::Horizontal, 10); r.pack_start(&gl("oglyph"), false, false, 0); r.pack_start(&lab(ptxt, "opct"), false, false, 0); r }
        _ => { let r = gtk::Box::new(gtk::Orientation::Horizontal, 14); let b = bar(false); b.set_size_request(190, 8); let p = lab(ptxt, "opct"); p.set_width_chars(4); r.pack_start(&gl("oglyph"), false, false, 0); r.pack_start(&b, true, true, 0); r.pack_start(&p, false, false, 0); r } };
    root.set_widget_name("osd"); root.style_context().add_class(&format!("osd-{style}")); root
}
fn run_daemon() {
    gtk::init().expect("gtk"); let (tx, rx) = mpsc::channel();
    let conn = match Builder::session().and_then(|b| b.name("org.freedesktop.Notifications")).and_then(|b| b.name("local.rsnotify"))
        .and_then(|b| b.serve_at("/org/freedesktop/Notifications", Server { tx: tx.clone(), next: Arc::new(AtomicU32::new(1)) })).and_then(|b| b.serve_at("/local/rsnotify", Ctl { tx })).and_then(|b| b.build()) {
        Ok(c) => c, Err(e) => { eprintln!("rsnotify: cannot own org.freedesktop.Notifications (is mako still running?): {e}"); std::process::exit(1); } };
    load_css();
    // volume / brightness / keyboard-light HUD: five looks (Niriel > Notifications > On-screen display), rebuilt on every show so a changed style applies at once
    let osd = layer("osd"); osd.set_exclusive_zone(-1); osd.set_opacity(0.0);
    let osd_state = Rc::new(Cell::new(0u32)); // generation counter: only the newest event may hide the HUD
    let show_osd = { let (osd, gen) = (osd.clone(), osd_state.clone()); move |kind: String, v: i32, muted: bool| {
        let st = settings(); if st[format!("osd_{}", if kind == "volume" || kind == "kbd" { kind.as_str() } else { "brightness" })].as_bool() == Some(false) { return; }
        let style = st["osd_style"].as_str().unwrap_or("macos").to_string(); let pos = st["osd_pos"].as_str().filter(|p| *p != "auto").unwrap_or(match style.as_str() { "material" => "right", "card" => "top", _ => "bottom" }).to_string();
        let pct = v.clamp(0, 100); let g = match (kind.as_str(), muted) { ("volume", true) => "\u{F075F}", ("volume", _) => if pct < 34 { "\u{F057F}" } else if pct < 67 { "\u{F0580}" } else { "\u{F057E}" }, ("kbd", _) => "\u{F030C}", _ => "\u{F00E0}" };
        let title = match kind.as_str() { "volume" => "Volume", "kbd" => "Keyboard backlight", _ => "Brightness" };
        let ptxt = if muted { "Muted".to_string() } else { format!("{pct}%") }; let frac = if muted { 0.0 } else { pct as f64 / 100.0 };
        if let Some(c) = osd.child() { osd.remove(&c); }
        let root = build_osd(&style, g, title, &ptxt, frac); osd.add(&root);
        for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] { osd.set_anchor(e, false); }
        match pos.as_str() { "top" => { osd.set_anchor(Edge::Top, true); osd.set_layer_shell_margin(Edge::Top, 24); } "left" => { osd.set_anchor(Edge::Left, true); osd.set_layer_shell_margin(Edge::Left, 28); }
            "right" => { osd.set_anchor(Edge::Right, true); osd.set_layer_shell_margin(Edge::Right, 28); } "center" => {} _ => { osd.set_anchor(Edge::Bottom, true); osd.set_layer_shell_margin(Edge::Bottom, 96); } }
        load_css(); let n = gen.get() + 1; gen.set(n); osd.show_all();
        let hold = (st["osd_time"].as_f64().unwrap_or(1.5) * 1000.0) as u64; let (w1, g1) = (osd.clone(), gen.clone());
        glib::timeout_add_local(Duration::from_millis(16), { let w = w1.clone(); move || { let o = w.opacity() + 0.12; w.set_opacity(o.min(1.0)); if o >= 1.0 { glib::ControlFlow::Break } else { glib::ControlFlow::Continue } } });
        glib::timeout_add_local_once(Duration::from_millis(hold), move || { if g1.get() != n { return; }
            let (w2, g2) = (w1.clone(), g1.clone()); glib::timeout_add_local(Duration::from_millis(16), move || { if g2.get() != n { return glib::ControlFlow::Break; } let o = w2.opacity() - 0.08; w2.set_opacity(o.max(0.0)); if o <= 0.0 { w2.hide(); glib::ControlFlow::Break } else { glib::ControlFlow::Continue } }); });
    } };

    let catcher = layer("controlcenter-catcher"); catcher.set_exclusive_zone(-1); for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] { catcher.set_anchor(e, true); } catcher.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    let panel = layer("controlcenter"); for e in [Edge::Top, Edge::Bottom, Edge::Right] { panel.set_anchor(e, true); }
    panel.set_layer_shell_margin(Edge::Top, TOP); panel.set_layer_shell_margin(Edge::Bottom, GAP); panel.set_layer_shell_margin(Edge::Right, HIDDEN); panel.set_keyboard_mode(KeyboardMode::OnDemand); panel.set_size_request(W, -1);
    let root = gtk::Box::new(gtk::Orientation::Vertical, 12); root.set_widget_name("panel"); panel.add(&root);

    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8); let hv = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let clock = gtk::Label::new(None); clock.set_xalign(0.0); clock.style_context().add_class("clock"); let date = gtk::Label::new(None); date.set_xalign(0.0); date.style_context().add_class("date"); hv.pack_start(&clock, false, false, 0); hv.pack_start(&date, false, false, 0);
    let gb = |g: &str| { let b = gtk::Button::new(); let l = gtk::Label::new(None); l.set_markup(&icons::markup(g)); b.add(&l); b }; let (set_b, pow_b) = (gb("\u{F0493}"), gb("\u{F0425}")); for b in [&set_b, &pow_b] { b.set_can_focus(false); b.style_context().add_class("glyph"); b.set_valign(gtk::Align::Start); }
    head.pack_start(&hv, true, true, 0); head.pack_end(&pow_b, false, false, 0); head.pack_end(&set_b, false, false, 0); root.pack_start(&head, false, false, 0);
    let stats = gtk::Label::new(None); stats.set_xalign(0.0); stats.style_context().add_class("stats"); root.pack_start(&stats, false, false, 0);

    let cc = gtk::Box::new(gtk::Orientation::Vertical, 12); root.pack_start(&cc, false, false, 0);

    let nh = gtk::Box::new(gtk::Orientation::Horizontal, 8); let ttl = gtk::Label::new(Some("Notifications")); ttl.style_context().add_class("section"); let count = gtk::Label::new(None); count.style_context().add_class("nmeta");
    let clear = gtk::Button::with_label("Clear all"); nh.pack_start(&ttl, false, false, 0); nh.pack_start(&count, false, false, 0); nh.pack_end(&clear, false, false, 0); root.pack_start(&nh, false, false, 0);
    let list = gtk::Box::new(gtk::Orientation::Vertical, 8); let empty = gtk::Label::new(Some("No notifications")); empty.style_context().add_class("empty"); empty.set_no_show_all(true);
    let inner = gtk::Box::new(gtk::Orientation::Vertical, 0); inner.pack_start(&list, false, false, 0); inner.pack_start(&empty, false, false, 0);
    let sw = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build(); sw.add(&inner); root.pack_start(&sw, true, true, 0);

    let ui = Rc::new(Ui { conn, hist: Default::default(), toasts: Default::default(), dnd: Cell::new(false), open: Cell::new(false), panel: panel.clone(), catcher: catcher.clone(), list, empty, count,
        syncing: Cell::new(false), clock, date, stats, cpu: RefCell::new((0, 0)), root: root.clone(), cc, nh, sw, width: Cell::new(W), updaters: Default::default() });

    { let u = ui.clone(); catcher.connect_button_press_event(move |_, _| { if u.open.get() { toggle(&u); } glib::Propagation::Stop }); }
    { let u = ui.clone(); panel.connect_key_press_event(move |_, e| { if e.keyval() == gdk::keys::constants::Escape && u.open.get() { toggle(&u); } glib::Propagation::Proceed }); }
    { let u = ui.clone(); set_b.connect_clicked(move |_| { toggle(&u); spawn("nirisettings"); }); }
    { let u = ui.clone(); pow_b.connect_clicked(move |_| { toggle(&u); spawn("powermenu"); }); }
    { let u = ui.clone(); clear.connect_clicked(move |_| { let ids: Vec<u32> = u.hist.borrow().iter().map(|n| n.id).collect(); u.hist.borrow_mut().clear(); for id in ids { emit(&u.conn, "NotificationClosed", &(id, 2)); } render_list(&u); }); }

    let _ = icon_image("", 32, ""); // load the icon theme now: doing it on the first open made the panel appear ~1s late
    glib::timeout_add_local(Duration::from_millis(200), move || {
        while let Ok(ev) = rx.try_recv() { match ev {
            Ev::Notify(n) => on_notify(&ui, n),
            Ev::Close(id) => { remove_toast(&ui, id); ui.hist.borrow_mut().retain(|n| n.id != id); if ui.open.get() { render_list(&ui); } emit(&ui.conn, "NotificationClosed", &(id, 3)); }
            Ev::Osd(k, v, m) => show_osd(k, v, m),
            Ev::Toggle => toggle(&ui) } }
        glib::ControlFlow::Continue });
    gtk::main();
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("toggle") {
        match Connection::session().and_then(|c| c.call_method(Some("local.rsnotify"), "/local/rsnotify", Some("local.rsnotify.Control"), "Toggle", &())) {
            Ok(_) => {} Err(e) => { eprintln!("rsnotify daemon is not running: {e}"); std::process::exit(1); } }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("osd") {
        let a: Vec<String> = std::env::args().skip(2).collect(); let (k, v) = (a.get(0).cloned().unwrap_or_default(), a.get(1).and_then(|x| x.parse::<i32>().ok()).unwrap_or(0)); let m = a.get(2).map(|x| x == "muted" || x == "true").unwrap_or(false);
        let _ = Connection::session().and_then(|c| c.call_method(Some("local.rsnotify"), "/local/rsnotify", Some("local.rsnotify.Control"), "Osd", &(k, v, m))); return;
    }
    run_daemon();
}
