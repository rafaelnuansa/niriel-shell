//! Native Rust top bar on GTK4 + gtk4-layer-shell. Same layout and style as the waybar config:
//! reads ~/.config/waybar/config.jsonc and style.css, so niri settings drives it too.
use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::process::{Command, Stdio};
use std::rc::Rc;
#[path = "../../nirisettings-rs/src/tray.rs"]
mod tray;
#[path = "../../nirisettings-rs/src/icons.rs"]
mod icons;
#[path = "../../nirisettings-rs/src/traymenu.rs"]
mod traymenu;

fn home() -> String { std::env::var("HOME").unwrap_or_default() }
fn sh(cmd: &str) -> String { Command::new("sh").arg("-c").arg(cmd).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default() }
fn spawn(cmd: &str) { let _ = Command::new("sh").arg("-c").arg(cmd).stdout(Stdio::null()).stderr(Stdio::null()).spawn(); }
fn niri_json(args: &str) -> Value { serde_json::from_str(&sh(&format!("niri msg --json {args}"))).unwrap_or(Value::Null) }
fn cfg_path() -> String { format!("{}/.config/waybar/config.jsonc", home()) }
fn setting(k: &str) -> Value { serde_json::from_str::<Value>(&std::fs::read_to_string(format!("{}/.config/nirisettings/settings.json", home())).unwrap_or_default()).map(|v| v[k].clone()).unwrap_or(Value::Null) }
fn load_cfg() -> Value {
    let txt = std::fs::read_to_string(cfg_path()).unwrap_or_default();
    let clean: String = txt.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
    serde_json::from_str(&clean).unwrap_or(Value::Null)
}
fn display() -> gdk::Display { gdk::Display::default().expect("display") }
fn monitor_size() -> (i32, i32) { display().monitors().item(0).and_then(|m| m.downcast::<gdk::Monitor>().ok()).map(|m| (m.geometry().width(), m.geometry().height())).unwrap_or((1920, 1080)) }

/// set a module label, swapping icon glyphs for Material Symbols or theme icons when chosen
fn put(l: &gtk::Label, s: &str) {
    let img = l.prev_sibling().and_then(|w| w.downcast::<gtk::Image>().ok());
    if let Some(n) = icons::override_for(&l.widget_name()) { if let Some(i) = &img { i.set_visible(false); } l.set_markup(&icons::with_override(&n, s)); l.set_visible(true); return; }
    match img {
        Some(img) if icons::themed() => { let (n, rest) = icons::split(s); img.set_visible(n.is_some()); if let Some(n) = n { img.set_icon_name(Some(n)); } l.set_markup(&icons::markup(rest)); l.set_visible(!rest.is_empty()); }
        _ => l.set_markup(&icons::markup(s)),
    }
}
fn set_classes(w: &impl IsA<gtk::Widget>, classes: &[String], prev: &mut Vec<String>) {
    for c in prev.iter() { w.remove_css_class(c); }
    for c in classes { w.add_css_class(c); }
    *prev = classes.to_vec();
}

// ---------- bar layout (edit mode) ----------
const ADDABLE: &[(&str, &str)] = &[("custom/distro", "App launcher"), ("niri/workspaces", "Workspaces"), ("niri/window", "Window title"), ("clock", "Clock"), ("custom/display", "Display"), ("tray", "System tray"), ("bluetooth", "Bluetooth"),
    ("network", "Wi-Fi"), ("cpu", "CPU usage"), ("memory", "Memory usage"), ("temperature", "Temperature"), ("custom/battery", "Battery"), ("custom/notify", "Control center"), ("custom/power", "Power"), ("pulseaudio", "Volume"), ("backlight", "Brightness"),
    ("custom/resources", "Resources (CPU, memory, temperature, disk)"), ("custom/ai", "AI usage"), ("custom/media", "Now playing"), ("custom/disk", "Disk usage"), ("custom/netspeed", "Network speed"), ("custom/nightlight", "Night light"), ("custom/screenshot", "Screenshot"), ("custom/colorpicker", "Colour picker")];
fn bar_bottom() -> bool { std::fs::read_to_string(cfg_path()).map(|t| t.contains("\"position\": \"bottom\"")).unwrap_or(false) }
fn set_bar_position(pos: &str) {
    let t = std::fs::read_to_string(cfg_path()).unwrap_or_default(); let (a, b) = (if pos == "bottom" { "top" } else { "bottom" }, pos);
    let _ = std::fs::write(cfg_path(), t.replacen(&format!("\"position\": \"{a}\""), &format!("\"position\": \"{b}\""), 1)); spawn("bar-run");
}
fn edit_marker() -> String { format!("{}/.cache/niri-rust/bar-edit", home()) }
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
thread_local! { static EDIT_W: RefCell<std::collections::HashMap<String, gtk::Box>> = RefCell::new(Default::default()); static EDIT_SEC: RefCell<Vec<gtk::Box>> = RefCell::new(vec![]); }
/// Drop in edit mode: save the new order and move the widget right where it landed. The bar is not restarted, so nothing flashes or jumps.
/// `at` = Some((target id, after?)) next to a module, None = end of section `si`.
fn edit_move(dragged: &str, at: Option<(&str, bool)>, si: usize) {
    let (d, t) = (dragged.to_string(), at.map(|(i, a)| (i.to_string(), a)));
    let t2 = t.clone();
    let _ = std::fs::write(cfg_path(), { let mut lay = read_layout(); for sec in lay.iter_mut() { sec.retain(|x| *x != d); }
        match &t2 { Some((me, after)) => { for sec in lay.iter_mut() { if let Some(p) = sec.iter().position(|x| x == me) { sec.insert(if *after { p + 1 } else { p }, d.clone()); break; } } } None => lay[si].push(d.clone()) }
        let mut text = std::fs::read_to_string(cfg_path()).unwrap_or_default();
        for (i, sec) in secs().iter().enumerate().rev() { if let Some((a, b)) = array_span(&text, sec) { let body = lay[i].iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(", "); text.replace_range(a..b, &body); } } text });
    EDIT_W.with(|m| { let m = m.borrow(); let Some(w) = m.get(&d) else { return }; let Some(old) = w.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else { return };
        match t.and_then(|(id, after)| m.get(&id).map(|o| (o.clone(), after))) {
            Some((o, after)) => { let Some(par) = o.parent().and_then(|p| p.downcast::<gtk::Box>().ok()) else { return };
                old.remove(w); if after { par.insert_child_after(w, Some(&o)); } else { par.insert_child_after(w, o.prev_sibling().as_ref()); } }
            None => { let Some(sb) = EDIT_SEC.with(|v| v.borrow().get(si).cloned()) else { return }; old.remove(w); sb.append(w); } }
        EDIT_SEC.with(|v| for sb in v.borrow().iter() { if sb.first_child().is_some() { sb.add_css_class("sec"); } else { sb.remove_css_class("sec"); } }); });
}
fn overflow_menu(anchor: &gtk::Widget, labels: Vec<String>, cb: Rc<dyn Fn(i32)>) {
    let entries = labels.iter().enumerate().map(|(i, l)| traymenu::Entry { id: i as i32, label: l.clone(), enabled: true, sep: false, check: None, icon: String::new(), kids: vec![] }).collect::<Vec<_>>();
    OVERFLOW.with(|o| *o.borrow_mut() = Some((vec![None; labels.len()], cb))); show_tray_menu(anchor, "__overflow".into(), entries);
}
fn edit_menu(anchor: &gtk::Widget, id: String) {
    let labels = ["Move left", "Move right", "Move to left section", "Move to center section", "Move to right section", "Change icon…", "Remove from bar"].map(String::from).to_vec();
    overflow_menu(anchor, labels, Rc::new(move |i| { let id = id.clone(); match i {
        0 | 1 => edit_layout(|l| for sec in l.iter_mut() { if let Some(p) = sec.iter().position(|x| *x == id) { let q = if i == 0 { p.saturating_sub(1) } else { (p + 1).min(sec.len() - 1) }; sec.swap(p, q); } }),
        2 | 3 | 4 => edit_layout(|l| { for sec in l.iter_mut() { sec.retain(|x| *x != id); } l[(i - 2) as usize].push(id); }),
        5 => spawn(&format!("wbpanel iconpick {id}")),
        _ => edit_layout(|l| for sec in l.iter_mut() { sec.retain(|x| *x != id); }) } }));
}
/// "+ Add": a small panel under the button with every widget not on the bar yet, two per row, scrolling when long
fn add_menu(anchor: &gtk::Widget) {
    let used: Vec<String> = read_layout().iter().flatten().cloned().collect(); let free: Vec<(&str, &str)> = ADDABLE.iter().filter(|(i, _)| !used.iter().any(|u| u == i)).cloned().collect();
    let css = menu_css(); css_extra(&css);
    let root = anchor.root().map(|r| r.upcast::<gtk::Widget>()); let (cx, bar_h) = match &root { Some(r) => (anchor.compute_point(r, &gtk::graphene::Point::new(0.0, 0.0)).map(|p| p.x() as i32).unwrap_or(0) + anchor.width() / 2, r.height()), None => (0, 28) };
    let catcher = gtk::Window::new(); catcher.add_css_class("tmenu"); catcher.init_layer_shell(); catcher.set_namespace(Some("wbpanel-catcher")); catcher.set_layer(Layer::Overlay);
    for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] { catcher.set_anchor(e, true); } catcher.set_exclusive_zone(-1);
    let win = gtk::Window::new(); win.add_css_class("tmenu"); win.init_layer_shell(); win.set_namespace(Some("wbpanel")); win.set_layer(Layer::Overlay); win.set_keyboard_mode(KeyboardMode::OnDemand);
    let edge = if bar_bottom() { Edge::Bottom } else { Edge::Top }; win.set_anchor(edge, true); win.set_anchor(Edge::Left, true); win.set_margin(edge, bar_h + 4);
    let (sw, _) = monitor_size(); let w = 360; win.set_margin(Edge::Left, (cx - w / 2).clamp(6, (sw - w - 6).max(6)));
    let card = gtk::Box::new(gtk::Orientation::Vertical, 6); card.set_widget_name("tmenu"); card.set_size_request(w, -1); win.set_child(Some(&card));
    let close = { let (c, wn, css) = (catcher.clone(), win.clone(), css.clone()); move || { gtk::style_context_remove_provider_for_display(&display(), &css); wn.close(); c.close(); } }; let close: Rc<dyn Fn()> = Rc::new(close);
    let title = gtk::Label::new(Some(if free.is_empty() { "Every widget is already on the bar" } else { "Add a widget" })); title.set_xalign(0.0); title.add_css_class("addtitle"); card.append(&title);
    let grid = gtk::FlowBox::new(); grid.set_min_children_per_line(2); grid.set_max_children_per_line(2); grid.set_selection_mode(gtk::SelectionMode::None); grid.set_homogeneous(true); grid.set_row_spacing(4); grid.set_column_spacing(4);
    for (id, name) in free { let b = gtk::Button::with_label(name); b.set_has_frame(false); b.add_css_class("addbtn"); if let Some(l) = b.child().and_then(|c| c.downcast::<gtk::Label>().ok()) { l.set_xalign(0.0); l.set_max_width_chars(14); l.set_ellipsize(gtk::pango::EllipsizeMode::End); }
        let (id, c) = (id.to_string(), close.clone()); b.connect_clicked(move |_| { let id = id.clone(); edit_layout(move |l| l[2].push(id)); c(); }); grid.insert(&b, -1); }
    let sc = gtk::ScrolledWindow::new(); sc.set_child(Some(&grid)); sc.set_max_content_height(380); sc.set_propagate_natural_height(true); sc.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic); sc.set_kinetic_scrolling(false);
    { let hs = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::HORIZONTAL); hs.connect_scroll(|_, _, _| glib::Propagation::Stop); sc.add_controller(hs); }  // sideways swipes do nothing
    card.append(&sc);
    { let c = close.clone(); let g = gtk::GestureClick::new(); g.connect_pressed(move |_, _, _, _| c()); catcher.add_controller(g); }
    { let c = close.clone(); let k = gtk::EventControllerKey::new(); k.connect_key_pressed(move |_, key, _, _| { if key == gdk::Key::Escape { c(); } glib::Propagation::Proceed }); win.add_controller(k); }
    catcher.present(); win.present();
}
fn css_extra(_base: &gtk::CssProvider) {
    let p = gtk::CssProvider::new(); p.load_from_data("#tmenu .addtitle { font-weight: 700; padding: 6px 10px 2px; opacity: .7; } #tmenu .addbtn { padding: 9px 12px; }"); gtk::style_context_add_provider_for_display(&display(), &p, gtk::STYLE_PROVIDER_PRIORITY_USER + 3);
}
/// a clickable label (GTK4 has no EventBox: any widget takes a gesture)
fn pill(text: &str, on_press: impl Fn(&gtk::Widget) + 'static) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 0); b.append(&gtk::Label::new(Some(text)));
    let g = gtk::GestureClick::new(); let b2 = b.clone(); g.connect_pressed(move |_, _, _, _| on_press(b2.upcast_ref())); b.add_controller(g); b
}
fn edit_toolbar() -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 0); bar.set_widget_name("editbar"); bar.append(&gtk::Label::new(Some("Editing")));
    let grip = pill("⠿ Bar", |_| {}); grip.set_tooltip_text(Some("Drag the bar up or down to move it to the top or the bottom of the screen"));
    let drag = gtk::GestureDrag::new(); let start = Rc::new(Cell::new(0.0));
    { let start = start.clone(); drag.connect_drag_begin(move |_, _, y| start.set(y)); }
    drag.connect_drag_end(move |_, _, dy| { let (_, h) = monitor_size(); let base = if bar_bottom() { h as f64 - 30.0 } else { 0.0 }; set_bar_position(if base + start.get() + dy > h as f64 / 2.0 { "bottom" } else { "top" }); });
    grip.add_controller(drag); bar.append(&grip);
    bar.append(&pill("+ Add", |w| add_menu(w))); bar.append(&pill("✓ Done", |_| { let _ = std::fs::remove_file(edit_marker()); spawn("bar-run"); })); bar
}

/// battery drawn with the percentage inside (state: 0 normal, 1 low, 2 charging)
fn draw_battery(w: &gtk::DrawingArea, cr: &gtk::cairo::Context, height: i32, (pct, state): (i32, u8)) {
    let c = w.color(); let (bw, bh) = (28.0, 15.0); let y = (height as f64 - bh) / 2.0;
    let rr = |cr: &gtk::cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64| { cr.new_sub_path(); cr.arc(x + w - r, y + r, r, -1.5708, 0.0); cr.arc(x + w - r, y + h - r, r, 0.0, 1.5708); cr.arc(x + r, y + h - r, r, 1.5708, 3.1416); cr.arc(x + r, y + r, r, 3.1416, 4.7124); cr.close_path(); };
    let (cr_, cg, cb) = (c.red() as f64, c.green() as f64, c.blue() as f64);
    let fillc = match state { 2 => (0.65, 0.89, 0.63), 1 => (0.95, 0.47, 0.47), _ => (cr_, cg, cb) };
    cr.set_line_width(1.2); rr(cr, 0.8, y + 0.6, bw, bh - 1.2, 4.0); cr.set_source_rgba(cr_, cg, cb, 0.8); let _ = cr.stroke();
    rr(cr, bw + 1.8, y + 4.5, 2.2, 6.0, 1.0); let _ = cr.fill();
    let fw = ((bw - 3.0) * pct.clamp(0, 100) as f64 / 100.0).max(0.0);
    cr.save().ok(); rr(cr, 2.2, y + 2.0, bw - 3.0, bh - 4.0, 2.6); cr.clip(); cr.set_source_rgb(fillc.0, fillc.1, fillc.2); cr.rectangle(2.2, y, fw, bh); let _ = cr.fill(); cr.restore().ok();
    cr.select_font_face("sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Bold); cr.set_font_size(9.5);
    let t = format!("{pct}"); let e = cr.text_extents(&t).unwrap(); let (tx, ty) = (1.0 + (bw - e.width()) / 2.0 - e.x_bearing(), y + (bh + e.height()) / 2.0);
    cr.save().ok(); cr.rectangle(0.0, 0.0, 2.2 + fw, 100.0); cr.clip(); cr.set_source_rgb(0.08, 0.07, 0.09); cr.move_to(tx, ty); let _ = cr.show_text(&t); cr.restore().ok();
    cr.save().ok(); cr.rectangle(2.2 + fw, 0.0, 100.0, 100.0); cr.clip(); cr.set_source_rgb(cr_, cg, cb); cr.move_to(tx, ty); let _ = cr.show_text(&t); cr.restore().ok();
}
thread_local! { static MARGIN_LEFT: Cell<i32> = Cell::new(0); static CUR_OUT: RefCell<String> = RefCell::new(String::new()); } // connector of the screen whose bar is being built
thread_local! { static BSCALE: Cell<f64> = Cell::new(0.0); }
/// Text and icons follow "Bar height": 1.0 at the default 28px, clamped so a tiny or huge bar stays readable
fn bscale() -> f64 { BSCALE.with(|b| { if b.get() == 0.0 { b.set((load_cfg()["height"].as_f64().unwrap_or(28.0) / 28.0).clamp(0.6, 1.6)); } b.get() }) }
fn px(n: i32) -> i32 { ((n as f64 * bscale()).round() as i32).max(8) }
thread_local! { static ACTIVE: RefCell<Option<glib::WeakRef<gtk::Widget>>> = RefCell::new(None); static GEN: Cell<u64> = Cell::new(0); }
fn clear_active() { if let Some(w) = ACTIVE.with(|a| a.borrow_mut().take()).and_then(|w| w.upgrade()) { w.remove_css_class("active"); } }
/// Mark the module "active" while the popup it opened (wbpanel / control center) is still on screen. Only one module is ever active:
/// opening another popup moves the mark, and a stale timer of an older click can no longer bring it back.
fn track_open(w: &gtk::Widget, cmd: &str) {
    let uid = std::fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m)).unwrap_or(1000);
    let marker = if cmd.contains("rsnotify") { Some(format!("/run/user/{uid}/rsnotify.open")) } else { None };
    if marker.is_none() && !(cmd.starts_with("wbpanel") || cmd.starts_with("wbmenu")) { return; }
    let pid = format!("/run/user/{uid}/wbpanel.pid");
    let was_open = marker.as_ref().map(|m| std::path::Path::new(m).exists()).unwrap_or(false);
    let was_panel = std::fs::read_to_string(&pid).ok().and_then(|p| p.split_whitespace().next().and_then(|x| x.parse::<u32>().ok())).map(|p| std::path::Path::new(&format!("/proc/{p}")).exists()).unwrap_or(false);
    let same = ACTIVE.with(|a| a.borrow().as_ref().and_then(|x| x.upgrade()).map(|x| &x == w).unwrap_or(false));
    clear_active(); let gen = GEN.with(|g| { g.set(g.get() + 1); g.get() });
    if (was_open || was_panel) && same { return; } // clicking the active module again closes its popup
    ACTIVE.with(|a| *a.borrow_mut() = Some(w.downgrade())); let (w, mut ticks) = (w.clone(), 0);
    glib::timeout_add_local(std::time::Duration::from_millis(300), move || {
        if GEN.with(|g| g.get()) != gen { return glib::ControlFlow::Break; } // a newer click took over
        ticks += 1;
        let alive = match &marker { Some(m) => std::path::Path::new(m).exists(), None => std::fs::read_to_string(&pid).ok().and_then(|p| p.split_whitespace().next().and_then(|x| x.parse::<u32>().ok())).map(|p| std::fs::read_to_string(format!("/proc/{p}/cmdline")).map(|c| c.contains("wbpanel")).unwrap_or(false)).unwrap_or(false) };
        if ticks == 1 || alive { w.add_css_class("active"); }
        if ticks > 8 && !alive { w.remove_css_class("active"); clear_active(); return glib::ControlFlow::Break; }
        glib::ControlFlow::Continue
    });
}
/// icon (themed mode only) + label inside a box named after the module, so style.css `#cpu {{ padding }}` applies to it
fn module_box(id: &str, conf: &Value) -> (gtk::Box, gtk::Label) {
    let base = id.split('#').next().unwrap_or(id);
    let hb = gtk::Box::new(gtk::Orientation::Horizontal, 4); hb.set_widget_name(&base.replace('/', "-").replace("niri-", "")); hb.add_css_class("mod");
    let lbl = gtk::Label::new(None); lbl.set_widget_name(base);
    let img = gtk::Image::new(); img.set_visible(false); img.set_pixel_size(px(if base == "custom/distro" { setting("distro_size").as_i64().unwrap_or(16) as i32 } else { 16 })); img.set_widget_name("baricon");
    hb.append(&img); hb.append(&lbl);
    let out = CUR_OUT.with(|c| c.borrow().clone()); let conf2 = conf.clone(); let g = gtk::GestureClick::new(); g.set_button(0);
    g.connect_pressed(move |g, _, _, _| {
        let key = match g.current_button() { 1 => "on-click", 2 => "on-click-middle", 3 => "on-click-right", _ => "" };
        if let Some(c) = conf2.get(key).and_then(|v| v.as_str()) {
            // popups open right under the widget that was clicked: pass its horizontal centre (screen pixels)
            let at = g.widget().and_then(|w| { let root = w.root()?.upcast::<gtk::Widget>(); let b = w.compute_bounds(&root)?; Some((b.x() + b.width() / 2.0) as i32 + MARGIN_LEFT.with(|m| m.get())) });
            match at { Some(x) if c.starts_with("wbpanel ") && !c.contains("--at") => spawn(&format!("{c} --at {x} --out {out}")), _ => spawn(c) }
            if let Some(w) = g.widget() { track_open(&w, c); } }
    }); hb.add_controller(g);
    let conf3 = conf.clone(); let is_vol = base == "pulseaudio";
    let sc = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    sc.connect_scroll(move |_, _, dy| {
        let up = dy < 0.0; let key = if up { "on-scroll-up" } else { "on-scroll-down" };
        if let Some(c) = conf3.get(key).and_then(|v| v.as_str()) { spawn(c); }
        else if is_vol { spawn(&format!("pamixer {} {}", if up { "-i" } else { "-d" }, conf3.get("scroll-step").and_then(|v| v.as_i64()).unwrap_or(3))); }
        glib::Propagation::Stop });
    hb.add_controller(sc); (hb, lbl)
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

// ---------- our own tray context menu: a glass card under the bar, with submenus and checkmarks ----------
thread_local! { static OVERFLOW: RefCell<Option<(Vec<Option<gdk::Paintable>>, Rc<dyn Fn(i32)>)>> = RefCell::new(None); }
fn clone_entries(v: &[traymenu::Entry]) -> Vec<traymenu::Entry> { v.iter().map(|e| traymenu::Entry { id: e.id, label: e.label.clone(), enabled: e.enabled, sep: e.sep, check: e.check, icon: e.icon.clone(), kids: clone_entries(&e.kids) }).collect() }
fn menu_fill(card: &gtk::Box, items: Rc<Vec<traymenu::Entry>>, parent: Option<Rc<Vec<traymenu::Entry>>>, key: &str, close: Rc<dyn Fn()>) {
    while let Some(c) = card.first_child() { card.remove(&c); }
    let flat = |b: &gtk::Button| b.set_has_frame(false);
    if let Some(p) = &parent { let b = gtk::Button::with_label("‹  Back"); flat(&b); let (card_c, p, key_c, close_c) = (card.clone(), p.clone(), key.to_string(), close.clone()); b.connect_clicked(move |_| menu_fill(&card_c, p.clone(), None, &key_c, close_c.clone())); card.append(&b); }
    let mut last_sep = true;
    for (i, e) in items.iter().enumerate() {
        if e.sep { if !last_sep && i + 1 < items.len() { card.append(&gtk::Separator::new(gtk::Orientation::Horizontal)); last_sep = true; } continue; } last_sep = false;
        let b = gtk::Button::new(); flat(&b); b.set_sensitive(e.enabled);
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        if e.check.is_some() { let mark = gtk::Label::new(Some(if e.check == Some(true) { "✓" } else { "" })); mark.set_width_chars(2); mark.add_css_class("check"); row.append(&mark); }
        if key == "__overflow" { if let Some(pb) = OVERFLOW.with(|o| o.borrow().as_ref().and_then(|(p, _)| p.get(e.id as usize).cloned().flatten())) { let im = gtk::Image::from_paintable(Some(&pb)); im.set_pixel_size(18); row.append(&im); } }
        else if !e.icon.is_empty() && gtk::IconTheme::for_display(&display()).has_icon(&e.icon) { let im = gtk::Image::from_icon_name(&e.icon); im.set_pixel_size(16); row.append(&im); }
        let l = gtk::Label::new(Some(&e.label)); l.set_xalign(0.0); l.set_hexpand(true); row.append(&l);
        if !e.kids.is_empty() { let a = gtk::Label::new(Some("›")); a.add_css_class("arrow"); row.append(&a); }
        b.set_child(Some(&row)); card.append(&b);
        let (id, key2, close2, card2, me) = (e.id, key.to_string(), close.clone(), card.clone(), items.clone());
        if e.kids.is_empty() { b.connect_clicked(move |_| { if key2 == "__overflow" { OVERFLOW.with(|o| if let Some((_, cb)) = &*o.borrow() { cb(id) }); } else { let k = key2.clone(); std::thread::spawn(move || traymenu::click(&k, id)); } close2(); }); }
        else { b.connect_clicked(move |_| { let sub = Rc::new(me.iter().find(|x| x.id == id).map(|x| clone_entries(&x.kids)).unwrap_or_default()); menu_fill(&card2, sub, Some(me.clone()), &key2, close2.clone()); }); }
    }
}
fn menu_css() -> gtk::CssProvider {
    let st = setting("scheme"); let light = st.as_str() == Some("light"); let acc = setting("accent").as_str().unwrap_or("#6750a4").to_string();
    let sr = |l: bool| setting("surf")[if l { "light" } else { "dark" }].as_str().map(String::from); let (bg, fg, dim, line) = if light { (format!("rgba({},0.93)", sr(true).unwrap_or("254,247,255".into())), "#1d1b20", "rgba(29,27,32,0.55)", "rgba(0,0,0,0.10)") } else { (format!("rgba({},0.92)", sr(false).unwrap_or("32,30,36".into())), "#e6e0e9", "rgba(230,224,233,0.55)", "rgba(255,255,255,0.10)") };
    let css = gtk::CssProvider::new(); css.load_from_data(&format!("window.tmenu {{ background: transparent; }} #tmenu {{ background: {bg}; border-radius: 24px; border: 1px solid {line}; padding: 8px; }} #tmenu * {{ color: {fg}; font-size: 13px; text-shadow: none; }}
        #tmenu button {{ background: transparent; border: none; box-shadow: none; border-radius: 12px; padding: 7px 12px; min-height: 0; }} #tmenu button:hover {{ background: {acc}; }} #tmenu button:hover * {{ color: #ffffff; }} #tmenu button:disabled label {{ color: {dim}; }}
        #tmenu separator {{ background: {line}; min-height: 1px; margin: 5px 8px; }} #tmenu .check {{ color: {acc}; font-weight: bold; }} #tmenu button:hover .check {{ color: #ffffff; }} #tmenu .arrow {{ color: {dim}; }}"));
    gtk::style_context_add_provider_for_display(&display(), &css, gtk::STYLE_PROVIDER_PRIORITY_USER + 2);
    css
}
fn show_tray_menu(anchor: &gtk::Widget, key: String, entries: Vec<traymenu::Entry>) {
    let css = menu_css();
    let root = anchor.root().map(|r| r.upcast::<gtk::Widget>()); let (cx, bar_h) = match &root { Some(r) => (anchor.compute_point(r, &gtk::graphene::Point::new(0.0, 0.0)).map(|p| p.x() as i32).unwrap_or(0) + anchor.width() / 2, r.height()), None => (0, 28) };
    let catcher = gtk::Window::new(); catcher.add_css_class("tmenu"); catcher.init_layer_shell(); catcher.set_namespace(Some("wbpanel-catcher")); catcher.set_layer(Layer::Overlay);
    for e in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] { catcher.set_anchor(e, true); } catcher.set_exclusive_zone(-1);
    let win = gtk::Window::new(); win.add_css_class("tmenu"); win.init_layer_shell(); win.set_namespace(Some("wbpanel")); win.set_layer(Layer::Overlay); win.set_keyboard_mode(KeyboardMode::OnDemand);
    let edge = if bar_bottom() { Edge::Bottom } else { Edge::Top }; win.set_anchor(edge, true); win.set_anchor(Edge::Left, true); win.set_margin(edge, bar_h + 4);
    let (sw, _) = monitor_size(); let w = 230; win.set_margin(Edge::Left, (cx - w / 2).clamp(6, (sw - w - 6).max(6)));
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0); card.set_widget_name("tmenu"); card.set_size_request(w, -1); win.set_child(Some(&card));
    let close = { let (c, wn, css) = (catcher.clone(), win.clone(), css.clone()); move || { gtk::style_context_remove_provider_for_display(&display(), &css); wn.close(); c.close(); } };
    let close: Rc<dyn Fn()> = Rc::new(close);
    menu_fill(&card, Rc::new(entries), None, &key, close.clone());
    { let c = close.clone(); let g = gtk::GestureClick::new(); g.connect_pressed(move |_, _, _, _| c()); catcher.add_controller(g); }
    { let c = close.clone(); let k = gtk::EventControllerKey::new(); k.connect_key_pressed(move |_, key, _, _| { if key == gdk::Key::Escape { c(); } glib::Propagation::Proceed }); win.add_controller(k); }
    catcher.present(); win.present();
}

// ---------- tray ----------
struct TItem { key: String, id: String, title: String, pb: Option<gdk::Paintable> }
/// click handling of one tray icon: left/middle go to the app, right opens our own menu (or the app's when it has none)
fn attach_tray(w: &gtk::Widget, key: String, tx: std::sync::mpsc::Sender<tray::Cmd>) {
    let g = gtk::GestureClick::new(); g.set_button(0);
    g.connect_pressed(move |g, _, x, y| { let b = g.current_button(); let Some(wd) = g.widget() else { return };
        if b == 3 { let (key, tx3, wc) = (key.clone(), tx.clone(), wd.clone()); let (rtx, rrx) = std::sync::mpsc::channel(); let k2 = key.clone(); std::thread::spawn(move || { let _ = rtx.send(traymenu::fetch(&k2)); });
            glib::timeout_add_local(std::time::Duration::from_millis(40), move || match rrx.try_recv() {
                Ok(Some(v)) if !v.is_empty() => { show_tray_menu(&wc, key.clone(), v); glib::ControlFlow::Break }
                Ok(_) => { let _ = tx3.send(tray::Cmd::Click(key.clone(), 3, x as i32, y as i32)); glib::ControlFlow::Break } // no dbusmenu: let the app draw its own
                Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue, Err(_) => glib::ControlFlow::Break }); }
        else { let _ = tx.send(tray::Cmd::Click(key.clone(), b, x as i32, y as i32)); } });
    w.add_controller(g);
}
fn tray_icon(it: &tray::Item) -> Option<gdk::Paintable> {
    let theme = gtk::IconTheme::for_display(&display()); if !it.theme_path.is_empty() { theme.add_search_path(&it.theme_path); }
    if !it.icon.is_empty() && theme.has_icon(&it.icon) { return Some(theme.lookup_icon(&it.icon, &[], 18, 1, gtk::TextDirection::None, gtk::IconLookupFlags::empty()).upcast()); }
    it.pixmap.as_ref().map(|(w, h, d)| gdk::MemoryTexture::new(*w, *h, gdk::MemoryFormat::A8r8g8b8, &glib::Bytes::from(d), (*w * 4) as usize).upcast())
}
/// Tray: hidden while empty; with more icons than `tray_max` only the pinned ones stay on the bar and the rest go behind a chevron.
fn tray_widget(cfg: &Value) -> gtk::Widget {
    let conf = cfg.get("tray").cloned().unwrap_or(Value::Null);
    let ignore: Vec<String> = conf["ignore-list"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let pinned: Vec<String> = setting("tray_pinned").as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let max = setting("tray_max").as_u64().unwrap_or(4).max(1) as usize;
    let bx = gtk::Box::new(gtk::Orientation::Horizontal, conf["spacing"].as_i64().unwrap_or(8) as i32); bx.set_widget_name("tray"); bx.set_visible(false);
    let Some((rx, tx)) = tray::start(ignore) else { return bx.upcast() };
    let items: Rc<RefCell<Vec<TItem>>> = Rc::new(RefCell::new(vec![]));
    let layout = { let (bx, items, tx) = (bx.clone(), items.clone(), tx.clone()); Rc::new(move || {
        while let Some(c) = bx.first_child() { bx.remove(&c); }
        let it = items.borrow();
        let cache = format!("{}/.cache/niri-rust", home()); let _ = std::fs::create_dir_all(&cache);
        let _ = std::fs::write(format!("{cache}/tray-items.json"), serde_json::to_string(&it.iter().map(|t| serde_json::json!({"id": t.id, "title": t.title})).collect::<Vec<_>>()).unwrap_or_default());
        if it.is_empty() { bx.set_visible(false); return; }
        let all: Vec<usize> = (0..it.len()).collect();
        let (shown, over): (Vec<usize>, Vec<usize>) = if it.len() <= max { (all, vec![]) } else {
            let mut sh: Vec<usize> = all.iter().filter(|i| pinned.contains(&it[**i].id)).cloned().collect(); if sh.is_empty() { sh = all.iter().take(max).cloned().collect(); } sh.truncate(max);
            let rest = all.iter().filter(|i| !sh.contains(i)).cloned().collect(); (sh, rest) };
        let mk = |t: &TItem| { let img = gtk::Image::new(); img.set_pixel_size(px(18)); if let Some(p) = &t.pb { img.set_paintable(Some(p)); } img.add_css_class("trayicon"); img.set_tooltip_text(Some(&t.title)); attach_tray(img.upcast_ref(), t.key.clone(), tx.clone()); img };
        for i in shown { bx.append(&mk(&it[i])); }
        if !over.is_empty() {
            let ch = gtk::Image::from_icon_name("pan-down-symbolic"); ch.add_css_class("trayicon"); ch.set_tooltip_text(Some(&format!("{} more", over.len())));
            let (items2, tx2) = (items.clone(), tx.clone()); let g = gtk::GestureClick::new();
            g.connect_pressed(move |g, _, _, _| { let Some(w) = g.widget() else { return };
                let it = items2.borrow(); let entries: Vec<traymenu::Entry> = over.iter().map(|i| traymenu::Entry { id: *i as i32, label: it[*i].title.clone(), enabled: true, sep: false, check: None, icon: String::new(), kids: vec![] }).collect();
                let pbs: Vec<Option<gdk::Paintable>> = it.iter().map(|t| t.pb.clone()).collect(); let keys: Vec<String> = it.iter().map(|t| t.key.clone()).collect(); let tx3 = tx2.clone();
                OVERFLOW.with(|o| *o.borrow_mut() = Some((pbs, Rc::new(move |i| { let _ = tx3.send(tray::Cmd::Click(keys[i as usize].clone(), 1, 0, 0)); }))));
                show_tray_menu(&w, "__overflow".into(), entries); });
            ch.add_controller(g); bx.append(&ch);
        }
        bx.set_visible(true);
    }) };
    let items2 = items.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(300), move || {
        let mut changed = false;
        while let Ok(ev) = rx.try_recv() { changed = true; match ev {
            tray::Ev::Add(it) => { let pb = tray_icon(&it); items2.borrow_mut().push(TItem { key: it.key, id: if it.id.is_empty() { it.title.clone() } else { it.id }, title: it.title, pb }); }
            tray::Ev::Remove(k) => items2.borrow_mut().retain(|x| x.key != k) } }
        if changed { layout(); }
        glib::ControlFlow::Continue });
    bx.upcast()
}

/// icon of an app from its niri app_id: desktop file first, then the icon theme
fn app_icon(app: &str) -> Option<gio::Icon> {
    thread_local! { static CACHE: RefCell<std::collections::HashMap<String, Option<gio::Icon>>> = Default::default(); }
    if let Some(hit) = CACHE.with(|c| c.borrow().get(app).cloned()) { return hit; }
    let low = app.to_lowercase(); let mut found: Option<gio::Icon> = None;
    for id in [app.to_string(), low.clone(), format!("{app}.desktop"), format!("{low}.desktop")] { if let Some(d) = gio_unix::DesktopAppInfo::new(&if id.ends_with(".desktop") { id } else { format!("{id}.desktop") }) { found = gio::prelude::AppInfoExt::icon(&d); if found.is_some() { break; } } }
    if found.is_none() { found = gio::AppInfo::all().into_iter().find(|a| a.id().map(|i| i.to_lowercase().trim_end_matches(".desktop") == low).unwrap_or(false)).and_then(|a| a.icon()); }
    if found.is_none() && gtk::IconTheme::for_display(&display()).has_icon(&low) { found = Some(gio::ThemedIcon::new(&low).upcast()); }
    CACHE.with(|c| c.borrow_mut().insert(app.to_string(), found.clone())); found
}
fn build(id: &str, cfg: &Value) -> Option<gtk::Widget> {
    let base = id.split('#').next().unwrap_or(id);
    let conf = cfg.get(id).or_else(|| cfg.get(base)).cloned().unwrap_or(Value::Null);
    let fmt = |k: &str, d: &str| conf.get(k).and_then(|v| v.as_str()).unwrap_or(d).to_string();
    match base {
        "tray" => Some(tray_widget(cfg)),
        "custom/distro" | "custom/power" | "custom/notify" | "custom/display" | "custom/screenshot" | "custom/colorpicker" => { let (eb, l) = module_box(id, &conf); put(&l, &fmt("format", "")); Some(eb.upcast()) }
        "clock" => {
            let (eb, l) = module_box(id, &conf); let f = fmt("format", "{:%H:%M}"); let f = f.trim_start_matches("{:").trim_end_matches('}').to_string();
            let tf = fmt("tooltip-format", ""); let tf = tf.trim_start_matches("{:").trim_end_matches('}').to_string(); let eb2 = eb.clone();
            every(if f.contains("%S") { 1 } else { 5 }, move || { if let Ok(n) = glib::DateTime::now_local() { if let Ok(s) = n.format(&f) { put(&l, &s); } if !tf.is_empty() { if let Ok(t) = n.format(&tf) { eb2.set_tooltip_text(Some(&t)); } } } });
            Some(eb.upcast())
        }
        "custom/ai" => { // AI usage from local logs (claude / codex / custom commands), see bin/wbai
            let mut conf = conf.clone(); if !conf.is_object() { conf = serde_json::json!({}); } if conf.get("on-click").is_none() { conf["on-click"] = serde_json::json!("wbpanel ai"); }
            let (eb, l) = module_box(id, &conf); eb.set_tooltip_text(Some("AI usage: click for details"));
            let (tx, rx) = std::sync::mpsc::channel::<String>(); std::thread::spawn(move || loop { let _ = tx.send(sh("wbai bar")); std::thread::sleep(std::time::Duration::from_secs(60)); });
            let (eb2, mut prev) = (eb.clone(), vec![]); // second output line = "warn" or "crit" when a limit is nearly used up
            glib::timeout_add_local(std::time::Duration::from_millis(500), move || { while let Ok(s) = rx.try_recv() { let (txt, lvl) = s.split_once('\n').unwrap_or((&s, "")); put(&l, txt); set_classes(&eb2, &if lvl.is_empty() { vec![] } else { vec![format!("ai-{}", lvl.trim())] }, &mut prev); } glib::ControlFlow::Continue }); Some(eb.upcast()) }
        "custom/resources" => { // CPU, memory, temperature and disk in one widget; which ones, and how, is chosen in Niriel > Top bar
            let mut conf = conf.clone(); if !conf.is_object() { conf = serde_json::json!({}); } if conf.get("on-click").is_none() { conf["on-click"] = serde_json::json!("wbpanel resources"); }
            let (eb, l) = module_box(id, &conf); let items: Vec<String> = setting("resources_items").as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_else(|| vec!["cpu".into(), "memory".into()]);
            let style = setting("resources_style").as_str().unwrap_or("icons").to_string(); let mut prev = (0u64, 0u64); let eb2 = eb.clone();
            every(3, move || {
                let parts: Vec<String> = items.iter().filter_map(|it| { let (icon, name, v) = match it.as_str() {
                    "cpu" => ("\u{F0EE0}", "CPU", format!("{:.0}%", cpu_pct(&mut prev))), "memory" => ("\u{F035B}", "RAM", format!("{:.0}%", mem_pct().0)),
                    "temp" => ("\u{F050F}", "Temp", std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp").ok().and_then(|s| s.trim().parse::<f64>().ok()).map(|t| format!("{:.0}°", t / 1000.0))?),
                    "disk" => ("\u{F02CA}", "Disk", sh("df --output=pcent / | tail -1").trim().to_string()), _ => return None };
                    Some(match style.as_str() { "labels" => format!("{name} {v}"), "compact" => v, _ => format!("{icon}\u{2002}{v}") }) }).collect();
                put(&l, &parts.join(if style == "compact" { " · " } else { "  " })); eb2.set_tooltip_text(Some("Resources: click for details"));
            }); Some(eb.upcast()) }
        "cpu" => { let (eb, l) = module_box(id, &conf); let f = fmt("format", "{usage}%"); let mut prev = (0u64, 0u64);
            every(conf.get("interval").and_then(|v| v.as_u64()).unwrap_or(5) as u32, move || { put(&l, &f.replace("{usage}", &format!("{:.0}", cpu_pct(&mut prev)))); }); Some(eb.upcast()) }
        "memory" => { let (eb, l) = module_box(id, &conf); let f = fmt("format", "{percentage}%"); let eb2 = eb.clone();
            every(10, move || { let (p, u, t) = mem_pct(); put(&l, &f.replace("{percentage}", &format!("{:.0}", p))); eb2.set_tooltip_text(Some(&format!("{:.1} / {:.1} GiB", u, t))); }); Some(eb.upcast()) }
        "temperature" => { let (eb, l) = module_box(id, &conf); let f = fmt("format", "{temperatureC}°C");
            every(5, move || { let t = std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp").ok().and_then(|s| s.trim().parse::<f64>().ok()).map(|v| v / 1000.0); if let Some(t) = t { put(&l, &f.replace("{temperatureC}", &format!("{:.0}", t))); } }); Some(eb.upcast()) }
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
            let (ia, id_) = (icon("active"), icon("default")); let bx2 = bx.clone(); let mine = CUR_OUT.with(|c| c.borrow().clone());
            on_niri(move || {
                let wss = niri_json("workspaces"); let Some(arr) = wss.as_array() else { return };
                // each bar shows the workspaces of its own screen (the first screen when no connector is known)
                let out = if !mine.is_empty() && arr.iter().any(|w| w["output"].as_str() == Some(&mine)) { mine.clone() } else { arr.iter().filter_map(|w| w["output"].as_str()).min().unwrap_or("").to_string() };
                // global numbering (same order as `wsnum`): laptop screen first, then the others left to right; every bar shows all of them
                let global = setting("ws_global").as_bool().unwrap_or(true);
                let outs = niri_json("outputs"); let okey = |n: &str| (!(n.starts_with("eDP") || n.starts_with("LVDS")), outs[n]["logical"]["x"].as_i64().unwrap_or(0), outs[n]["logical"]["y"].as_i64().unwrap_or(0), n.to_string());
                let mut list: Vec<&Value> = arr.iter().filter(|w| global || w["output"].as_str().unwrap_or("") == out).collect();
                if global { list.sort_by_key(|w| (okey(w["output"].as_str().unwrap_or("")), w["idx"].as_i64().unwrap_or(0))); } else { list.sort_by_key(|w| w["idx"].as_i64().unwrap_or(0)); }
                let mut gn = 0;
                while let Some(c) = bx2.first_child() { bx2.remove(&c); }
                let wins = if f == "apps" { niri_json("windows") } else { Value::Null };
                for w in list {
                    gn += 1; let idx = if global { gn } else { w["idx"].as_i64().unwrap_or(0) }; let widx = w["idx"].as_i64().unwrap_or(0); let active = w["is_active"].as_bool().unwrap_or(false) || w["is_focused"].as_bool().unwrap_or(false);
                    let txt = if f.is_empty() { String::new() } else { f.replace("{index}", &idx.to_string()).replace("{icon}", if active { &ia } else { &id_ }) };
                    let b = if f == "apps" {
                        // the workspace shows the icons of the apps on it (a dot when it is empty)
                        let wid = w["id"].as_i64().unwrap_or(-1); let b = gtk::Button::new(); let row = gtk::Box::new(gtk::Orientation::Horizontal, 3);
                        let apps: Vec<String> = wins.as_array().map(|a| a.iter().filter(|x| x["workspace_id"].as_i64() == Some(wid)).filter_map(|x| x["app_id"].as_str().map(String::from)).collect()).unwrap_or_default();
                        for app in apps.iter().take(3) { let img = gtk::Image::new(); img.set_pixel_size(px(16)); match app_icon(app) { Some(ic) => img.set_from_gicon(&ic), None => img.set_icon_name(Some("application-x-executable")) } row.append(&img); }
                        if apps.len() > 3 { let more = gtk::Label::new(Some(&format!("+{}", apps.len() - 3))); more.add_css_class("more"); row.append(&more); }
                        if apps.is_empty() { row.append(&gtk::Label::new(Some(if active { if ia.is_empty() { "●" } else { &ia } } else if id_.is_empty() { "○" } else { &id_ }))); }
                        b.set_child(Some(&row)); b
                    } else { gtk::Button::with_label(&txt) }; b.set_has_frame(false); b.set_focusable(false); b.set_valign(gtk::Align::Center); // shapes (pill, lines, numbers) are sized by CSS and centred in the bar
                    if active { b.add_css_class("active"); b.add_css_class("focused"); }
                    let o2 = w["output"].as_str().unwrap_or(&out).to_string(); b.connect_clicked(move |_| spawn(&if global { format!("wsnum focus {idx}") } else { format!("niri msg action focus-monitor '{o2}'; niri msg action focus-workspace {widx}") })); bx2.append(&b);
                }
            });
            Some(bx.upcast())
        }
        "niri/window" => {
            let (eb, l) = module_box(id, &conf); let mx = conf.get("max-length").and_then(|v| v.as_u64()).unwrap_or(60) as usize;
            let img = eb.first_child().and_then(|w| w.downcast::<gtk::Image>().ok());
            on_niri(move || { let fw = niri_json("focused-window"); let t = fw["title"].as_str().unwrap_or("").to_string(); put(&l, &if t.chars().count() > mx { format!("{}…", t.chars().take(mx).collect::<String>()) } else { t });
                // Settings → Modules → Widget options → "App icon in the window title"
                if let Some(img) = &img { match (setting("window_icon").as_bool().unwrap_or(true), fw["app_id"].as_str().and_then(app_icon)) { (true, Some(ic)) => { img.set_from_gicon(&ic); img.set_visible(true); } _ => img.set_visible(false) } } });
            Some(eb.upcast())
        }
        "custom/media" => {  // now playing, straight from playerctl: hidden when nothing plays; click pause/play, middle next, right previous, scroll next/previous
            let mut conf = conf.clone(); if !conf.is_object() { conf = serde_json::json!({}); }
            for (k, v) in [("on-click", "wbpanel media"), ("on-click-middle", "playerctl play-pause"), ("on-click-right", "playerctl next"), ("on-scroll-up", "playerctl next"), ("on-scroll-down", "playerctl previous")] { conf[k] = serde_json::json!(v); }  // always: the old waybar entry in config.jsonc made a click pause
            let (eb, l) = module_box(id, &conf); let img: Option<gtk::Image> = None; // an equalizer replaces the app icon
            let (playing, phase) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(0.0f64)));
            let eq = gtk::DrawingArea::new(); eq.set_content_width(px(18)); eq.set_content_height(px(14)); eq.set_valign(gtk::Align::Center); eb.prepend(&eq);
            { let (pl, ph) = (playing.clone(), phase.clone()); eq.set_draw_func(move |w, cr, aw, ah| { let c = w.color(); cr.set_source_rgba(c.red() as f64, c.green() as f64, c.blue() as f64, c.alpha() as f64);
                for i in 0..4 { let k = if pl.get() { 0.25 + 0.75 * ((ph.get() * 1.7 + i as f64 * 1.3).sin() * (ph.get() * 0.9 + i as f64 * 0.7).cos()).abs() } else { 0.2 }; let (bw, h) = (aw as f64 / 4.0, k * ah as f64);
                    cr.rectangle(i as f64 * bw + 1.0, ah as f64 - h, bw - 2.5, h); let _ = cr.fill(); } }); }
            { let (eq2, pl, ph) = (eq.clone(), playing.clone(), phase.clone()); glib::timeout_add_local(std::time::Duration::from_millis(110), move || { if pl.get() { ph.set(ph.get() + 0.35); eq2.queue_draw(); } glib::ControlFlow::Continue }); }
            let upd = { let (eb, l, pl, eq) = (eb.clone(), l.clone(), playing.clone(), eq.clone()); move || {
                let out = sh("playerctl metadata --format '{{status}}§{{playerName}}§{{artist}}§{{title}}§{{album}}§' 2>/dev/null");
                let f: Vec<&str> = out.split('§').collect(); if f.len() < 5  // a trailing § keeps empty fields (sh() trims whitespace)
                     || f[0].is_empty() || f[0] == "Stopped" {  // nothing playing: a dim placeholder (Settings → Modules can hide it instead)
                    if setting("media_hide_idle").as_bool().unwrap_or(true) { eb.set_visible(false); return; }
                    pl.set(false); eq.queue_draw(); eb.set_visible(true); eb.add_css_class("paused"); l.set_visible(true); l.set_text("Nothing playing"); eb.set_tooltip_text(Some("No player is running"));
                    if let Some(img) = &img { img.set_icon_name(Some("audio-x-generic-symbolic")); img.set_visible(true); } return; }
                let (status, player, artist, title, album) = (f[0], f[1], f[2], f[3], f[4]); eb.set_visible(true);
                let (mode, mx, icon) = (setting("media_label").as_str().unwrap_or("title_artist").to_string(), setting("media_max").as_i64().unwrap_or(36) as usize, setting("media_icon").as_bool().unwrap_or(true));
                let text = match mode.as_str() { "icon" => String::new(), "title" => title.to_string(), _ => if artist.is_empty() { title.to_string() } else { format!("{artist} - {title}") } };
                l.set_text(&if text.chars().count() > mx { format!("{}…", text.chars().take(mx).collect::<String>()) } else { text }); l.set_visible(mode != "icon");
                if let Some(img) = &img { match (icon, app_icon(&player.to_lowercase())) { (true, Some(ic)) => img.set_from_gicon(&ic), _ => img.set_icon_name(Some(if status == "Playing" { "media-playback-start-symbolic" } else { "media-playback-pause-symbolic" })) } img.set_visible(true); }
                pl.set(status == "Playing"); eq.queue_draw();
                if status == "Playing" { eb.remove_css_class("paused"); } else { eb.add_css_class("paused"); }
                eb.set_tooltip_text(Some(&format!("{title}\n{artist}{}\n{player} · {status}", if album.is_empty() { String::new() } else { format!(" · {album}") }))); } };
            upd(); glib::timeout_add_seconds_local(2, move || { upd(); glib::ControlFlow::Continue });
            Some(eb.upcast())
        }
        b if b.starts_with("custom/") => {  // waybar "custom" modules: exec + interval, optional JSON {text,class,tooltip}
            let (eb, l) = module_box(id, &conf); let exec = conf.get("exec").and_then(|v| v.as_str()).unwrap_or("").to_string(); let json = conf.get("return-type").and_then(|v| v.as_str()) == Some("json");
            let iv = conf.get("interval").and_then(|v| v.as_u64()).unwrap_or(0) as u32; let eb2 = eb.clone(); let mut prev: Vec<String> = vec![];
            let hide_empty = b != "custom/battery";
            let batt = if b == "custom/battery" { Some(setting("battery_label").as_str().unwrap_or("right").to_string()) } else { None };
            let (sign, tint) = (setting("battery_sign").as_bool().unwrap_or(true), setting("battery_color").as_bool().unwrap_or(true));
            let gauge: Option<(gtk::DrawingArea, Rc<Cell<(i32, u8)>>)> = if batt.as_deref() == Some("inside") {
                let st = Rc::new(Cell::new((0, 0u8))); let da = gtk::DrawingArea::new(); da.set_content_width(px(32)); da.set_content_height(px(16)); da.set_valign(gtk::Align::Center);
                let st2 = st.clone(); da.set_draw_func(move |w, cr, _, h| draw_battery(w, cr, h, st2.get()));
                eb.append(&da); l.set_visible(false); Some((da, st)) } else { None };
            let upd = move || {
                let out = sh(&exec); let mut shown = out.clone();
                if json { if let Ok(j) = serde_json::from_str::<Value>(&out) {
                    let txt = j["text"].as_str().unwrap_or("").to_string(); shown = txt.clone();
                    let cls: Vec<String> = match &j["class"] { Value::String(s) => vec![s.clone()], Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(), _ => vec![] };
                    if let Some(mode) = &batt {
                        let mut it = txt.splitn(2, ' '); let (icon, pct) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
                        let n: i32 = pct.trim_end_matches('%').trim().parse().unwrap_or(0);
                        let state = if !tint { 0 } else if cls.iter().any(|c| c == "charging") { 2u8 } else if cls.iter().any(|c| c == "critical" || c == "low") { 1 } else { 0 };
                        let pct = if sign { pct.to_string() } else { pct.trim_end_matches('%').trim().to_string() };
                        match (mode.as_str(), &gauge) { ("inside", Some((da, st))) => { st.set((n, state)); da.queue_draw(); } ("left", _) => put(&l, &format!("{pct} {icon}")), ("hide", _) => put(&l, icon), ("percent", _) => put(&l, &pct), _ => put(&l, &format!("{icon} {pct}")) }
                    } else { put(&l, &txt); }
                    set_classes(&eb2, &if batt.is_some() && !tint { vec![] } else { cls.clone() }, &mut prev); if let Some(t) = j["tooltip"].as_str() { eb2.set_tooltip_text(Some(&t.replace("\\n", "\n"))); }
                } } else { put(&l, &out); }
                if hide_empty { eb2.set_visible(!shown.trim().is_empty()); }
            };
            let mut upd = upd; if iv > 0 { every(iv, upd); } else { upd(); }
            Some(eb.upcast())
        }
        _ => None,
    }
}

/// one bar window, on the given monitor (or the compositor's choice)
fn make_bar(cfg: &Value, mon: Option<&gdk::Monitor>) -> gtk::Window {
    CUR_OUT.with(|c| *c.borrow_mut() = mon.and_then(|m| m.connector()).map(|s| s.to_string()).unwrap_or_default());
    let win = gtk::Window::new(); win.set_widget_name("waybar"); win.set_decorated(false);
    win.init_layer_shell(); if let Some(m) = mon { win.set_monitor(Some(m)); } win.set_namespace(Some("waybar")); win.set_layer(Layer::Top);
    for e in [if bar_bottom() { Edge::Bottom } else { Edge::Top }, Edge::Left, Edge::Right] { win.set_anchor(e, true); }
    win.auto_exclusive_zone_enable();
    for (e, k) in [(Edge::Top, "margin-top"), (Edge::Right, "margin-right"), (Edge::Bottom, "margin-bottom"), (Edge::Left, "margin-left")] { win.set_margin(e, cfg[k].as_i64().unwrap_or(0) as i32); }
    win.set_default_size(-1, cfg["height"].as_i64().unwrap_or(26) as i32); MARGIN_LEFT.with(|m| m.set(cfg["margin-left"].as_i64().unwrap_or(0) as i32));
    let sp = cfg["spacing"].as_i64().unwrap_or(8) as i32; let root = gtk::CenterBox::new();
    let mut parts = vec![]; let edit = std::path::Path::new(&edit_marker()).exists();
    for sec in ["left", "center", "right"] {
        if sec == "left" { EDIT_W.with(|m| m.borrow_mut().clear()); EDIT_SEC.with(|v| v.borrow_mut().clear()); }
        let b = gtk::Box::new(gtk::Orientation::Horizontal, sp); b.set_valign(gtk::Align::Fill);
        if edit && sec == "left" { b.append(&edit_toolbar()); }
        if edit { b.set_size_request(60, -1); let si = secs().iter().position(|x| *x == sec).unwrap_or(2);
            let dt = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE);
            { let b2 = b.clone(); dt.connect_enter(move |_, _, _| { b2.add_css_class("sec-drop"); gdk::DragAction::MOVE }); } { let b2 = b.clone(); dt.connect_leave(move |_| b2.remove_css_class("sec-drop")); }
            { let b2 = b.clone(); dt.connect_drop(move |_, v, _, _| { b2.remove_css_class("sec-drop"); let Ok(d) = v.get::<String>() else { return false }; edit_move(&d, None, si); true }); } b.add_controller(dt); EDIT_SEC.with(|v| v.borrow_mut().push(b.clone())); }
        for m in cfg[format!("modules-{sec}")].as_array().cloned().unwrap_or_default() { if let Some((id, w)) = m.as_str().and_then(|id| build(id, &cfg).map(|w| (id, w))) {
            if edit { let o = gtk::Box::new(gtk::Orientation::Horizontal, 0); o.add_css_class("editing"); w.set_can_target(false); o.append(&w); o.set_tooltip_text(Some(id)); let id = id.to_string();
                let ds = gtk::DragSource::new(); ds.set_actions(gdk::DragAction::MOVE); { let id = id.clone(); ds.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&id.to_value()))); }
                { let o2 = o.clone(); ds.connect_drag_begin(move |src, _| { src.set_icon(Some(&gtk::WidgetPaintable::new(Some(&o2))), (o2.width() / 2) as i32, (o2.height() / 2) as i32); o2.add_css_class("dragging"); }); }   // the real module follows the pointer
                { let o2 = o.clone(); ds.connect_drag_end(move |_, _, _| o2.remove_css_class("dragging")); } o.add_controller(ds);
                let dt = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE);
                { let o2 = o.clone(); let me = id.clone(); dt.connect_motion(move |t, x, _| { let after = x > o2.width() as f64 / 2.0; o2.remove_css_class(if after { "drop-before" } else { "drop-after" }); o2.add_css_class(if after { "drop-after" } else { "drop-before" }); let _ = (&t, &me); gdk::DragAction::MOVE }); }
                { let o2 = o.clone(); dt.connect_leave(move |_| { o2.remove_css_class("drop-before"); o2.remove_css_class("drop-after"); }); }
                { let me = id.clone(); let o2 = o.clone(); dt.connect_drop(move |_, v, x, _| { o2.remove_css_class("drop-before"); o2.remove_css_class("drop-after"); let Ok(dragged) = v.get::<String>() else { return false }; if dragged == me { return false; } edit_move(&dragged, Some((&me, x > o2.width() as f64 / 2.0)), 0); true }); }
                o.add_controller(dt);
                EDIT_W.with(|m| m.borrow_mut().insert(id.clone(), o.clone()));
                let g = gtk::GestureClick::new(); g.set_button(1); { let id = id.clone(); g.connect_released(move |g, _, _, _| { if let Some(w) = g.widget() { edit_menu(&w, id.clone()); } }); } o.add_controller(g);
                b.append(&o); }
            else { b.append(&w); } } }
        if b.first_child().is_some() { b.add_css_class("sec"); } // "island" style draws each section as a pill
        parts.push(b);
    }
    root.set_start_widget(Some(&parts[0])); root.set_center_widget(Some(&parts[1])); root.set_end_widget(Some(&parts[2]));
    // a ScrolledWindow reports no minimum height, so "Bar height" can go below what the font and padding ask for (the extra is clipped)
    let clip = gtk::ScrolledWindow::new(); clip.set_policy(gtk::PolicyType::Never, gtk::PolicyType::External); clip.set_propagate_natural_height(false); clip.set_child(Some(&root)); root.set_vexpand(true);
    { let va = clip.vadjustment(); let c = Cell::new(false); va.connect_changed(move |v| { if !c.get() && v.upper() > 0.0 { c.set(true); } let m = ((v.upper() - v.page_size()) / 2.0).max(0.0); if (v.value() - m).abs() > 0.5 { v.set_value(m); } }); }   // when the content is taller than the bar, clip top and bottom evenly
    win.set_child(Some(&clip)); win.present();
    win
}

fn main() {
    if std::env::var_os("GSK_RENDERER").is_none() { std::env::set_var("GSK_RENDERER", "cairo"); } // software renderer: far less memory for a bar that rarely changes
    gtk::init().expect("gtk");
    // keep RSS low: one malloc arena, and hand freed heap back to the OS every 30s
    extern "C" { fn mallopt(p: i32, v: i32) -> i32; fn malloc_trim(pad: usize) -> i32; }
    unsafe { mallopt(-8, 1); } // M_ARENA_MAX
    glib::timeout_add_seconds_local(30, || { unsafe { malloc_trim(0); } glib::ControlFlow::Continue });
    let css = gtk::CssProvider::new(); css.load_from_path(format!("{}/.config/waybar/style.css", home()));
    gtk::style_context_add_provider_for_display(&display(), &css, gtk::STYLE_PROVIDER_PRIORITY_USER);
    { let acc = setting("accent").as_str().unwrap_or("#6750a4").to_string(); let dsz = (setting("distro_size").as_i64().unwrap_or(16) as f64 * bscale()).round() as i64;
        let bf = setting("bar_font_size").as_f64().unwrap_or(13.0) * bscale();   // text follows the bar height too
        let mm = (3.0 * bscale()).floor().max(0.0) as i32; let scale_css = if (bscale() - 1.0).abs() < 0.02 { String::new() } else { format!("window#waybar label {{ font-size: {bf:.1}px; }} #workspaces button label {{ font-size: inherit; }} #custom-distro label {{ font-size: {dsz}px; }} .mod {{ margin-top: {mm}px; margin-bottom: {mm}px; }}") };
      // what a module looks like while its popup is open (Niriel > Top bar > Active effect)
      // same corner radius and the same selector weight as the Widget look / Hover settings, so "active" is part of the same set and also wins over hover
      let rad = setting("widget_radius").as_i64().unwrap_or(10); let sel = "box.mod.active, box.mod.active:hover";
      let active_css = match setting("active_effect").as_str().unwrap_or("fill") {
          "outline" => format!("{sel} {{ box-shadow: inset 0 0 0 1.5px {acc}; border-radius: {rad}px; }}"), "underline" => format!("{sel} {{ box-shadow: inset 0 -2px {acc}; }}"),
          "glow" => format!("{sel} {{ box-shadow: 0 0 10px 1px {acc}; border-radius: {rad}px; }}"), "soft" => format!("{sel} {{ background: alpha({acc}, 0.28); border-radius: {rad}px; }}"), "none" => String::new(),
          _ => format!("{sel} {{ background: {acc}; border-radius: {rad}px; }} box.mod.active label, box.mod.active image {{ color: #ffffff; }}") };
      let p = gtk::CssProvider::new(); p.load_from_data(&format!("#tray {{ background: rgba(128,128,128,0.14); border-radius: 14px; padding: 2px 6px; }} #tray .trayicon {{ padding: 2px 4px; border-radius: 10px; transition: background 150ms; }} #tray .trayicon:hover {{ background: rgba(128,128,128,0.3); }}
        #custom-distro label {{ font-size: {dsz}px; }} {scale_css} box.editing {{ border: 1px solid alpha({acc}, 0.45); background: alpha({acc}, 0.07); border-radius: {rad}px; margin: 3px 1px; transition: background 120ms, opacity 120ms; }} box.editing:hover {{ background: alpha({acc}, 0.25); }} box.editing.dragging {{ opacity: 0.3; }} box.editing.drop-before {{ box-shadow: inset 3px 0 0 {acc}; background: alpha({acc}, 0.18); }} box.editing.drop-after {{ box-shadow: inset -3px 0 0 {acc}; background: alpha({acc}, 0.18); }} box.sec-drop {{ background: alpha({acc}, 0.14); border-radius: 12px; }}
        #editbar {{ background: {acc}; border-radius: {rad}px; padding: 0 6px; margin: 3px 8px 3px 0; box-shadow: 0 1px 6px rgba(0,0,0,.35); }} #editbar button {{ border-radius: {rad}px; }} #editbar label {{ color: #ffffff; font-weight: bold; padding: 0 6px; }}
        {active_css} box.ai-warn label, box.ai-warn image {{ color: #f9a825; }} box.ai-crit label, box.ai-crit image {{ color: #ff5449; font-weight: bold; }}"));
      gtk::style_context_add_provider_for_display(&display(), &p, gtk::STYLE_PROVIDER_PRIORITY_USER + 1); }
    // bar_monitors: "all" (default) puts a bar on every screen; "primary" only on the first. Rebuilt when screens are plugged in or out.
    let bars: Rc<RefCell<Vec<gtk::Window>>> = Default::default();
    let rebuild = { let bars = bars.clone(); move || {
        for w in bars.borrow_mut().drain(..) { w.close(); }
        let cfg = load_cfg(); let mons = display().monitors(); let all = setting("bar_monitors").as_str() != Some("primary");
        let n = if all { mons.n_items() } else { mons.n_items().min(1) };
        for i in 0..n { if let Some(m) = mons.item(i).and_then(|m| m.downcast::<gdk::Monitor>().ok()) { bars.borrow_mut().push(make_bar(&cfg, Some(&m))); } }
        if n == 0 { bars.borrow_mut().push(make_bar(&cfg, None)); } } };
    rebuild();
    { let r = rebuild.clone(); display().monitors().connect_items_changed(move |_, _, _, _| { let r = r.clone(); glib::timeout_add_local_once(std::time::Duration::from_millis(600), move || r()); }); }
    glib::MainLoop::new(None, false).run();
}
