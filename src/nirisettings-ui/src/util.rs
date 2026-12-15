//! Config editing (validated, with rollback) and small UI helpers shared by every page.
use gtk::prelude::*;
use adw::prelude::*;
use libadwaita as adw;
use gtk4 as gtk;
use regex::{Captures, Regex};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::process::{Command, Stdio};
use std::os::unix::process::CommandExt;

pub fn home() -> String { std::env::var("HOME").unwrap_or_default() }
pub fn cfg() -> String { format!("{}/.config/niri/config.kdl", home()) }
pub fn bar_css() -> String { format!("{}/.config/waybar/style.css", home()) }
pub fn bar_cfg() -> String { format!("{}/.config/waybar/config.jsonc", home()) }
pub fn rd(p: &str) -> String { std::fs::read_to_string(p).unwrap_or_default() }
pub fn read() -> String { rd(&cfg()) }
pub fn re(p: &str) -> Regex { Regex::new(p).unwrap() }
pub fn esc(s: &str) -> String { regex::escape(s) }

thread_local! {
    pub static READY: Cell<bool> = Cell::new(false);
    static TOAST: RefCell<Option<adw::ToastOverlay>> = RefCell::new(None);
    static TIMERS: RefCell<HashMap<String, gtk::glib::SourceId>> = RefCell::new(HashMap::new());
}
pub fn ready() -> bool { READY.with(|r| r.get()) }
pub fn set_toast(o: adw::ToastOverlay) { TOAST.with(|t| *t.borrow_mut() = Some(o)); }
thread_local! { pub static QUIET: Cell<bool> = Cell::new(false); static GOTO: RefCell<Option<std::rc::Rc<dyn Fn(&str)>>> = RefCell::new(None); }
pub fn set_goto(f: std::rc::Rc<dyn Fn(&str)>) { GOTO.with(|g| *g.borrow_mut() = Some(f)); }
/// open a page of the sidebar by key
pub fn goto(key: &str) { let f = GOTO.with(|g| g.borrow().clone()); if let Some(f) = f { f(key); } }
pub fn toast(m: &str) { if QUIET.with(|q| q.get()) { return; } TOAST.with(|t| if let Some(o) = &*t.borrow() { let tt = adw::Toast::new(m); tt.set_timeout(2); o.add_toast(tt); }); }

/// Debounce: only the last call for `key` within `ms` runs.
pub fn later(key: &str, ms: u32, f: impl FnOnce() + 'static) {
    if let Some(id) = TIMERS.with(|t| t.borrow_mut().remove(key)) { id.remove(); }
    let k = key.to_string();
    let id = gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(ms as u64), move || { TIMERS.with(|t| t.borrow_mut().remove(&k)); f(); });
    TIMERS.with(|t| t.borrow_mut().insert(key.to_string(), id));
}

pub fn spawn(a: &[&str]) { let _ = Command::new(a[0]).args(&a[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0).spawn(); }
pub fn run(a: &[&str]) -> String { Command::new(a[0]).args(&a[1..]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default() }
pub fn run_ok(a: &[&str]) -> bool { Command::new(a[0]).args(&a[1..]).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false) }
pub fn which(b: &str) -> bool { std::env::var("PATH").unwrap_or_default().split(':').any(|d| std::path::Path::new(&format!("{d}/{b}")).exists()) }
pub fn niri_json(a: &[&str]) -> Value { let mut v = vec!["niri", "msg", "--json"]; v.extend_from_slice(a); serde_json::from_str(&run(&v)).unwrap_or(Value::Null) }

/// Never leave an empty or half-written file: write a temp file, then rename.
pub fn write_file(path: &str, text: &str) {
    if text.trim().is_empty() { toast("Refused to write an empty file"); return; }
    let _ = std::fs::copy(path, format!("{path}.prev")); let tmp = format!("{path}.tmp");
    if std::fs::write(&tmp, text).is_ok() { let _ = std::fs::rename(&tmp, path); }
}

pub fn edit(f: impl FnOnce(&str) -> String) -> bool {
    let p = cfg(); let _ = std::fs::copy(&p, format!("{p}.prev")); let new = f(&read());
    if new.trim().is_empty() { toast("Refused to write an empty file"); return false; }
    let _ = std::fs::write(&p, new);
    if !run_ok(&["niri", "validate", "-c", &p]) { let _ = std::fs::copy(format!("{p}.prev"), &p); toast("Invalid value, change reverted"); return false; }
    toast("Saved"); true
}
/// Replace the first match; the closure output is used literally.
pub fn rep(t: &str, r: &Regex, f: impl Fn(&Captures) -> String) -> String { r.replace(t, |c: &Captures| f(c)).into_owned() }

// ---------- KDL: blocks, nested paths, create-if-missing ----------
pub fn block(t: &str, name: &str) -> Option<(usize, usize)> { span(t, &[name]) }
pub fn span(t: &str, path: &[&str]) -> Option<(usize, usize)> {
    let (mut s, mut e) = (0usize, t.len()); let b = t.as_bytes();
    for name in path {
        let m = re(&format!(r"(?m)^[ \t]*{} \{{", esc(name))).find(&t[s..e])?; let bs = s + m.start(); let mut depth = 0i32; let mut i = s + m.end() - 1;
        while i < e { match b[i] { b'{' => depth += 1, b'}' => depth -= 1, _ => {} } if depth == 0 { break; } i += 1; }
        s = bs; e = (i + 1).min(t.len());
    }
    Some((s, e))
}
pub fn ensure_path(mut t: String, path: &[&str]) -> String {
    for i in 1..=path.len() {
        if span(&t, &path[..i]).is_some() { continue; }
        if i == 1 { t = format!("{}\n\n{} {{\n}}\n", t.trim_end_matches('\n'), path[0]); }
        else {
            let (ps, pe) = span(&t, &path[..i - 1]).unwrap();
            let ind = format!("{}    ", re(r"^[ \t]*").find(&t[ps..]).map(|m| m.as_str()).unwrap_or(""));
            t = format!("{}\n{ind}{} {{\n{ind}}}\n{}", t[..pe - 1].trim_end_matches('\n'), path[i - 1], &t[pe - 1..]);
        }
    }
    t
}
fn key_re(key: &str, comment: bool) -> Regex { re(&format!(r"(?m)^([ \t]*){}{}(?:[ \t]+([^\n]*))?$", if comment { r"//[ \t]*" } else { "" }, esc(key))) }
/// (enabled, value text); (false, "") when absent or commented out.
pub fn line_get(path: &[&str], key: &str) -> (bool, String) {
    let t = read(); let Some((s, e)) = span(&t, path) else { return (false, String::new()) };
    match key_re(key, false).captures(&t[s + 1..e]) { Some(m) => (true, m.get(2).map(|x| x.as_str().trim().to_string()).unwrap_or_default()), None => (false, String::new()) }
}
/// enabled: write `key [value]` (replacing a plain or commented line, else inserting); disabled: comment an active line out.
pub fn line_set(path: &[&str], key: &str, value: Option<&str>, enabled: bool) -> bool {
    let path: Vec<String> = path.iter().map(|s| s.to_string()).collect(); let key = key.to_string(); let value = value.map(String::from);
    edit(move |t| {
        let p: Vec<&str> = path.iter().map(|s| s.as_str()).collect();
        let mut t = t.to_string(); if enabled { t = ensure_path(t, &p); }
        let Some((s, e)) = span(&t, &p) else { return t };
        let seg = &t[s..e]; let head_end = seg.find('{').unwrap() + 1; let body = &seg[head_end..];
        let act = key_re(&key, false).captures(body); let com = key_re(&key, true).captures(body);
        let text = match &value { Some(v) if !v.is_empty() => format!("{key} {v}"), _ => key.clone() };
        let new_seg = if enabled {
            match act.or(com) {
                Some(c) => { let m = c.get(0).unwrap(); format!("{}{}{}{}", &seg[..head_end + m.start()], &c[1], text, &seg[head_end + m.end()..]) }
                None => { let ind = format!("{}    ", re(r"^[ \t]*").find(seg).map(|m| m.as_str()).unwrap_or("")); format!("{}\n{ind}{text}{}", &seg[..head_end], &seg[head_end..]) }
            }
        } else if let Some(c) = act { let m = c.get(0).unwrap(); format!("{}{}// {}{}", &seg[..head_end + m.start()], &c[1], &m.as_str()[c[1].len()..], &seg[head_end + m.end()..]) } else { seg.to_string() };
        format!("{}{}{}", &t[..s], new_seg, &t[e..])
    })
}
pub fn top_get(key: &str) -> (bool, String) {
    match re(&format!(r"(?m)^{}(?:[ \t]+([^\n]*))?$", esc(key))).captures(&read()) { Some(m) => (true, m.get(1).map(|x| x.as_str().trim().to_string()).unwrap_or_default()), None => (false, String::new()) }
}
pub fn top_set(key: &str, value: Option<&str>, enabled: bool) -> bool {
    let key = key.to_string(); let value = value.map(String::from);
    edit(move |t| {
        let text = match &value { Some(v) => format!("{key} {v}"), None => key.clone() };
        let act = re(&format!(r"(?m)^{}(?:[ \t][^\n]*)?$", esc(&key))).find(t); let com = re(&format!(r"(?m)^//[ \t]*{}(?:[ \t][^\n]*)?$", esc(&key))).find(t);
        if enabled { match act.or(com) { Some(m) => format!("{}{}{}", &t[..m.start()], text, &t[m.end()..]), None => format!("{}\n{text}\n", t.trim_end_matches('\n')) } }
        else { match act { Some(m) => format!("{}// {}{}", &t[..m.start()], m.as_str(), &t[m.end()..]), None => t.to_string() } }
    })
}

// ---------- ini (fuzzel, mako) and app settings ----------
pub fn ini_get(path: &str, section: &str, key: &str, default: &str) -> String {
    let mut sec = String::new(); let h = re(r"^\[(.+)\]$");
    for ln in rd(path).lines() {
        if let Some(m) = h.captures(ln.trim()) { sec = m[1].to_string(); continue; }
        if sec == section || (section == "main" && sec.is_empty()) { if let Some((k, v)) = ln.split_once('=') { if k.trim() == key { return v.trim().to_string(); } } }
    }
    default.to_string()
}
pub fn ini_set(path: &str, section: &str, key: &str, value: &str) {
    let h = re(r"^\[(.+)\]$"); let mut out: Vec<String> = vec![]; let (mut sec, mut done) = ("main".to_string(), false);
    for ln in rd(path).lines() {
        let mut ln = ln.to_string();
        if let Some(m) = h.captures(ln.trim()) { if sec == section && !done { out.push(format!("{key}={value}")); done = true; } sec = m[1].to_string(); }
        else if sec == section && ln.split_once('=').map(|(k, _)| k.trim() == key).unwrap_or(false) { ln = format!("{key}={value}"); done = true; }
        out.push(ln);
    }
    if !done { if sec != section && section != "main" { out.push(format!("[{section}]")); } out.push(format!("{key}={value}")); }
    write_file(path, &(out.join("\n") + "\n"));
}
pub fn json_file(p: &str) -> Value { serde_json::from_str(&rd(p)).unwrap_or(Value::Object(Default::default())) }
pub fn json_set(p: &str, k: &str, v: Value) { let mut d = json_file(p); d[k] = v; let _ = std::fs::create_dir_all(std::path::Path::new(p).parent().unwrap()); let _ = std::fs::write(p, d.to_string()); }
pub fn app_file() -> String { format!("{}/.config/nirisettings/settings.json", home()) }

// ---------- widgets ----------
pub fn ar(title: &str, sub: Option<&str>) -> adw::ActionRow { let r = adw::ActionRow::builder().title(title).build(); if let Some(s) = sub { r.set_subtitle(s); } r }
pub fn switch_row(title: &str, sub: Option<&str>, on: bool, f: impl Fn(bool) + 'static) -> adw::SwitchRow {
    let r = adw::SwitchRow::builder().title(title).build(); if let Some(s) = sub { r.set_subtitle(s); } r.set_active(on); r.connect_active_notify(move |w| f(w.is_active())); r
}
pub fn spin_row(title: &str, sub: Option<&str>, lo: f64, hi: f64, step: f64, digits: u32, v: f64, f: impl Fn(f64) + 'static) -> adw::SpinRow {
    let r = adw::SpinRow::with_range(lo, hi, step); r.set_title(title); if let Some(s) = sub { r.set_subtitle(s); } r.set_digits(digits); r.set_value(v);
    let key = title.to_string() + &sub.unwrap_or("").to_string(); let f = std::rc::Rc::new(f);
    r.connect_value_notify(move |w| { if !ready() { return; } let (v, f) = (w.value(), f.clone()); later(&key, 450, move || f(v)); }); r
}
/// Number setting as a slider with the value shown; same debounce as spin_row (a drag writes once, when it settles).
pub fn slider_row(title: &str, sub: Option<&str>, lo: f64, hi: f64, step: f64, _digits: u32, v: f64, f: impl Fn(f64) + 'static) -> adw::ActionRow {
    let r = ar(title, sub); let sc = gtk::Scale::with_range(gtk::Orientation::Horizontal, lo, hi, step); sc.set_value(v.clamp(lo, hi)); sc.set_draw_value(true); sc.set_value_pos(gtk::PositionType::Right); sc.set_digits(0);
    sc.set_hexpand(true); sc.set_size_request(240, -1); sc.set_valign(gtk::Align::Center);
    let key = title.to_string() + sub.unwrap_or(""); let f = std::rc::Rc::new(f);
    sc.connect_value_changed(move |w| { if !ready() { return; } let (v, f) = (w.value(), f.clone()); later(&key, 450, move || f(v)); });
    r.add_suffix(&sc); r
}
pub fn action_row(title: &str, sub: Option<&str>, button: &str, f: impl Fn() + 'static) -> adw::ActionRow {
    let r = ar(title, sub); let b = gtk::Button::builder().label(button).valign(gtk::Align::Center).build(); b.connect_clicked(move |_| f()); r.add_suffix(&b); r
}
pub fn combo_row(title: &str, sub: Option<&str>, labels: &[&str], sel: u32, f: impl Fn(u32) + 'static) -> adw::ComboRow {
    let r = adw::ComboRow::builder().title(title).model(&gtk::StringList::new(labels)).build(); if let Some(s) = sub { r.set_subtitle(s); } r.set_selected(sel);
    r.connect_selected_notify(move |w| if ready() { f(w.selected()) }); r
}
pub fn group(title: &str, desc: Option<&str>, rows: &[&gtk::Widget]) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::builder().title(title).build(); if let Some(d) = desc { g.set_description(Some(d)); } for r in rows { g.add(*r); } g
}
/// full-width scrolling page (macOS-like: content grows with the window, up to a wide cap) instead of the narrow PreferencesPage column
pub fn page(groups: &[adw::PreferencesGroup]) -> gtk::Widget {
    let v = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(24).margin_top(12).margin_bottom(28).margin_start(24).margin_end(24).build();
    for g in groups { v.append(g); }
    let c = adw::Clamp::builder().maximum_size(1400).tightening_threshold(1000).child(&v).build();
    gtk::ScrolledWindow::builder().child(&c).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build().upcast()
}
pub fn w<T: IsA<gtk::Widget>>(x: &T) -> gtk::Widget { x.clone().upcast() }

// KDL-backed rows
pub fn line_switch(title: &str, sub: Option<&str>, path: &'static [&'static str], key: &'static str, value: Option<&'static str>) -> gtk::Widget {
    w(&switch_row(title, sub, line_get(path, key).0, move |on| { line_set(path, key, value, on); }))
}
pub fn inverse_switch(title: &str, sub: Option<&str>, path: &'static [&'static str], key: &'static str) -> gtk::Widget {
    w(&switch_row(title, sub, !line_get(path, key).0, move |on| { line_set(path, key, None, !on); }))
}
pub fn line_combo(title: &str, sub: Option<&str>, path: &'static [&'static str], key: &'static str, opts: &'static [&'static str], labels: &[&str]) -> gtk::Widget {
    let cur = line_get(path, key).1.trim_matches('"').to_string(); let sel = opts.iter().position(|o| *o == cur).unwrap_or(0) as u32;
    w(&combo_row(title, sub, labels, sel, move |i| { line_set(path, key, Some(&format!("\"{}\"", opts[i as usize])), true); }))
}
pub fn line_spin(title: &str, sub: Option<&str>, path: &'static [&'static str], key: &'static str, lo: f64, hi: f64, step: f64, default: f64, digits: u32) -> gtk::Widget {
    let v = line_get(path, key).1.parse::<f64>().unwrap_or(default);
    w(&spin_row(title, sub, lo, hi, step, digits, v, move |v| { line_set(path, key, Some(&format!("{:.*}", digits as usize, v)), true); toast("Saved"); }))
}
pub fn entry_row(title: &str, path: &'static [&'static str], key: &'static str, default: &str) -> gtk::Widget {
    let r = adw::EntryRow::builder().title(title).build(); let cur = line_get(path, key).1.trim_matches('"').to_string(); r.set_text(if cur.is_empty() { default } else { &cur });
    let k = title.to_string() + key; r.connect_changed(move |e| { if !ready() { return; } let t = e.text().to_string(); later(&k, 700, move || { if t.is_empty() { line_set(path, key, None, false); } else { line_set(path, key, Some(&format!("\"{t}\"")), true); } }); }); w(&r)
}
pub fn scale_row(title: &str, sub: Option<&str>, lo: f64, hi: f64, step: f64, v: f64, f: impl Fn(f64) + 'static) -> adw::ActionRow {
    let sc = gtk::Scale::with_range(gtk::Orientation::Horizontal, lo, hi, step); sc.set_value(v); sc.set_size_request(240, -1); sc.set_valign(gtk::Align::Center); sc.set_draw_value(true); sc.set_value_pos(gtk::PositionType::Left);
    let key = format!("sc{title}"); let f = std::rc::Rc::new(f); sc.connect_value_changed(move |s| { if !ready() { return; } let (v, f) = (s.value(), f.clone()); later(&key, 300, move || f(v)); });
    let r = ar(title, sub); r.add_suffix(&sc); r
}
pub fn hex(c: &gtk::gdk::RGBA) -> String { format!("#{:02x}{:02x}{:02x}", (c.red() * 255.0).round() as u8, (c.green() * 255.0).round() as u8, (c.blue() * 255.0).round() as u8) }
pub fn color_button(init: &str, f: impl Fn(String) + 'static) -> gtk::ColorDialogButton {
    let b = gtk::ColorDialogButton::new(Some(gtk::ColorDialog::new())); b.set_valign(gtk::Align::Center);
    if let Ok(c) = gtk::gdk::RGBA::parse(init) { b.set_rgba(&c); } b.connect_rgba_notify(move |w| if ready() { f(hex(&w.rgba())) }); b
}

// ---------- theme (shared with rsnotify and rslauncher through settings.json) ----------
pub fn accent() -> String { json_file(&app_file())["accent"].as_str().unwrap_or("#6750a4").to_string() }
pub fn is_light() -> bool { json_file(&app_file())["scheme"].as_str() == Some("light") }
/// Blend `hex` towards `with` (t = 0 keeps hex, 1 gives `with`).
pub fn mix(hex: &str, with: &str, t: f64) -> String {
    let p = |h: &str| { let h = h.trim_start_matches('#'); [0, 2, 4].map(|i| u8::from_str_radix(h.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0) as f64) };
    let (a, b) = (p(hex), p(with)); format!("#{:02x}{:02x}{:02x}", (a[0] + (b[0] - a[0]) * t) as u8, (a[1] + (b[1] - a[1]) * t) as u8, (a[2] + (b[2] - a[2]) * t) as u8)
}

/// A picture shrunk to `w` pixels wide. Showing a wallpaper straight from its file decodes it at full size (tens of MB for a 4K image).
pub fn thumb(path: &str, w: i32) -> Option<gtk::gdk::Texture> { gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(path, w, -1, true).ok().map(|p| gtk::gdk::Texture::for_pixbuf(&p)) }

/// "r,g,b" of the Material surface for an accent: the neutral base tinted by the palette (what bar, popups, dock and control center are drawn on)
pub fn surf_rgb(acc: &str, light: bool) -> String { let h = mix(if light { "#fef7ff" } else { "#141218" }, acc, if light { 0.04 } else { 0.05 }); let h = h.trim_start_matches('#'); [0, 2, 4].map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0).to_string()).join(",") }
/// libadwaita named colours for one scheme, tinted by the accent: used by this app and written to the GTK 3/4 user css so every GTK app follows the theme
pub fn gtk_palette(acc: &str, light: bool) -> String {
    let (win, view, card, side, pop, fg, accl, sel, selfg) = if light { (mix("#f7f2fa", acc, 0.05), mix("#ffffff", acc, 0.025), mix("#ffffff", acc, 0.04), mix("#ece6f0", acc, 0.10), mix("#ffffff", acc, 0.04), "#1d1b20".to_string(), acc.to_string(), mix(acc, "#ffffff", 0.82), "#1d192b".to_string()) }
        else { (mix("#141218", acc, 0.05), mix("#141218", acc, 0.05), mix("#1d1b20", acc, 0.10), mix("#141218", acc, 0.09), mix("#1d1b20", acc, 0.12), "#e6e0e9".to_string(), mix(acc, "#ffffff", 0.6), mix(acc, "#141218", 0.7), "#eaddff".to_string()) };
    format!("@define-color accent_bg_color {acc}; @define-color accent_fg_color #ffffff; @define-color accent_color {accl};
@define-color window_bg_color {win}; @define-color window_fg_color {fg}; @define-color view_bg_color {view}; @define-color view_fg_color {fg}; @define-color card_bg_color {card}; @define-color card_fg_color {fg};
@define-color headerbar_bg_color {win}; @define-color headerbar_fg_color {fg}; @define-color headerbar_border_color transparent; @define-color sidebar_bg_color {side}; @define-color popover_bg_color {pop}; @define-color popover_fg_color {fg}; @define-color dialog_bg_color {win}; @define-color dialog_fg_color {fg};
@define-color ns_sel {sel}; @define-color ns_sel_fg {selfg}; @define-color ns_chip {side}; @define-color ns_col {card}; @define-color ns_ring {accl}; @define-color ns_hover {}; ", mix(&card, &fg, 0.06))
}
