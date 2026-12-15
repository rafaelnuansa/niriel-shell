//! Native Rust top bar (GTK3 + layer-shell). Same layout/style as the waybar config:
//! reads ~/.config/waybar/config.jsonc and style.css, so niri settings drives it too.
use gtk::prelude::*;
use gtk_layer_shell::LayerShell;
use serde_json::Value;
use std::process::{Command, Stdio};
#[path = "../tray.rs"]
mod tray;
#[path = "../icons.rs"]
mod icons;
#[path = "../traymenu.rs"]
mod traymenu;
/// set a module label, swapping icon glyphs for Material Symbols when chosen
fn put(l: &gtk::Label, s: &str) {
    let img = l.parent().and_then(|p| p.downcast::<gtk::Box>().ok()).and_then(|b| b.children().into_iter().next()).and_then(|w| w.downcast::<gtk::Image>().ok());
    if let Some(n) = icons::override_for(&l.widget_name()) { if let Some(i) = &img { i.set_visible(false); } l.set_markup(&icons::with_override(&n, s)); l.set_visible(true); return; }
    match img {
        Some(img) if icons::themed() => { let (n, rest) = icons::split(s); img.set_visible(n.is_some()); if let Some(n) = n { img.set_from_icon_name(Some(n), gtk::IconSize::Menu); } l.set_markup(&icons::markup(rest)); l.set_visible(!rest.is_empty() || n.is_none()); }
        _ => l.set_markup(&icons::markup(s)),
    }
}
fn home() -> String { std::env::var("HOME").unwrap_or_default() }

fn sh(cmd: &str) -> String {
    Command::new("sh").arg("-c").arg(cmd).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}
fn spawn(cmd: &str) {
    let _ = Command::new("sh").arg("-c").arg(cmd).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}
fn niri_json(args: &str) -> Value { serde_json::from_str(&sh(&format!("niri msg --json {args}"))).unwrap_or(Value::Null) }

fn load_cfg() -> Value {
    let txt = std::fs::read_to_string(format!("{}/.config/waybar/config.jsonc", home())).unwrap_or_default();
    let clean: String = txt.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
    serde_json::from_str(&clean).unwrap_or(Value::Null)
}

fn set_classes(w: &impl IsA<gtk::Widget>, classes: &[String], prev: &mut Vec<String>) {
    let ctx = w.style_context();
    for c in prev.iter() { ctx.remove_class(c); }
    for c in classes { ctx.add_class(c); }
    *prev = classes.to_vec();
}


const ADDABLE: &[(&str, &str)] = &[("custom/distro", "App launcher"), ("niri/workspaces", "Workspaces"), ("niri/window", "Window title"), ("clock", "Clock"), ("custom/display", "Display"), ("tray", "System tray"), ("bluetooth", "Bluetooth"), ("pulseaudio", "Volume"), ("backlight", "Brightness"),
    ("network", "Wi-Fi"), ("cpu", "CPU usage"), ("memory", "Memory usage"), ("temperature", "Temperature"), ("idle_inhibitor", "Keep awake"), ("custom/battery", "Battery"), ("custom/notify", "Control center"), ("custom/power", "Power button"),
    ("custom/media", "Now playing"), ("custom/disk", "Disk usage"), ("custom/netspeed", "Network speed"), ("custom/nightlight", "Night light"), ("custom/screenshot", "Screenshot"), ("custom/colorpicker", "Colour picker")];
fn bar_bottom() -> bool { std::fs::read_to_string(cfg_path()).map(|t| t.contains("\"position\": \"bottom\"")).unwrap_or(false) }
fn set_bar_position(pos: &str) {
    let t = std::fs::read_to_string(cfg_path()).unwrap_or_default(); let (a, b) = (if pos == "bottom" { "top" } else { "bottom" }, pos);
    let _ = std::fs::write(cfg_path(), t.replacen(&format!("\"position\": \"{a}\""), &format!("\"position\": \"{b}\""), 1)); spawn("bar-run");
}
fn edit_marker() -> String { format!("{}/.cache/niri-rust/bar-edit", home()) }
fn cfg_path() -> String { format!("{}/.config/waybar/config.jsonc", home()) }
fn secs() -> [&'static str; 3] { ["left", "center", "right"] }
fn array_span(t: &str, sec: &str) -> Option<(usize, usize)> { let k = t.find(&format!("\"modules-{sec}\""))?; let a = k + t[k..].find('[')?; let b = a + t[a..].find(']')?; Some((a + 1, b)) }
fn read_layout() -> [Vec<String>; 3] { let t = std::fs::read_to_string(cfg_path()).unwrap_or_default(); let mut out: [Vec<String>; 3] = Default::default();
    for (i, sec) in secs().iter().enumerate() { if let Some((a, b)) = array_span(&t, sec) { out[i] = t[a..b].split('"').enumerate().filter(|(n, _)| n % 2 == 1).map(|(_, x)| x.to_string()).collect(); } } out }
/// rewrite the three module arrays in config.jsonc and restart the bar (edit mode stays on)
fn edit_layout(f: impl FnOnce(&mut [Vec<String>; 3])) {
    let mut lay = read_layout(); f(&mut lay); let mut t = std::fs::read_to_string(cfg_path()).unwrap_or_default();
    for (i, sec) in secs().iter().enumerate().rev() { if let Some((a, b)) = array_span(&t, sec) { let body = lay[i].iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", "); t.replace_range(a..b, &body); } }
    let _ = std::fs::write(cfg_path(), t); spawn("bar-run");
}
fn overflow_menu(anchor: &gtk::EventBox, labels: Vec<String>, cb: std::rc::Rc<dyn Fn(i32)>) {
    let entries = labels.iter().enumerate().map(|(i, l)| traymenu::Entry { id: i as i32, label: l.clone(), enabled: true, sep: false, check: None, icon: String::new(), kids: vec![] }).collect::<Vec<_>>();
    OVERFLOW.with(|o| *o.borrow_mut() = Some((vec![None; labels.len()], cb))); show_tray_menu(anchor, "__overflow".into(), entries);
}
fn edit_menu(anchor: &gtk::EventBox, id: String) {
    let labels = ["Move left", "Move right", "Move to left section", "Move to center section", "Move to right section", "Change icon…", "Remove from bar"].map(String::from).to_vec();
    overflow_menu(anchor, labels, std::rc::Rc::new(move |i| { let id = id.clone(); match i {
        0 | 1 => edit_layout(|l| for sec in l.iter_mut() { if let Some(p) = sec.iter().position(|x| *x == id) { let q = if i == 0 { p.saturating_sub(1) } else { (p + 1).min(sec.len() - 1) }; sec.swap(p, q); } }),
        2 | 3 | 4 => edit_layout(|l| { for sec in l.iter_mut() { sec.retain(|x| *x != id); } l[(i - 2) as usize].push(id); }),
        5 => spawn(&format!("wbpanel iconpick {id}")),
        _ => edit_layout(|l| for sec in l.iter_mut() { sec.retain(|x| *x != id); }) } }));
}
fn add_menu(anchor: &gtk::EventBox) {
    let used: Vec<String> = read_layout().iter().flatten().cloned().collect(); let free: Vec<(&str, &str)> = ADDABLE.iter().filter(|(i, _)| !used.iter().any(|u| u == i)).cloned().collect();
    if free.is_empty() { return; }
    let ids: Vec<String> = free.iter().map(|f| f.0.to_string()).collect();
    overflow_menu(anchor, free.iter().map(|f| f.1.to_string()).collect(), std::rc::Rc::new(move |i| { let id = ids[i as usize].clone(); edit_layout(move |l| l[2].push(id)); }));
}
fn edit_toolbar() -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 0); bar.set_widget_name("editbar");
    let mk = |t: &str| { let eb = gtk::EventBox::new(); eb.add(&gtk::Label::new(Some(t))); eb.add_events(gdk::EventMask::BUTTON_PRESS_MASK); eb };
    let title = gtk::Label::new(Some("Editing")); bar.pack_start(&title, false, false, 0);
    let grip = mk("⠿ Bar"); grip.set_tooltip_text(Some("Drag the bar up or down to move it to the top or the bottom of the screen"));
    grip.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::BUTTON_RELEASE_MASK | gdk::EventMask::BUTTON1_MOTION_MASK);
    grip.connect_button_press_event(|_, _| glib::Propagation::Stop);
    grip.connect_button_release_event(|g, e| { let h = g.display().monitor(0).map(|m| m.geometry().height()).unwrap_or(1080) as f64; set_bar_position(if e.root().1 > h / 2.0 { "bottom" } else { "top" }); glib::Propagation::Stop });
    bar.pack_start(&grip, false, false, 0);
    let (add, done) = (mk("+ Add"), mk("✓ Done")); add.connect_button_press_event(|eb, _| { add_menu(eb); glib::Propagation::Stop });
    done.connect_button_press_event(|_, _| { let _ = std::fs::remove_file(edit_marker()); spawn("bar-run"); glib::Propagation::Stop });
    bar.pack_start(&add, false, false, 0); bar.pack_start(&done, false, false, 0); bar
}
fn setting(k: &str) -> Value { serde_json::from_str::<Value>(&std::fs::read_to_string(format!("{}/.config/nirisettings/settings.json", home())).unwrap_or_default()).map(|v| v[k].clone()).unwrap_or(Value::Null) }
/// battery drawn with the percentage inside (state: 0 normal, 1 low, 2 charging)
fn draw_battery(w: &gtk::DrawingArea, cr: &gtk::cairo::Context, (pct, state): (i32, u8)) {
    let c = w.style_context().color(gtk::StateFlags::NORMAL); let (bw, bh) = (28.0, 15.0); let y = (w.allocated_height() as f64 - bh) / 2.0;
    let rr = |cr: &gtk::cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64| { cr.new_sub_path(); cr.arc(x + w - r, y + r, r, -1.5708, 0.0); cr.arc(x + w - r, y + h - r, r, 0.0, 1.5708); cr.arc(x + r, y + h - r, r, 1.5708, 3.1416); cr.arc(x + r, y + r, r, 3.1416, 4.7124); cr.close_path(); };
    let fillc = match state { 2 => (0.65, 0.89, 0.63), 1 => (0.95, 0.47, 0.47), _ => (c.red(), c.green(), c.blue()) };
    cr.set_line_width(1.2); rr(cr, 0.8, y + 0.6, bw, bh - 1.2, 4.0); cr.set_source_rgba(c.red(), c.green(), c.blue(), 0.8); let _ = cr.stroke();
    rr(cr, bw + 1.8, y + 4.5, 2.2, 6.0, 1.0); let _ = cr.fill();
    let fw = ((bw - 3.0) * pct.clamp(0, 100) as f64 / 100.0).max(0.0);
    cr.save().ok(); rr(cr, 2.2, y + 2.0, bw - 3.0, bh - 4.0, 2.6); cr.clip(); cr.set_source_rgb(fillc.0, fillc.1, fillc.2); cr.rectangle(2.2, y, fw, bh); let _ = cr.fill(); cr.restore().ok();
    cr.select_font_face("sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Bold); cr.set_font_size(9.5);
    let t = format!("{pct}"); let e = cr.text_extents(&t).unwrap(); let (tx, ty) = (1.0 + (bw - e.width()) / 2.0 - e.x_bearing(), y + (bh + e.height()) / 2.0);
    cr.save().ok(); cr.rectangle(0.0, 0.0, 2.2 + fw, 100.0); cr.clip(); cr.set_source_rgb(0.08, 0.07, 0.09); cr.move_to(tx, ty); let _ = cr.show_text(&t); cr.restore().ok();
    cr.save().ok(); cr.rectangle(2.2 + fw, 0.0, 100.0, 100.0); cr.clip(); cr.set_source_rgb(c.red(), c.green(), c.blue()); cr.move_to(tx, ty); let _ = cr.show_text(&t); cr.restore().ok();
}
/// Mark the module "active" while the popup it opened (wbpanel / control center) is still on screen.
fn track_open(eb: &gtk::EventBox, cmd: &str) {
    let uid = std::fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m)).unwrap_or(1000);
    let marker = if cmd.contains("rsnotify") { Some(format!("/run/user/{uid}/rsnotify.open")) } else { None };
    if marker.is_none() && !(cmd.starts_with("wbpanel") || cmd.starts_with("wbmenu")) { return; }
    let (eb, pid) = (eb.clone(), format!("/run/user/{uid}/wbpanel.pid")); let ctx = eb.style_context();
    let was_open = marker.as_ref().map(|m| std::path::Path::new(m).exists()).unwrap_or(false);
    let was_panel = std::fs::read_to_string(&pid).ok().and_then(|p| p.trim().parse::<u32>().ok()).map(|p| std::path::Path::new(&format!("/proc/{p}")).exists()).unwrap_or(false);
    if was_open || was_panel { ctx.remove_class("active"); return; } // this click closes it
    let mut ticks = 0;
    glib::timeout_add_local(std::time::Duration::from_millis(300), move || {
        ticks += 1;
        let alive = match &marker { Some(m) => std::path::Path::new(m).exists(), None => std::fs::read_to_string(&pid).ok().and_then(|p| p.trim().parse::<u32>().ok()).map(|p| std::fs::read_to_string(format!("/proc/{p}/cmdline")).map(|c| c.contains("wbpanel")).unwrap_or(false)).unwrap_or(false) };
        if ticks == 1 || alive { ctx.add_class("active"); }
        if ticks > 8 && !alive { ctx.remove_class("active"); return glib::ControlFlow::Break; }
        glib::ControlFlow::Continue
    });
}
fn module_box(id: &str, conf: &Value) -> (gtk::EventBox, gtk::Label) {
    let base = id.split('#').next().unwrap_or(id);
    let eb = gtk::EventBox::new();
    eb.set_widget_name(&base.replace('/', "-").replace("niri-", ""));
    let lbl = gtk::Label::new(None); lbl.set_widget_name(base);
    // GtkEventBox ignores CSS padding, so the "padding: 0 8px" of the pills is applied as label margins (not on spacers/separators)
    if !base.starts_with("custom/spacer") && base != "custom/sep" { lbl.set_margin_start(8); lbl.set_margin_end(8); }
    let hb = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let img = gtk::Image::new(); img.set_no_show_all(true); img.set_margin_start(8); img.set_pixel_size(if base == "custom/distro" { setting("distro_size").as_i64().unwrap_or(16) as i32 } else { 16 }); img.set_widget_name("baricon"); hb.pack_start(&img, false, false, 0);
    if icons::themed() && !base.starts_with("custom/spacer") && base != "custom/sep" { lbl.set_margin_start(4); lbl.set_margin_end(0); hb.set_margin_end(8); } else if icons::themed() { img.set_margin_start(0); }
    hb.pack_start(&lbl, false, false, 0); eb.add(&hb);
    eb.add_events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::SCROLL_MASK);
    let conf2 = conf.clone();
    eb.connect_button_press_event(move |eb, e| {
        let key = match e.button() { 1 => "on-click", 2 => "on-click-middle", 3 => "on-click-right", _ => "" };
        if let Some(c) = conf2.get(key).and_then(|v| v.as_str()) { spawn(c); track_open(eb, c); }
        glib::Propagation::Stop
    });
    let conf3 = conf.clone();
    let is_vol = base == "pulseaudio";
    eb.connect_scroll_event(move |_, e| {
        let up = e.direction() == gdk::ScrollDirection::Up || (e.direction() == gdk::ScrollDirection::Smooth && e.delta().1 < 0.0);
        let key = if up { "on-scroll-up" } else { "on-scroll-down" };
        if let Some(c) = conf3.get(key).and_then(|v| v.as_str()) { spawn(c); }
        else if is_vol { spawn(&format!("pamixer {} {}", if up { "-i" } else { "-d" }, conf3.get("scroll-step").and_then(|v| v.as_i64()).unwrap_or(3))); }
        glib::Propagation::Stop
    });
    (eb, lbl)
}

/// One `niri msg event-stream` listener for the whole bar: modules refresh when niri reports a change instead of polling it every second.
static NIRI_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn on_niri(mut f: impl FnMut() + 'static) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { std::thread::spawn(|| loop {
        if let Ok(mut c) = Command::new("niri").args(["msg", "--json", "event-stream"]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
            if let Some(o) = c.stdout.take() { for _ in std::io::BufRead::lines(std::io::BufReader::new(o)) { NIRI_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed); } }
            let _ = c.wait();
        }
        std::thread::sleep(std::time::Duration::from_secs(2)); // niri restarted or not up yet
    }); });
    f(); let mut seen = NIRI_GEN.load(std::sync::atomic::Ordering::Relaxed);
    glib::timeout_add_local(std::time::Duration::from_millis(250), move || { let g = NIRI_GEN.load(std::sync::atomic::Ordering::Relaxed); if g != seen { seen = g; f(); } glib::ControlFlow::Continue });
}
fn every(sec: u32, mut f: impl FnMut() + 'static) { f(); glib::timeout_add_seconds_local(sec, move || { f(); glib::ControlFlow::Continue }); }

fn cpu_pct(prev: &mut (u64, u64)) -> f64 {
    let s = std::fs::read_to_string("/proc/stat").unwrap_or_default();
    let v: Vec<u64> = s.lines().next().unwrap_or("").split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
    if v.len() < 5 { return 0.0; }
    let total: u64 = v.iter().sum(); let idle = v[3] + v[4];
    let (dt, di) = (total.saturating_sub(prev.0), idle.saturating_sub(prev.1)); *prev = (total, idle);
    if dt == 0 { 0.0 } else { 100.0 * (dt - di) as f64 / dt as f64 }
}
fn mem_pct() -> (f64, f64, f64) {
    let s = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let get = |k: &str| s.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0);
    let (t, a) = (get("MemTotal:"), get("MemAvailable:")); (100.0 * (t - a) / t.max(1.0), (t - a) / 1048576.0, t / 1048576.0)
}


/// Our own tray context menu: a glass card under the bar (same look as the dropdown panels), with submenus and checkmarks.
fn show_tray_menu(anchor: &gtk::EventBox, key: String, entries: Vec<traymenu::Entry>) {
    let st: Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/.config/nirisettings/settings.json", home())).unwrap_or_default()).unwrap_or(Value::Null);
    let (light, acc) = (st["scheme"].as_str() == Some("light"), st["accent"].as_str().unwrap_or("#6750a4").to_string());
    let (bg, fg, dim, line) = if light { ("rgba(254,247,255,0.93)", "#1d1b20", "rgba(29,27,32,0.55)", "rgba(0,0,0,0.10)") } else { ("rgba(32,30,36,0.90)", "#e6e0e9", "rgba(230,224,233,0.55)", "rgba(255,255,255,0.10)") };
    let css = gtk::CssProvider::new(); let _ = css.load_from_data(format!("window {{ background: transparent; }} #tmenu {{ background: {bg}; border-radius: 24px; border: 1px solid {line}; padding: 8px; }} #tmenu * {{ color: {fg}; font-size: 13px; text-shadow: none; }}
        #tmenu button {{ background: transparent; border: none; box-shadow: none; border-radius: 12px; padding: 7px 12px; min-height: 0; }} #tmenu button:hover {{ background: {acc}; }} #tmenu button:hover * {{ color: #ffffff; }} #tmenu button:disabled label {{ color: {dim}; }}
        #tmenu separator {{ background: {line}; min-height: 1px; margin: 5px 8px; }} #tmenu .check {{ color: {acc}; font-weight: bold; }} #tmenu button:hover .check {{ color: #ffffff; }} #tmenu .arrow {{ color: {dim}; }}").as_bytes());
    let scr = gdk::Screen::default().unwrap(); gtk::StyleContext::add_provider_for_screen(&scr, &css, gtk::STYLE_PROVIDER_PRIORITY_USER + 2);
    let (cx, bar_h) = { let w = anchor.toplevel().and_then(|t| t.downcast::<gtk::Window>().ok()); let (x, _) = anchor.translate_coordinates(&w.clone().unwrap(), 0, 0).unwrap_or((0, 0)); (x + anchor.allocated_width() / 2, w.map(|w| w.allocated_height()).unwrap_or(28)) };
    let catcher = gtk::Window::new(gtk::WindowType::Toplevel); catcher.init_layer_shell(); catcher.set_namespace("wbpanel-catcher"); catcher.set_layer(gtk_layer_shell::Layer::Overlay);
    for e in [gtk_layer_shell::Edge::Top, gtk_layer_shell::Edge::Bottom, gtk_layer_shell::Edge::Left, gtk_layer_shell::Edge::Right] { catcher.set_anchor(e, true); } catcher.set_exclusive_zone(-1);
    let win = gtk::Window::new(gtk::WindowType::Toplevel); win.init_layer_shell(); win.set_namespace("wbpanel"); win.set_layer(gtk_layer_shell::Layer::Overlay); win.set_keyboard_mode(gtk_layer_shell::KeyboardMode::OnDemand);
    let edge = if bar_bottom() { gtk_layer_shell::Edge::Bottom } else { gtk_layer_shell::Edge::Top }; win.set_anchor(edge, true); win.set_anchor(gtk_layer_shell::Edge::Left, true); win.set_layer_shell_margin(edge, bar_h + 4);
    for w in [&catcher, &win] { if let Some(v) = gtk::prelude::WidgetExt::screen(w).and_then(|s| s.rgba_visual()) { w.set_visual(Some(&v)); } w.set_app_paintable(true); }
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0); card.set_widget_name("tmenu"); card.set_size_request(230, -1); win.add(&card);
    let close = { let (c, w, css, scr) = (catcher.clone(), win.clone(), css.clone(), scr.clone()); move || { gtk::StyleContext::remove_provider_for_screen(&scr, &css); w.close(); c.close(); } };
    fn fill(card: &gtk::Box, items: std::rc::Rc<Vec<traymenu::Entry>>, parent: Option<std::rc::Rc<Vec<traymenu::Entry>>>, key: &str, close: std::rc::Rc<dyn Fn()>) {
        for c in card.children() { card.remove(&c); }
        if let Some(p) = &parent { let b = gtk::Button::with_label("‹  Back"); b.set_relief(gtk::ReliefStyle::None); let (card_c, p, key_c, close_c) = (card.clone(), p.clone(), key.to_string(), close.clone()); b.connect_clicked(move |_| { fill(&card_c, p.clone(), None, &key_c, close_c.clone()); card_c.show_all(); }); card.pack_start(&b, false, false, 0); card.pack_start(&gtk::Separator::new(gtk::Orientation::Horizontal), false, false, 0); }
        let mut last_sep = true;
        for (i, e) in items.iter().enumerate() {
            if e.sep { if !last_sep && i + 1 < items.len() { card.pack_start(&gtk::Separator::new(gtk::Orientation::Horizontal), false, false, 0); last_sep = true; } continue; } last_sep = false;
            let b = gtk::Button::new(); b.set_relief(gtk::ReliefStyle::None); b.set_sensitive(e.enabled);
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let mark = gtk::Label::new(Some(if e.check == Some(true) { "✓" } else { "" })); mark.set_width_chars(2); mark.style_context().add_class("check"); if e.check.is_some() { row.pack_start(&mark, false, false, 0); }
            if key == "__overflow" { if let Some(pb) = OVERFLOW.with(|o| o.borrow().as_ref().and_then(|(p, _)| p.get(e.id as usize).cloned().flatten())) { row.pack_start(&gtk::Image::from_pixbuf(Some(&pb)), false, false, 0); } } else if !e.icon.is_empty() && gtk::IconTheme::default().map(|t| t.has_icon(&e.icon)).unwrap_or(false) { row.pack_start(&gtk::Image::from_icon_name(Some(&e.icon), gtk::IconSize::Menu), false, false, 0); }
            let l = gtk::Label::new(Some(&e.label)); l.set_xalign(0.0); row.pack_start(&l, true, true, 0);
            if !e.kids.is_empty() { let a = gtk::Label::new(Some("›")); a.style_context().add_class("arrow"); row.pack_end(&a, false, false, 0); }
            b.add(&row); card.pack_start(&b, false, false, 0);
            let (id, key2, close2, card2, me, items2) = (e.id, key.to_string(), close.clone(), card.clone(), items.clone(), items.clone());
            if e.kids.is_empty() { b.connect_clicked(move |_| { if key2 == "__overflow" { OVERFLOW.with(|o| if let Some((_, cb)) = &*o.borrow() { cb(id) }); } else { let k = key2.clone(); std::thread::spawn(move || traymenu::click(&k, id)); } close2(); }); }
            else { b.connect_clicked(move |_| { let sub = std::rc::Rc::new(me.iter().find(|x| x.id == id).map(|x| clone_entries(&x.kids)).unwrap_or_default()); fill(&card2, sub, Some(items2.clone()), &key2, close2.clone()); card2.show_all(); }); }
        }
    }
    fn clone_entries(v: &[traymenu::Entry]) -> Vec<traymenu::Entry> { v.iter().map(|e| traymenu::Entry { id: e.id, label: e.label.clone(), enabled: e.enabled, sep: e.sep, check: e.check, icon: e.icon.clone(), kids: clone_entries(&e.kids) }).collect() }
    let close: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(close);
    fill(&card, std::rc::Rc::new(entries), None, &key, close.clone());
    { let c = close.clone(); catcher.add_events(gdk::EventMask::BUTTON_PRESS_MASK); catcher.connect_button_press_event(move |_, _| { c(); glib::Propagation::Stop }); }
    { let c = close.clone(); win.connect_key_press_event(move |_, e| { if e.keyval() == gdk::keys::constants::Escape { c(); } glib::Propagation::Proceed }); }
    catcher.show_all(); win.show_all();
    let wd = win.clone(); glib::idle_add_local_once(move || { let (w, _) = wd.size(); let sw = gdk::Display::default().and_then(|d| d.monitor(0)).map(|m| m.geometry().width()).unwrap_or(1920); wd.set_layer_shell_margin(gtk_layer_shell::Edge::Left, (cx - w / 2).clamp(6, (sw - w - 6).max(6))); });
}
struct TItem { key: String, id: String, title: String, pb: Option<gdk_pixbuf::Pixbuf> }
thread_local! { static OVERFLOW: std::cell::RefCell<Option<(Vec<Option<gdk_pixbuf::Pixbuf>>, std::rc::Rc<dyn Fn(i32)>)>> = std::cell::RefCell::new(None); }
/// click handling of one tray icon: left/middle go to the app, right opens our own menu (or the app's when it has none)
fn attach_tray(eb: &gtk::EventBox, key: String, tx: std::sync::mpsc::Sender<tray::Cmd>) {
    eb.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
    eb.connect_button_press_event(move |eb, e| { let (x, y) = e.root();
        if e.button() == 3 { let (key, tx3, ebc) = (key.clone(), tx.clone(), eb.clone()); let (rtx, rrx) = std::sync::mpsc::channel(); let k2 = key.clone(); std::thread::spawn(move || { let _ = rtx.send(traymenu::fetch(&k2)); });
            glib::timeout_add_local(std::time::Duration::from_millis(40), move || match rrx.try_recv() {
                Ok(Some(v)) if !v.is_empty() => { show_tray_menu(&ebc, key.clone(), v); glib::ControlFlow::Break }
                Ok(_) => { let _ = tx3.send(tray::Cmd::Click(key.clone(), 3, x as i32, y as i32)); glib::ControlFlow::Break } // no dbusmenu: let the app draw its own
                Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue, Err(_) => glib::ControlFlow::Break }); }
        else { let _ = tx.send(tray::Cmd::Click(key.clone(), e.button(), x as i32, y as i32)); }
        glib::Propagation::Stop });
}
/// Tray: hidden while empty; with more icons than `tray_max` only the pinned ones stay on the bar and the rest go behind a chevron.
fn tray_widget(cfg: &Value) -> gtk::Widget {
    use std::{cell::RefCell, rc::Rc};
    let conf = cfg.get("tray").cloned().unwrap_or(Value::Null);
    let ignore: Vec<String> = conf["ignore-list"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let st: Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/.config/nirisettings/settings.json", home())).unwrap_or_default()).unwrap_or(Value::Null);
    let pinned: Vec<String> = st["tray_pinned"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let max = st["tray_max"].as_u64().unwrap_or(4).max(1) as usize;
    let bx = gtk::Box::new(gtk::Orientation::Horizontal, conf["spacing"].as_i64().unwrap_or(8) as i32); bx.set_widget_name("tray"); bx.set_no_show_all(true);
    let Some((rx, tx)) = tray::start(ignore) else { return bx.upcast() };
    let items: Rc<RefCell<Vec<TItem>>> = Rc::new(RefCell::new(vec![]));
    let layout = { let (bx, items, tx) = (bx.clone(), items.clone(), tx.clone()); Rc::new(move || {
        for c in bx.children() { bx.remove(&c); }
        let it = items.borrow();
        let cache = format!("{}/.cache/niri-rust", home()); let _ = std::fs::create_dir_all(&cache);
        let _ = std::fs::write(format!("{cache}/tray-items.json"), serde_json::to_string(&it.iter().map(|t| serde_json::json!({"id": t.id, "title": t.title})).collect::<Vec<_>>()).unwrap_or_default());
        if it.is_empty() { bx.hide(); return; }
        let all: Vec<usize> = (0..it.len()).collect();
        let (shown, over): (Vec<usize>, Vec<usize>) = if it.len() <= max { (all, vec![]) } else {
            let mut sh: Vec<usize> = all.iter().filter(|i| pinned.contains(&it[**i].id)).cloned().collect(); if sh.is_empty() { sh = all.iter().take(max).cloned().collect(); } sh.truncate(max);
            let rest = all.iter().filter(|i| !sh.contains(i)).cloned().collect(); (sh, rest) };
        let mk = |t: &TItem| { let img = gtk::Image::new(); img.set_from_pixbuf(t.pb.as_ref()); let eb = gtk::EventBox::new(); eb.add(&img); eb.set_tooltip_text(Some(&t.title)); attach_tray(&eb, t.key.clone(), tx.clone()); eb };
        for i in shown { bx.pack_start(&mk(&it[i]), false, false, 0); }
        if !over.is_empty() {
            let eb = gtk::EventBox::new(); let ch = gtk::Image::from_icon_name(Some("pan-down-symbolic"), gtk::IconSize::Menu); eb.add(&ch); eb.set_tooltip_text(Some(&format!("{} more", over.len())));
            eb.add_events(gdk::EventMask::BUTTON_PRESS_MASK);
            let (items2, tx2) = (items.clone(), tx.clone());
            eb.connect_button_press_event(move |eb, _| {
                let it = items2.borrow(); let entries: Vec<traymenu::Entry> = over.iter().map(|i| traymenu::Entry { id: *i as i32, label: it[*i].title.clone(), enabled: true, sep: false, check: None, icon: String::new(), kids: vec![] }).collect();
                let pbs: Vec<Option<gdk_pixbuf::Pixbuf>> = it.iter().map(|t| t.pb.clone()).collect(); let keys: Vec<String> = it.iter().map(|t| t.key.clone()).collect(); let tx3 = tx2.clone();
                OVERFLOW.with(|o| *o.borrow_mut() = Some((pbs, Rc::new(move |i| { let _ = tx3.send(tray::Cmd::Click(keys[i as usize].clone(), 1, 0, 0)); }))));
                show_tray_menu(eb, "__overflow".into(), entries); glib::Propagation::Stop });
            bx.pack_start(&eb, false, false, 0);
        }
        for c in bx.children() { c.show_all(); } bx.show();
    }) };
    let (bx2, items2) = (bx.clone(), items.clone());
    glib::timeout_add_local(std::time::Duration::from_millis(300), move || {
        let mut changed = false;
        while let Ok(ev) = rx.try_recv() { changed = true; match ev {
            tray::Ev::Add(it) => {
                let theme = gtk::IconTheme::default().unwrap(); if !it.theme_path.is_empty() { theme.append_search_path(&it.theme_path); }
                let pb = if it.icon.is_empty() { None } else { theme.load_icon(&it.icon, 18, gtk::IconLookupFlags::FORCE_SIZE).ok().flatten() }.or_else(|| it.pixmap.as_ref().and_then(|(w, h, d)| {
                    let mut rgba = Vec::with_capacity(d.len()); for c in d.chunks_exact(4) { rgba.extend_from_slice(&[c[1], c[2], c[3], c[0]]); } // ARGB -> RGBA
                    gdk_pixbuf::Pixbuf::from_bytes(&glib::Bytes::from_owned(rgba), gdk_pixbuf::Colorspace::Rgb, true, 8, *w, *h, w * 4).scale_simple(18, 18, gdk_pixbuf::InterpType::Bilinear) }));
                items2.borrow_mut().push(TItem { key: it.key, id: if it.id.is_empty() { it.title.clone() } else { it.id }, title: it.title, pb }); }
            tray::Ev::Remove(k) => items2.borrow_mut().retain(|x| x.key != k) } }
        if changed { layout(); }
        glib::ControlFlow::Continue });
    let _ = bx2;
    bx.upcast()
}

/// icon of an app from its niri app_id: desktop file first, then the icon theme
fn app_icon(app: &str) -> Option<gio::Icon> {
    thread_local! { static CACHE: std::cell::RefCell<std::collections::HashMap<String, Option<gio::Icon>>> = Default::default(); }
    if let Some(hit) = CACHE.with(|c| c.borrow().get(app).cloned()) { return hit; }
    let low = app.to_lowercase(); let mut found: Option<gio::Icon> = None;
    for id in [app.to_string(), low.clone(), format!("{app}.desktop"), format!("{low}.desktop")] { if let Some(d) = gio::DesktopAppInfo::new(&if id.ends_with(".desktop") { id } else { format!("{id}.desktop") }) { found = gio::prelude::AppInfoExt::icon(&d); if found.is_some() { break; } } }
    if found.is_none() { found = gio::AppInfo::all().into_iter().find(|a| a.id().map(|i| i.to_lowercase().trim_end_matches(".desktop") == low).unwrap_or(false) || a.commandline().and_then(|c| c.file_name().map(|e| e.to_string_lossy().to_lowercase())).map(|c| c.split_whitespace().next().unwrap_or("") == low).unwrap_or(false)).and_then(|a| a.icon()); }
    if found.is_none() { if let Some(t) = gtk::IconTheme::default() { if t.has_icon(&low) { found = Some(gio::ThemedIcon::new(&low).upcast()); } } }
    CACHE.with(|c| c.borrow_mut().insert(app.to_string(), found.clone())); found
}
fn build(id: &str, cfg: &Value) -> Option<gtk::Widget> {
    let base = id.split('#').next().unwrap_or(id);
    let conf = cfg.get(id).or_else(|| cfg.get(base)).cloned().unwrap_or(Value::Null);
    let fmt = |k: &str, d: &str| conf.get(k).and_then(|v| v.as_str()).unwrap_or(d).to_string();
    match base {
        "tray" => Some(tray_widget(cfg)),
        "custom/distro" => { let (eb, l) = module_box(id, &conf); put(&l, &fmt("format", "")); Some(eb.upcast()) }
        "custom/power" | "custom/notify" | "custom/display" | "custom/screenshot" | "custom/colorpicker" => { let (eb, l) = module_box(id, &conf); put(&l, &fmt("format", "")); Some(eb.upcast()) }
        "clock" => {
            let (eb, l) = module_box(id, &conf); let f = fmt("format", "{:%H:%M}"); let f = f.trim_start_matches("{:").trim_end_matches('}').to_string();
            let tf = fmt("tooltip-format", ""); let tf = tf.trim_start_matches("{:").trim_end_matches('}').to_string(); let eb2 = eb.clone();
            every(if f.contains("%S") { 1 } else { 5 }, move || { if let Ok(n) = glib::DateTime::now_local() { if let Ok(s) = n.format(&f) { put(&l, &s); } if !tf.is_empty() { if let Ok(t) = n.format(&tf) { eb2.set_tooltip_text(Some(&t)); } } } });
            Some(eb.upcast())
        }
        "cpu" => {
            let (eb, l) = module_box(id, &conf); let f = fmt("format", "{usage}%"); let mut prev = (0u64, 0u64);
            every(conf.get("interval").and_then(|v| v.as_u64()).unwrap_or(5) as u32, move || { put(&l, &f.replace("{usage}", &format!("{:.0}", cpu_pct(&mut prev)))); });
            Some(eb.upcast())
        }
        "memory" => {
            let (eb, l) = module_box(id, &conf); let f = fmt("format", "{percentage}%"); let eb2 = eb.clone();
            every(10, move || { let (p, u, t) = mem_pct(); put(&l, &f.replace("{percentage}", &format!("{:.0}", p))); eb2.set_tooltip_text(Some(&format!("{:.1} / {:.1} GiB", u, t))); });
            Some(eb.upcast())
        }
        "temperature" => {
            let (eb, l) = module_box(id, &conf); let f = fmt("format", "{temperatureC}°C");
            every(5, move || { let t = std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp").ok().and_then(|s| s.trim().parse::<f64>().ok()).map(|v| v / 1000.0); if let Some(t) = t { put(&l, &f.replace("{temperatureC}", &format!("{:.0}", t))); } });
            Some(eb.upcast())
        }
        "pulseaudio" => {
            let (eb, l) = module_box(id, &conf);
            let icons: Vec<String> = conf.pointer("/format-icons/default").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let muted_fmt = fmt("format-muted", ""); let eb2 = eb.clone(); let mut prev = vec![];
            every(3, move || {
                let h = sh("pamixer --get-volume-human"); let mute = h == "muted"; let v: usize = if mute { sh("pamixer --get-volume") } else { h.clone() }.trim_end_matches('%').parse().unwrap_or(0);
                let txt = if mute { muted_fmt.clone() } else if icons.is_empty() { format!("{v}%") } else { icons[(v * icons.len() / 101).min(icons.len() - 1)].clone() };
                put(&l, &txt); set_classes(&eb2, &if mute { vec!["muted".to_string()] } else { vec![] }, &mut prev); eb2.set_tooltip_text(Some(&format!("{v}%")));
            });
            Some(eb.upcast())
        }
        "network" => {
            let (eb, l) = module_box(id, &conf); let eb2 = eb.clone(); let (wf, ef, df) = (fmt("format-wifi", "").split(' ').next().unwrap_or("").to_string(), fmt("format-ethernet", "").split(' ').next().unwrap_or("").to_string(), fmt("format-disconnected", ""));
            every(8, move || {
                let dev = sh("nmcli -t -f TYPE,STATE device");
                if dev.contains("wifi:connected") { put(&l, &wf); eb2.set_tooltip_text(Some(&sh("nmcli -t -f ACTIVE,SSID dev wifi | grep '^yes' | head -1 | cut -d: -f2"))); }
                else if dev.contains("ethernet:connected") { put(&l, &ef); } else { put(&l, &df); }
            });
            Some(eb.upcast())
        }
        "bluetooth" => {
            let (eb, l) = module_box(id, &conf); let (on_f, off_f, con_f) = (fmt("format", ""), fmt("format-off", ""), fmt("format-connected", ""));
            every(8, move || {
                let on = sh("bluetoothctl show").contains("Powered: yes"); let n = sh("bluetoothctl devices Connected").lines().filter(|l| !l.trim().is_empty()).count();
                put(&l, &if on && n > 0 { con_f.replace("{num_connections}", &n.to_string()) } else if on { on_f.clone() } else { off_f.clone() });
            });
            Some(eb.upcast())
        }
        "backlight" => {
            let (eb, l) = module_box(id, &conf); let f = fmt("format", "{percent}%");
            every(3, move || { let dir = std::fs::read_dir("/sys/class/backlight").ok().and_then(|d| d.flatten().next()).map(|e| e.path().to_string_lossy().to_string()).unwrap_or_default(); // sysfs: no process per refresh
                let rd = |f: &str| std::fs::read_to_string(format!("{dir}/{f}")).ok().and_then(|t| t.trim().parse::<f64>().ok()); let (a, m) = (rd("brightness").unwrap_or(0.0), rd("max_brightness").unwrap_or(1.0)); put(&l, &f.replace("{percent}", &format!("{:.0}", a * 100.0 / m))); });
            Some(eb.upcast())
        }
        "niri/workspaces" => {
            let bx = gtk::Box::new(gtk::Orientation::Horizontal, 0); bx.set_widget_name("workspaces");
            let f = conf.get("format").and_then(|v| v.as_str()).unwrap_or("{index}").to_string();
            let icon = |k: &str| conf.pointer(&format!("/format-icons/{k}")).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let (ia, id_) = (icon("active"), icon("default")); let bx2 = bx.clone();
            on_niri(move || {
                let wss = niri_json("workspaces"); let Some(arr) = wss.as_array() else { return };
                let out = arr.iter().filter_map(|w| w["output"].as_str()).min().unwrap_or("").to_string();
                let mut list: Vec<&Value> = arr.iter().filter(|w| w["output"].as_str().unwrap_or("") == out).collect(); list.sort_by_key(|w| w["idx"].as_i64().unwrap_or(0));
                for c in bx2.children() { bx2.remove(&c); }
                let wins = if f == "apps" { niri_json("windows") } else { Value::Null };
                for w in list {
                    let idx = w["idx"].as_i64().unwrap_or(0); let active = w["is_active"].as_bool().unwrap_or(false) || w["is_focused"].as_bool().unwrap_or(false);
                    let txt = if f.is_empty() { String::new() } else { f.replace("{index}", &idx.to_string()).replace("{icon}", if active { &ia } else { &id_ }) };
                    let b = if f == "apps" {
                        // the workspace shows the icons of the apps on it (a dot when it is empty)
                        let wid = w["id"].as_i64().unwrap_or(-1); let b = gtk::Button::new(); let row = gtk::Box::new(gtk::Orientation::Horizontal, 3);
                        let apps: Vec<String> = wins.as_array().map(|a| a.iter().filter(|x| x["workspace_id"].as_i64() == Some(wid)).filter_map(|x| x["app_id"].as_str().map(String::from)).collect()).unwrap_or_default();
                        for app in apps.iter().take(3) { let img = gtk::Image::new(); img.set_pixel_size(16); match app_icon(app) { Some(ic) => img.set_from_gicon(&ic, gtk::IconSize::Button), None => img.set_from_icon_name(Some("application-x-executable"), gtk::IconSize::Button) } row.pack_start(&img, false, false, 0); }
                        if apps.len() > 3 { let more = gtk::Label::new(Some(&format!("+{}", apps.len() - 3))); more.style_context().add_class("more"); row.pack_start(&more, false, false, 0); }
                        if apps.is_empty() { row.pack_start(&gtk::Label::new(Some(if active { if ia.is_empty() { "●" } else { &ia } } else if id_.is_empty() { "○" } else { &id_ })), false, false, 0); }
                        b.add(&row); b
                    } else { gtk::Button::with_label(&txt) }; b.set_relief(gtk::ReliefStyle::None); b.set_can_focus(false);
                    if active { b.style_context().add_class("active"); b.style_context().add_class("focused"); }
                    b.connect_clicked(move |_| spawn(&format!("niri msg action focus-workspace {idx}"))); bx2.pack_start(&b, false, false, 0);
                }
                bx2.show_all();
            });
            Some(bx.upcast())
        }
        "niri/window" => {
            let (eb, l) = module_box(id, &conf); let mx = conf.get("max-length").and_then(|v| v.as_u64()).unwrap_or(60) as usize;
            on_niri(move || { let t = niri_json("focused-window")["title"].as_str().unwrap_or("").to_string(); put(&l, &if t.chars().count() > mx { format!("{}…", t.chars().take(mx).collect::<String>()) } else { t }); });
            Some(eb.upcast())
        }
        b if b.starts_with("custom/") => {  // waybar "custom" modules: exec + interval, optional JSON {text,class,tooltip}
            let (eb, l) = module_box(id, &conf); let exec = conf.get("exec").and_then(|v| v.as_str()).unwrap_or("").to_string(); let json = conf.get("return-type").and_then(|v| v.as_str()) == Some("json");
            let iv = conf.get("interval").and_then(|v| v.as_u64()).unwrap_or(0) as u32; let eb2 = eb.clone(); let mut prev: Vec<String> = vec![];
            let hide_empty = b != "custom/battery";
            let batt = if b == "custom/battery" { Some(setting("battery_label").as_str().unwrap_or("right").to_string()) } else { None };
            let gauge: Option<(gtk::DrawingArea, std::rc::Rc<std::cell::Cell<(i32, u8)>>)> = if batt.as_deref() == Some("inside") {
                let st = std::rc::Rc::new(std::cell::Cell::new((0, 0u8))); let da = gtk::DrawingArea::new(); da.set_size_request(32, 16); da.set_valign(gtk::Align::Center);
                let st2 = st.clone(); da.connect_draw(move |w, cr| { draw_battery(w, cr, st2.get()); glib::Propagation::Proceed });
                if let Some(hb) = l.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) { hb.pack_start(&da, false, false, 0); da.set_margin_start(8); l.set_no_show_all(true); l.hide(); } da.show(); Some((da, st)) } else { None };
            let mut upd = move || {
                let out = sh(&exec); let mut shown = out.clone();
                if json { if let Ok(j) = serde_json::from_str::<Value>(&out) {
                    let txt = j["text"].as_str().unwrap_or("").to_string(); shown = txt.clone();
                    let cls: Vec<String> = match &j["class"] { Value::String(s) => vec![s.clone()], Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(), _ => vec![] };
                    if let Some(mode) = &batt {
                        let mut it = txt.splitn(2, ' '); let (icon, pct) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
                        let n: i32 = pct.trim_end_matches('%').trim().parse().unwrap_or(0);
                        let state = if cls.iter().any(|c| c == "charging") { 2u8 } else if cls.iter().any(|c| c == "critical" || c == "low") { 1 } else { 0 };
                        match (mode.as_str(), &gauge) { ("inside", Some((da, st))) => { st.set((n, state)); da.queue_draw(); } ("left", _) => put(&l, &format!("{pct} {icon}")), ("hide", _) => put(&l, icon), _ => put(&l, &txt) }
                    } else { put(&l, &txt); }
                    set_classes(&eb2, &cls, &mut prev); if let Some(t) = j["tooltip"].as_str() { eb2.set_tooltip_text(Some(&t.replace("\\n", "\n"))); }
                } } else { put(&l, &out); }
                if hide_empty { eb2.set_visible(!shown.trim().is_empty()); }
            };
            if iv > 0 { every(iv, upd); } else { upd(); }
            Some(eb.upcast())
        }
        _ => None,
    }
}

fn main() {
    gtk::init().expect("gtk");
    let cfg = load_cfg();
    let css = gtk::CssProvider::new();
    if css.load_from_path(&format!("{}/.config/waybar/style.css", home())).is_ok() { gtk::StyleContext::add_provider_for_screen(&gdk::Screen::default().unwrap(), &css, gtk::STYLE_PROVIDER_PRIORITY_USER); }
    { let acc = std::fs::read_to_string(format!("{}/.config/nirisettings/settings.json", home())).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v["accent"].as_str().map(String::from)).unwrap_or("#6750a4".into());
      let dsz = setting("distro_size").as_i64().unwrap_or(16); let p = gtk::CssProvider::new(); let _ = p.load_from_data(format!("#tray {{ background: rgba(128,128,128,0.14); border-radius: 14px; padding: 2px 6px; }} #tray eventbox {{ padding: 2px 4px; border-radius: 10px; transition: background 150ms; }} #tray eventbox:hover {{ background: {acc}; }} #tray image {{ opacity: 0.95; }}
        #custom-distro label {{ font-size: {dsz}px; }} box.editing {{ border: 1px dashed {acc}; border-radius: 8px; margin: 3px 1px; }} box.editing:hover {{ background: alpha({acc}, 0.25); }}
        #editbar {{ background: {acc}; border-radius: 12px; padding: 0 4px; margin: 3px 6px 3px 0; }} #editbar label {{ color: #ffffff; font-weight: bold; padding: 0 6px; }}
        eventbox.active {{ background: {acc}; border-radius: 12px; }} eventbox.active label, eventbox.active image {{ color: #ffffff; }}").as_bytes());
      gtk::StyleContext::add_provider_for_screen(&gdk::Screen::default().unwrap(), &p, gtk::STYLE_PROVIDER_PRIORITY_USER + 1); }
    let win = gtk::Window::new(gtk::WindowType::Toplevel); win.set_widget_name("waybar"); win.set_decorated(false);
    win.init_layer_shell(); win.set_namespace("waybar"); win.set_layer(gtk_layer_shell::Layer::Top);
    for e in [if bar_bottom() { gtk_layer_shell::Edge::Bottom } else { gtk_layer_shell::Edge::Top }, gtk_layer_shell::Edge::Left, gtk_layer_shell::Edge::Right] { win.set_anchor(e, true); }
    win.auto_exclusive_zone_enable();
    if let Some(v) = gtk::prelude::WidgetExt::screen(&win).and_then(|s| s.rgba_visual()) { win.set_visual(Some(&v)); } win.set_app_paintable(true);
    for (e, k) in [(gtk_layer_shell::Edge::Top, "margin-top"), (gtk_layer_shell::Edge::Right, "margin-right"), (gtk_layer_shell::Edge::Bottom, "margin-bottom"), (gtk_layer_shell::Edge::Left, "margin-left")] { win.set_layer_shell_margin(e, cfg[k].as_i64().unwrap_or(0) as i32); }
    win.set_size_request(-1, cfg["height"].as_i64().unwrap_or(26) as i32);
    let sp = cfg["spacing"].as_i64().unwrap_or(8) as i32; let root = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let mut parts = vec![]; let edit = std::path::Path::new(&edit_marker()).exists();
    for sec in ["left", "center", "right"] {
        let b = gtk::Box::new(gtk::Orientation::Horizontal, sp); b.set_valign(gtk::Align::Fill);
        if edit && sec == "left" { b.pack_start(&edit_toolbar(), false, false, 0); }
        if edit { b.set_size_request(60, -1); let tg = [gtk::TargetEntry::new("text/plain", gtk::TargetFlags::SAME_APP, 0)]; b.drag_dest_set(gtk::DestDefaults::ALL, &tg, gdk::DragAction::MOVE); let si = secs().iter().position(|x| *x == sec).unwrap_or(2);
            b.connect_drag_data_received(move |_, _, _, _, sel, _, _| { let Some(d) = sel.text().map(|t| t.to_string()) else { return }; edit_layout(move |l| { for s in l.iter_mut() { s.retain(|x| *x != d); } l[si].push(d); }); }); }
        for m in cfg[format!("modules-{sec}")].as_array().cloned().unwrap_or_default() { if let Some(w) = m.as_str().and_then(|id| build(id, &cfg).map(|w| (id, w))) { let (id, w) = w;
            if edit { let eb = gtk::EventBox::new(); eb.add(&w); eb.set_above_child(true); eb.set_tooltip_text(Some(id)); eb.add_events(gdk::EventMask::BUTTON_RELEASE_MASK);
                let id = id.to_string(); let tg = [gtk::TargetEntry::new("text/plain", gtk::TargetFlags::SAME_APP, 0)];
                eb.drag_source_set(gdk::ModifierType::BUTTON1_MASK, &tg, gdk::DragAction::MOVE); eb.drag_dest_set(gtk::DestDefaults::ALL, &tg, gdk::DragAction::MOVE);
                { let id = id.clone(); eb.connect_drag_data_get(move |_, _, sel, _, _| { sel.set_text(&id); }); }
                { let me = id.clone(); eb.connect_drag_data_received(move |eb, _, x, _, sel, _, _| { let Some(dragged) = sel.text().map(|t| t.to_string()) else { return }; if dragged == me { return; } let after = x > eb.allocated_width() / 2; let me = me.clone();
                    edit_layout(move |l| { for sec in l.iter_mut() { sec.retain(|x| *x != dragged); } for sec in l.iter_mut() { if let Some(p) = sec.iter().position(|x| *x == me) { sec.insert(if after { p + 1 } else { p }, dragged.clone()); break; } } }); }); }
                eb.connect_button_release_event(move |eb, e| { if e.button() == 1 { edit_menu(eb, id.clone()); } glib::Propagation::Stop });
                let o = gtk::Box::new(gtk::Orientation::Horizontal, 0); o.style_context().add_class("editing"); o.pack_start(&eb, false, false, 0); b.pack_start(&o, false, false, 0); }
            else { b.pack_start(&w, false, false, 0); } } }
        parts.push(b);
    }
    root.pack_start(&parts[0], false, false, 0); root.set_center_widget(Some(&parts[1])); root.pack_end(&parts[2], false, false, 0);
    // app_paintable stops GTK from drawing the window's CSS background; do it here so the bar's colour/opacity/radius apply
    win.connect_draw(|w, cr| { let ctx = w.style_context(); let (aw, ah) = (w.allocated_width() as f64, w.allocated_height() as f64); gtk::render_background(&ctx, cr, 0.0, 0.0, aw, ah); gtk::render_frame(&ctx, cr, 0.0, 0.0, aw, ah); glib::Propagation::Proceed });
    win.add(&root); win.show_all();
    gtk::main();
}
