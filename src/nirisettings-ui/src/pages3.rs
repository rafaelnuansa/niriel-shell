use crate::util::*;
use gtk4 as gtk;
use gtk::prelude::*;
use gtk::gdk;
use libadwaita as adw;
use adw::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub fn restart_bar() { spawn(&["bar-run"]); }
const WIDGETS: &[(&str, &str, &str)] = &[("custom/distro", "App launcher", "Logo button that opens the app menu"), ("niri/workspaces", "Workspaces", "Dots showing your workspaces"), ("niri/window", "Window title", "Name of the focused window"),
    ("clock", "Clock", "Date and time"), ("custom/display", "Display", "Quick brightness, scale and screen modes"), ("tray", "System tray", "Icons of background apps"), ("bluetooth", "Bluetooth", ""), ("pulseaudio", "Volume", ""), ("backlight", "Brightness", "Screen brightness, scroll to change"),
    ("network", "Wi-Fi", ""), ("cpu", "CPU usage", ""), ("memory", "Memory usage", ""), ("temperature", "Temperature", "CPU temperature"), ("idle_inhibitor", "Keep awake", "Click to stop the screen from sleeping"),
    ("custom/battery", "Battery", ""), ("custom/notify", "Control center", "Notifications and quick settings panel"), ("custom/media", "Now playing", "Song title, click to play or pause, scroll to skip"), ("custom/disk", "Disk usage", "Used space of the main drive"), ("custom/netspeed", "Network speed", "Download and upload speed"), ("custom/nightlight", "Night light", "Click to turn the warm screen filter on or off"), ("custom/screenshot", "Screenshot", "Click to take a screenshot"), ("custom/colorpicker", "Colour picker", "Click a pixel to copy its colour"), ("custom/power", "Power button", "Lock, suspend, restart, shut down")];
const SPACERS: &[(&str, &str, &str)] = &[("custom/spacer", "Spacer", "Small empty gap"), ("custom/spacerw", "Wide spacer", "Large empty gap"), ("custom/sep", "Separator", "Thin vertical line")];
const SECS: [(&str, &str); 3] = [("left", "Left"), ("center", "Center"), ("right", "Right")];
fn base_id(i: &str) -> &str { i.split('#').next().unwrap_or(i) }
fn widget_name(i: &str) -> String { let b = base_id(i); WIDGETS.iter().chain(SPACERS).find(|w| w.0 == b).map(|w| w.1.to_string()).unwrap_or(b.to_string()) }
fn spacer_def(i: &str) -> String { format!("  \"{i}\": {}\n", r#"{ "exec": "echo '{\"text\":\"⠀\"}'", "return-type": "json", "interval": "once", "tooltip": false },"#) }
fn extra_def(id: &str) -> Option<String> { match id {
    "temperature" => Some("  \"temperature\": { \"format\": \"\u{F050F} {temperatureC}°C\", \"critical-threshold\": 85, \"tooltip\": false },\n".into()),
    "idle_inhibitor" => Some("  \"idle_inhibitor\": { \"format\": \"{icon}\", \"format-icons\": { \"activated\": \"\u{F0176}\", \"deactivated\": \"\u{F0FC6}\" }, \"tooltip-format-activated\": \"Screen stays on\", \"tooltip-format-deactivated\": \"Screen can sleep\" },\n".into()), _ => None } }

fn bar_layout() -> [Vec<String>; 3] {
    let t = rd(&bar_cfg()); let mut out: [Vec<String>; 3] = Default::default();
    for (i, (s, _)) in SECS.iter().enumerate() { if let Some(m) = re(&format!(r#""modules-{s}": \[([^\]]*)\]"#)).captures(&t) { out[i] = re(r#""([^"]+)""#).captures_iter(&m[1]).map(|c| c[1].to_string()).collect(); } }
    out
}
fn save_bar_layout(lay: &[Vec<String>; 3]) {
    let mut t = rd(&bar_cfg());
    for (i, (s, _)) in SECS.iter().enumerate() { let json = serde_json::to_string(&lay[i]).unwrap(); t = rep(&t, &re(&format!(r#"("modules-{s}": )\[[^\]]*\]"#)), |m| format!("{}{}", &m[1], json)); }
    let used: Vec<&String> = lay.iter().flatten().collect();
    t = re(r#"(?m)^[ \t]*"custom/(?:spacer|spacerw|sep)#\d+": \{[^\n]*\},?\n"#).replace_all(&t, |m: &regex::Captures| { let id = re(r#""(custom/[a-z]+#\d+)""#).captures(&m[0]).unwrap()[1].to_string(); if used.iter().any(|u| **u == id) { m[0].to_string() } else { String::new() } }).into_owned();
    let after_right = re(r#"(  "modules-right": [^\n]*\n)"#);
    for i in &used { if SPACERS.iter().any(|s| s.0 == base_id(i)) && !t.contains(&format!("\"{i}\":")) { let d = spacer_def(i); t = rep(&t, &after_right, |m| format!("{}{}", &m[1], d)); } }
    for id in ["temperature", "idle_inhibitor"] { if used.iter().any(|u| *u == id) && !t.contains(&format!("\"{id}\":")) { let d = extra_def(id).unwrap(); t = rep(&t, &after_right, |m| format!("{}{}", &m[1], d)); } }
    write_file(&bar_cfg(), &t);
    let mut css = rd(&bar_css());
    if !css.contains("#custom-spacer") { css = format!("{}\n\n/* spacers */\n#custom-spacer {{ min-width: 8px; padding: 0; margin: 0; font-size: 1px; }}\n#custom-spacerw {{ min-width: 28px; padding: 0; margin: 0; font-size: 1px; }}\n#custom-sep {{ min-width: 1px; padding: 0; margin: 7px 2px; font-size: 1px; background: rgba(255,255,255,.3); }}\n", css.trim_end_matches('\n')); write_file(&bar_css(), &css); }
    if !css.contains("#temperature") { css = css.replacen("#custom-distro, #workspaces,", "#custom-distro, #temperature, #idle_inhibitor, #workspaces,", 1); write_file(&bar_css(), &css); }
    restart_bar();
}

// ----- workspace dots -----
#[derive(Clone)] struct Ws { style: String, size: i64, sa: i64, gap: i64, anim: String, color: String, ia: String, ib: String }
fn ws_read() -> Ws {
    let mut d = Ws { style: "dots".into(), size: 10, sa: 0, gap: 6, anim: "smooth".into(), color: "#d0bcff".into(), ia: "25cf".into(), ib: "25cb".into() };
    if let Some(m) = re(r"/\* ws: ([^*]*)\*/").captures(&rd(&bar_css())) { for kv in m[1].split_whitespace() { if let Some((k, v)) = kv.split_once('=') { match k { "style" => d.style = v.into(), "size" => d.size = v.parse().unwrap_or(10), "gap" => d.gap = v.parse().unwrap_or(6), "anim" => d.anim = v.into(), "color" => d.color = v.into(), "sa" => d.sa = v.parse().unwrap_or(0), "ia" => d.ia = v.into(), "ib" => d.ib = v.into(), _ => {} } } } }
    if d.sa == 0 { d.sa = d.size; }
    d
}
fn bar_height() -> i64 { re(r#""height": (\d+)"#).captures(&rd(&bar_cfg())).and_then(|m| m[1].parse().ok()).unwrap_or(28) }
fn ws_css(d: &Ws) -> String {
    let (s, sa, g, c) = (d.size, d.sa.max(1), d.gap, &d.color); let h = g as f64 / 2.0; let mm = ((bar_height() - s) / 2).max(0);
    let tr = match d.anim.as_str() { "none" => "none", "bouncy" => "all .4s cubic-bezier(.34,1.56,.64,1)", _ => "all .25s ease" };
    let base = format!("#workspaces button {{ background: transparent; color: #cac4d0; border: none; border-radius: 999px; margin: 0 {h}px; padding: 0 {h}px; min-height: 0; min-width: 0; transition: {tr}; box-shadow: none; font-size: {s}px; }}\n#workspaces button:hover {{ background: transparent; color: #ffffff; }}\n#workspaces button label {{ font-size: inherit; }}\n");
    let extra = match d.style.as_str() {
        "pill" => format!("#workspaces button {{ font-size: 1px; padding: 0 {}px; margin: {mm}px {h}px; background: rgba(230,224,233,.4); }}\n#workspaces button.active, #workspaces button.focused {{ padding: 0 {}px; background: {c}; }}\n", s / 2, (sa as f64 * 1.5) as i64),
        "numbers" => format!("#workspaces button {{ font-size: {}px; padding: 0 {}px; margin: 3px {h}px; }}\n#workspaces button.active, #workspaces button.focused {{ background: {c}; color: #1d1b20; font-weight: bold; font-size: {}px; }}\n", s + 2, s - 2, sa + 2),
        "apps" => format!("#workspaces button {{ font-size: {s}px; padding: 2px 7px; margin: 3px {h}px; border-radius: 12px; }}\n#workspaces button image {{ opacity: .6; }}\n#workspaces button.active, #workspaces button.focused {{ background: alpha({c}, 0.28); }}\n#workspaces button.active image, #workspaces button.focused image {{ opacity: 1; }}\n#workspaces button .more {{ font-size: 10px; }}\n"),
        "lines" => format!("#workspaces button {{ font-size: 1px; border-radius: 0; padding: 0 {s}px; margin: 0 {h}px; box-shadow: inset 0 -3px rgba(230,224,233,.45); }}\n#workspaces button.active, #workspaces button.focused {{ padding: 0 {}px; box-shadow: inset 0 -3px {c}; }}\n", (sa as f64 * 1.8) as i64),
        _ => format!("#workspaces button.active, #workspaces button.focused {{ color: {c}; font-size: {sa}px; }}\n") };
    format!("/* ws: style={} size={s} sa={sa} gap={g} anim={} color={c} ia={} ib={} */\n{base}{extra}", d.style, d.anim, d.ia, d.ib)
}
fn ws_write(d: &Ws) {
    let mut css = re(r"(?s)/\* ws-begin \*/.*?/\* ws-end \*/\n?").replace(&rd(&bar_css()), "").into_owned(); css = re(r"(?m)^#workspaces button[^\n]*\n").replace_all(&css, "").into_owned();
    write_file(&bar_css(), &format!("{}\n\n/* ws-begin */\n{}/* ws-end */\n", css.trim_end_matches('\n'), ws_css(d)));
    let fmt: String = match d.style.as_str() { "dots" => { let g = |h: &str| u32::from_str_radix(h, 16).ok().and_then(char::from_u32).map(String::from).unwrap_or_default(); format!(r#"{{ "format": "{{icon}}", "format-icons": {{ "default": "{}", "active": "{}", "focused": "{}" }} }}"#, g(&d.ib), g(&d.ia), g(&d.ia)) }, "numbers" => r#"{ "format": "{index}" }"#.to_string(), "apps" => r#"{ "format": "apps", "format-icons": { "default": "○", "active": "●" } }"#.to_string(), _ => r#"{ "format": "" }"#.to_string() };
    write_file(&bar_cfg(), &rep(&rd(&bar_cfg()), &re(r#"("niri/workspaces": )\{[^\n]*\}(,?)\n"#), |m| format!("{}{}{}\n", &m[1], fmt, &m[2]))); restart_bar(); toast("Changed · press Apply to keep");
}

// ----- inner padding (CSS) and outer margin (config) -----
fn pad_read() -> [i64; 4] { re(r"/\* pad: (-?\d+) (-?\d+) (-?\d+) (-?\d+) \*/").captures(&rd(&bar_css())).map(|m| [1, 2, 3, 4].map(|i| m[i].parse().unwrap_or(0))).unwrap_or([0, 0, 0, 0]) }
fn pad_write(p: [i64; 4]) {
    let css = re(r"(?s)/\* pad-begin \*/.*?/\* pad-end \*/\n?").replace(&rd(&bar_css()), "").into_owned();
    write_file(&bar_css(), &format!("{}\n\n/* pad-begin */\n/* pad: {} {} {} {} */\nwindow#waybar {{ padding: {}px {}px {}px {}px; }}\n/* pad-end */\n", css.trim_end_matches('\n'), p[0], p[1], p[2], p[3], p[0], p[1], p[2], p[3])); restart_bar(); toast("Changed · press Apply to keep");
}
const MARGINS: [&str; 4] = ["margin-top", "margin-right", "margin-bottom", "margin-left"];
fn margin_read() -> [i64; 4] { let t = rd(&bar_cfg()); MARGINS.map(|k| re(&format!(r#""{k}": (-?\d+)"#)).captures(&t).and_then(|m| m[1].parse().ok()).unwrap_or(0)) }
fn margin_write(v: [i64; 4]) {
    let mut t = rd(&bar_cfg());
    for (k, n) in MARGINS.iter().zip(v) { let r = re(&format!(r#""{k}": -?\d+"#)); if r.is_match(&t) { t = rep(&t, &r, |_| format!("\"{k}\": {n}")); } else { t = rep(&t, &re(r#"("height": \d+,\n)"#), |m| format!("{}  \"{k}\": {n},\n", &m[1])); } }
    write_file(&bar_cfg(), &t); restart_bar(); toast("Changed · press Apply to keep");
}

// ----- the widget editor: three columns, drag chips between and within them -----
struct Editor { lay: RefCell<[Vec<String>; 3]>, root: gtk::Box }
impl Editor {
    fn commit(self: &Rc<Self>) { let me = self.clone(); later("layout", 700, move || save_bar_layout(&me.lay.borrow())); }
    fn redraw(self: &Rc<Self>) { let me = self.clone(); gtk::glib::idle_add_local_once(move || me.rebuild()); }
    fn mv(self: &Rc<Self>, val: &str, sec: usize, before: Option<&str>) -> bool {
        if before == Some(val) { return false; }
        { let mut l = self.lay.borrow_mut(); for c in l.iter_mut() { c.retain(|x| x != val); } match before.and_then(|b| l[sec].iter().position(|x| x == b)) { Some(i) => l[sec].insert(i, val.to_string()), None => l[sec].push(val.to_string()) } }
        self.redraw(); self.commit(); true
    }
    fn remove(self: &Rc<Self>, val: &str) { for c in self.lay.borrow_mut().iter_mut() { c.retain(|x| x != val); } self.redraw(); self.commit(); }
    fn add(self: &Rc<Self>, sec: usize, base: &str) {
        let n = 1 + self.lay.borrow().iter().flatten().filter_map(|i| i.split_once('#').and_then(|(_, n)| n.parse::<i64>().ok())).max().unwrap_or(0);
        self.lay.borrow_mut()[sec].push(if SPACERS.iter().any(|s| s.0 == base) { format!("{base}#{n}") } else { base.to_string() }); self.redraw(); self.commit();
    }
    fn chip(self: &Rc<Self>, sec: usize, wid: &str) -> gtk::Box {
        let h = gtk::Box::builder().spacing(8).build(); h.add_css_class("chip"); h.append(&gtk::Image::from_icon_name("list-drag-handle-symbolic"));
        h.append(&gtk::Label::builder().label(widget_name(wid)).xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::End).build());
        let x = gtk::Button::builder().icon_name("window-close-symbolic").tooltip_text("Remove from the bar").build(); x.add_css_class("flat"); x.add_css_class("circular");
        { let (me, id) = (self.clone(), wid.to_string()); x.connect_clicked(move |_| me.remove(&id)); } h.append(&x);
        let ds = gtk::DragSource::builder().actions(gdk::DragAction::MOVE).build(); { let id = wid.to_string(); ds.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&id.to_value()))); }
        { let h2 = h.clone(); ds.connect_drag_begin(move |s, _| s.set_icon(Some(&gtk::WidgetPaintable::new(Some(&h2))), 20, 14)); } h.add_controller(ds);
        let dt = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE); { let (me, id) = (self.clone(), wid.to_string()); dt.connect_drop(move |_, v, _, _| v.get::<String>().map(|s| me.mv(&s, sec, Some(&id))).unwrap_or(false)); }
        { let h2 = h.clone(); dt.connect_enter(move |_, _, _| { h2.add_css_class("drop"); gdk::DragAction::MOVE }); } { let h2 = h.clone(); dt.connect_leave(move |_| h2.remove_css_class("drop")); } h.add_controller(dt); h
    }
    fn menu(self: &Rc<Self>, sec: usize, pop: &gtk::Popover) {
        let b = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(2).margin_top(6).margin_bottom(6).margin_start(6).margin_end(6).build();
        let item = |label: String, id: &'static str| { let btn = gtk::Button::with_label(&label); btn.add_css_class("flat"); if let Some(l) = btn.child().and_downcast::<gtk::Label>() { l.set_xalign(0.0); } let (me, p) = (self.clone(), pop.clone()); btn.connect_clicked(move |_| { p.popdown(); me.add(sec, id); }); btn };
        for (id, name, sub) in SPACERS { b.append(&item(format!("{name}  ·  {sub}"), id)); }
        let used: Vec<String> = self.lay.borrow().iter().flatten().cloned().collect(); let free: Vec<_> = WIDGETS.iter().filter(|w| !used.iter().any(|u| u == w.0)).collect();
        if !free.is_empty() { b.append(&gtk::Separator::builder().margin_top(4).margin_bottom(4).build()); } for (id, name, _) in free { b.append(&item(name.to_string(), id)); }
        pop.set_child(Some(&gtk::ScrolledWindow::builder().child(&b).propagate_natural_height(true).max_content_height(360).min_content_width(240).build()));
    }
    fn column(self: &Rc<Self>, sec: usize, title: &str) -> gtk::Box {
        let bx = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).build(); bx.add_css_class("col"); let head = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        let l = gtk::Label::builder().label(title).xalign(0.0).hexpand(true).build(); l.add_css_class("title-4"); head.append(&l);
        let pop = gtk::Popover::new(); let mb = gtk::MenuButton::builder().label("Add").popover(&pop).direction(gtk::ArrowType::Down).build(); mb.add_css_class("flat"); head.append(&mb); bx.append(&head);
        self.menu(sec, &pop); { let me = self.clone(); pop.connect_show(move |p| me.menu(sec, p)); }
        for wid in self.lay.borrow()[sec].clone() { bx.append(&self.chip(sec, &wid)); }
        if self.lay.borrow()[sec].is_empty() { let d = gtk::Label::builder().label("Drop widgets here").margin_top(14).margin_bottom(14).build(); d.add_css_class("dim-label"); bx.append(&d); }
        let dt = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE); { let me = self.clone(); dt.connect_drop(move |_, v, _, _| v.get::<String>().map(|s| me.mv(&s, sec, None)).unwrap_or(false)); } bx.add_controller(dt); bx
    }
    fn rebuild(self: &Rc<Self>) { while let Some(c) = self.root.first_child() { self.root.remove(&c); } for (i, (_, t)) in SECS.iter().enumerate() { self.root.append(&self.column(i, t)); } }
}

// ----- bar theme: scheme (dark/light) + style, written as one managed block at the end of style.css -----
pub const BAR_STYLES: [(&str, &str); 4] = [("glass", "Glass"), ("solid", "Solid"), ("floating", "Floating"), ("minimal", "Minimal")];
pub fn bar_alpha() -> f64 { json_file(&app_file())["bar_alpha"].as_f64().or_else(|| re(r"window#waybar \{ background: rgba\(\d+,\d+,\d+,([\d.]+)").captures(&rd(&bar_css())).and_then(|m| m[1].parse().ok())).unwrap_or(0.43) }
pub fn bar_theme_write() {
    let st = json_file(&app_file()); let light = st["scheme"].as_str() == Some("light"); let style = st["bar_style"].as_str().unwrap_or("glass").to_string(); let a = bar_alpha();
    let acc = accent(); let accl = if light { acc.clone() } else { mix(&acc, "#ffffff", 0.6) };
    let (c, fg, dim, rgb, hi) = if light { ("254,247,255", "#1d1b20", "#49454f", "0,0,0", "#ece6f0") } else { ("20,18,24", "#e6e0e9", "#cac4d0", "255,255,255", "#2b2930") };
    let (bg, border, radius) = match style.as_str() { "solid" => (format!("rgba({c},0.96)"), format!("border-bottom: 1px solid rgba({rgb},.10);"), 0), "floating" => (format!("rgba({c},{a})"), format!("border: 1px solid rgba({rgb},.12);"), 18),
        "minimal" => ("transparent".to_string(), "border: none;".to_string(), 0), _ => (format!("rgba({c},{a})"), format!("border-bottom: 1px solid rgba({rgb},.10);"), 0) };
    let shadow = if light { "none".to_string() } else if style == "minimal" { "0 1px 3px rgba(0,0,0,.95)".into() } else { "0 1px 2px rgba(0,0,0,.9)".into() };
    let mut b = format!("@define-color on-surface {fg};\n@define-color on-variant {dim};\n@define-color container-hi {hi};\n@define-color primary {accl};\n* {{ text-shadow: {shadow}; }}\n\
window#waybar {{ background: {bg}; color: {fg}; {border} border-radius: {radius}px; }}\n#window, #network, #cpu, #memory, #custom-battery, #clock, #custom-notify, #custom-display, #custom-media, #custom-disk, #custom-netspeed, #custom-nightlight, #custom-screenshot, #custom-colorpicker, #temperature, #idle_inhibitor {{ color: {fg}; }}\n#clock {{ text-shadow: {shadow}; }}\n\
#workspaces button {{ color: {dim}; }}\n#workspaces button:hover {{ color: {fg}; }}\n#workspaces button.active, #workspaces button.focused {{ color: {accl}; }}\n#custom-sep {{ background: rgba({rgb},.3); }}\ntooltip label {{ color: {fg}; }}\n");
    if let Some(fam) = st["bar_font"].as_str().filter(|f| !f.is_empty()) {
        let (sz, wt) = (st["bar_font_size"].as_f64().unwrap_or(13.0), st["bar_font_weight"].as_i64().unwrap_or(400));
        b += &format!("#clock label, #cpu label, #memory label, #window label, #network label, #pulseaudio label, #custom-battery label, #custom-media label, #custom-disk label, #custom-netspeed label, #temperature label, #backlight label {{ font-family: \"{fam}\"; font-size: {sz}px; font-weight: {wt}; }}\n");
    }
    if light { b += "#custom-battery.charging { color: #2e7d32; }\n#custom-battery.low { color: #c2185b; }\n#custom-battery.critical { color: #b3261e; }\n#custom-power { color: #b3261e; }\n#pulseaudio, #bluetooth.connected, #custom-distro { color: @primary; }\n#backlight { color: #8e4585; }\n"; }
    let css = re(r"(?s)/\* theme-begin \*/.*?/\* theme-end \*/\n?").replace(&rd(&bar_css()), "").into_owned();
    write_file(&bar_css(), &format!("{}\n\n/* theme-begin */\n{b}/* theme-end */\n", css.trim_end_matches('\n'))); restart_bar();
}
// ----- per-widget options and click actions, stored in config.jsonc -----
fn mod_span(t: &str, m: &str) -> Option<(usize, usize)> {
    let st = re(&format!(r#"(?m)^[ \t]*"{}": \{{"#, esc(m))).find(t)?; let b = t.as_bytes(); let (mut d, mut i) = (0i32, st.end() - 1);
    while i < b.len() { match b[i] { b'{' => d += 1, b'}' => d -= 1, _ => {} } if d == 0 { break; } i += 1; } Some((st.start(), (i + 1).min(t.len())))
}
fn cfg_get(module: &str, key: &str) -> Option<String> { let t = rd(&bar_cfg()); let (s, e) = mod_span(&t, module)?; re(&format!(r#""{}": "((?:[^"\\]|\\.)*)""#, esc(key))).captures(&t[s..e]).map(|m| m[1].to_string()) }
fn cfg_set(module: &str, key: &str, val: &str) {
    let mut t = rd(&bar_cfg()); let v = serde_json::to_string(val).unwrap();
    match mod_span(&t, module) {
        Some((s, e)) => { let seg = t[s..e].to_string(); let r = re(&format!(r#""{}": "(?:[^"\\]|\\.)*""#, esc(key)));
            let new = if r.is_match(&seg) { r.replace(&seg, |_: &regex::Captures| format!("\"{key}\": {v}")).into_owned() } else { seg.replacen('{', &format!("{{ \"{key}\": {v},"), 1) }; t = format!("{}{}{}", &t[..s], new, &t[e..]); }
        None => { let i = t.rfind('}').unwrap_or(t.len()); t = format!("{},\n  \"{module}\": {{ \"{key}\": {v} }}\n{}", t[..i].trim_end().trim_end_matches(','), &t[i..]); }
    }
    write_file(&bar_cfg(), &t); restart_bar(); toast("Changed · press Apply to keep");
}
/// per-widget icon: a Material Symbols name typed here replaces that widget's icon on the bar (empty = default)
fn icon_group() -> adw::PreferencesGroup {
    let mods = [("custom/distro", "App launcher"), ("bluetooth", "Bluetooth"), ("network", "Wi-Fi"), ("cpu", "CPU"), ("memory", "Memory"), ("pulseaudio", "Volume"), ("custom/battery", "Battery"), ("custom/display", "Display"), ("custom/notify", "Control center"), ("custom/power", "Power"), ("idle_inhibitor", "Keep awake")];
    let cur = json_file(&app_file())["bar_icon"].clone(); let mut rows: Vec<gtk::Widget> = vec![];
    for (id, title) in mods {
        let r = adw::EntryRow::builder().title(format!("{title} icon")).show_apply_button(true).text(cur[id].as_str().unwrap_or("")).build();
        let pre = gtk::Label::new(None); pre.set_width_chars(2); r.add_prefix(&pre);
        let show = { let pre = pre.clone(); move |n: &str| { if let Some(c) = n.strip_prefix("nf:").and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) { pre.set_markup(&format!("<span size=\"16pt\">{c}</span>")) } else { pre.set_markup(&format!("<span font_family=\"Material Symbols Rounded\" size=\"16pt\">{}</span>", gtk::glib::markup_escape_text(n))) } } }; show(cur[id].as_str().unwrap_or(""));
        r.connect_changed({ let show = show.clone(); move |e| show(e.text().trim()) });
        r.connect_apply(move |e| { let mut d = json_file(&app_file()); let n: String = e.text().trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == ':').collect();
            if n.is_empty() { if let Some(o) = d["bar_icon"].as_object_mut() { o.remove(id); } } else { d["bar_icon"][id] = serde_json::json!(n); }
            json_set(&app_file(), "bar_icon", d["bar_icon"].clone()); restart_bar(); toast("Changed · press Apply to keep"); });
        rows.push(r.upcast());
    }
    rows.push(w(&action_row("Find icon names", Some("fonts.google.com/icons, pick one and copy its name"), "Open", || spawn(&["xdg-open", "https://fonts.google.com/icons?icon.set=Material+Symbols"]))));
    group("Widget icons", Some("Type a Material Symbols name (like rocket_launch) and press the tick. Empty goes back to the default"), &rows.iter().collect::<Vec<_>>())
}
/// tray: how many icons stay on the bar and which apps are pinned there; the rest go behind a chevron
fn tray_group() -> adw::PreferencesGroup {
    let st = json_file(&app_file()); let max = st["tray_max"].as_f64().unwrap_or(4.0);
    let pinned: Vec<String> = st["tray_pinned"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let mut rows: Vec<gtk::Widget> = vec![w(&spin_row("Icons on the bar", Some("More than this and the rest hide behind a chevron. The tray disappears when it is empty"), 1.0, 12.0, 1.0, 0, max, |v| { json_set(&app_file(), "tray_max", serde_json::json!(v as i64)); restart_bar(); toast("Changed · press Apply to keep"); }))];
    let known: Vec<serde_json::Value> = serde_json::from_str(&rd(&format!("{}/.cache/niri-rust/tray-items.json", home()))).unwrap_or_default();
    if known.is_empty() { rows.push(w(&ar("No tray apps right now", Some("Apps that are running with a tray icon appear here so you can pin them")))); }
    for k in known { let (id, title) = (k["id"].as_str().unwrap_or("").to_string(), k["title"].as_str().unwrap_or("").to_string()); if id.is_empty() { continue; }
        let on = pinned.contains(&id);
        let name = if title.is_empty() { id.clone() } else { title }; rows.push(w(&switch_row(&name, Some("Keep on the bar"), on, move |on| {
            let mut d = json_file(&app_file()); let mut v: Vec<String> = d["tray_pinned"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            v.retain(|x| *x != id); if on { v.push(id.clone()); } d["tray_pinned"] = serde_json::json!(v); json_set(&app_file(), "tray_pinned", d["tray_pinned"].clone()); restart_bar(); toast("Changed · press Apply to keep"); }))); }
    group("System tray", Some("Pinned apps always stay visible"), &rows.iter().collect::<Vec<_>>())
}
fn option_groups() -> Vec<adw::PreferencesGroup> {
    let sty = json_file(&app_file())["bar_style"].as_str().unwrap_or("glass").to_string();
    let style = combo_row("Bar style", Some("Floating also needs the margins below, they are set for you"), &BAR_STYLES.map(|s| s.1), BAR_STYLES.iter().position(|s| s.0 == sty).unwrap_or(0) as u32, |i| {
        let old = json_file(&app_file())["bar_style"].as_str().unwrap_or("glass").to_string(); let new = BAR_STYLES[i as usize].0;
        json_set(&app_file(), "bar_style", serde_json::json!(new));
        if new == "floating" { margin_write([6, 10, 0, 10]); } else if old == "floating" { margin_write([0, 0, 0, 0]); }
        bar_theme_write(); crate::pages1::glass_refresh(); toast("Changed · press Apply to keep"); });
    let clocks: [(&str, &str); 4] = [("Mon 15 Dec  13:09", "{:%a %d %b  %H:%M}"), ("13:09", "{:%H:%M}"), ("13:09:42", "{:%H:%M:%S}"), ("15 Dec 2026", "{:%d %b %Y}")];
    let cur = cfg_get("clock", "format").unwrap_or_default(); let clock = combo_row("Clock shows", Some("The 24-hour switch above also applies"), &clocks.map(|c| c.0), clocks.iter().position(|c| c.1 == cur).unwrap_or(0) as u32, move |i| cfg_set("clock", "format", clocks[i as usize].1));
    let cpus: [(&str, &str); 3] = [("45%", "{usage}%"), ("CPU 45%", "CPU {usage}%"), ("Icon and 45%", "\u{F0EE0} {usage}%")]; let cc = cfg_get("cpu", "format").unwrap_or_default();
    let cpu = combo_row("CPU shows", None, &cpus.map(|c| c.0), cpus.iter().position(|c| c.1 == cc).unwrap_or(0) as u32, move |i| cfg_set("cpu", "format", cpus[i as usize].1));
    let mems: [(&str, &str); 3] = [("45%", "{percentage}%"), ("RAM 45%", "RAM {percentage}%"), ("Icon and 45%", "\u{F035B} {percentage}%")]; let mc = cfg_get("memory", "format").unwrap_or_default();
    let mem = combo_row("Memory shows", None, &mems.map(|c| c.0), mems.iter().position(|c| c.1 == mc).unwrap_or(0) as u32, move |i| cfg_set("memory", "format", mems[i as usize].1));
    // click actions: what a click on a widget opens
    let acts: [(&str, &str); 6] = [("Default dropdown", ""), ("Control center", "rsnotify toggle"), ("Niri Rust settings", "nirisettings"), ("App launcher", "launcher"), ("Power menu", "powermenu"), ("Nothing", "true")];
    let defaults = [("clock", "Clock", "wbmenu clock"), ("pulseaudio", "Volume", "wbmenu volume"), ("network", "Wi-Fi", "wbmenu network"), ("custom/battery", "Battery", "wbmenu battery"), ("bluetooth", "Bluetooth", "wbmenu bluetooth"), ("custom/power", "Power button", "wbmenu power"), ("custom/distro", "Logo button", "launcher")];
    let mut rows: Vec<gtk::Widget> = vec![];
    for (m, title, def) in defaults { let cur = cfg_get(m, "on-click").unwrap_or_default(); let idx = if cur == def || cur.is_empty() { 0 } else { acts.iter().position(|a| a.1 == cur).unwrap_or(0) };
        rows.push(w(&combo_row(title, Some(&format!("Click opens: {def}")), &acts.map(|a| a.0), idx as u32, move |i| cfg_set(m, "on-click", if i == 0 { def } else { acts[i as usize].1 })))); }
    let blabels = ["battery_label_inside", "right", "left", "hide"]; let bcur = json_file(&app_file())["battery_label"].as_str().unwrap_or("right").to_string();
    let bopts = ["inside", "right", "left", "hide"];
    let batt = combo_row("Battery label", Some("Where the percentage goes"), &["Inside the icon", "Right of the icon", "Left of the icon", "Icon only"], bopts.iter().position(|b| *b == bcur).unwrap_or(1) as u32, move |i| { let _ = &blabels; json_set(&app_file(), "battery_label", serde_json::json!(bopts[i as usize])); restart_bar(); toast("Changed · press Apply to keep"); });
    let dsz = spin_row("Logo icon size", Some("The button next to the workspaces, in pixels"), 10.0, 40.0, 1.0, 0, json_file(&app_file())["distro_size"].as_f64().unwrap_or(16.0), |v| { json_set(&app_file(), "distro_size", serde_json::json!(v as i64)); restart_bar(); toast("Changed · press Apply to keep"); });
    let marker = format!("{}/.cache/niri-rust/bar-edit", home());
    let edit = action_row("Edit the bar on the bar", Some("Click a widget on the bar to move, remove or re-icon it. Use + Add and Done on the bar"), "Start", move || { let _ = std::fs::create_dir_all(std::path::Path::new(&marker).parent().unwrap()); let _ = std::fs::write(&marker, "1"); restart_bar(); });
    let fb = gtk::FontDialogButton::new(Some(gtk::FontDialog::new())); { let st = json_file(&app_file()); let fam = st["bar_font"].as_str().unwrap_or("Roboto").to_string(); let px = st["bar_font_size"].as_f64().unwrap_or(13.0);
        let mut d = gtk::pango::FontDescription::new(); d.set_family(&fam); d.set_size((px * 0.75 * gtk::pango::SCALE as f64) as i32); d.set_weight(match st["bar_font_weight"].as_i64().unwrap_or(400) { 700.. => gtk::pango::Weight::Bold, 600..=699 => gtk::pango::Weight::Semibold, 500..=599 => gtk::pango::Weight::Medium, _ => gtk::pango::Weight::Normal }); fb.set_font_desc(&d); }
    fb.connect_font_desc_notify(|b| { let Some(d) = b.font_desc() else { return }; let fam = d.family().map(|f| f.to_string()).unwrap_or_default(); let px = (d.size() as f64 / gtk::pango::SCALE as f64 * 96.0 / 72.0).round().max(8.0);
        let wt = match d.weight() { gtk::pango::Weight::Bold | gtk::pango::Weight::Ultrabold | gtk::pango::Weight::Heavy => 700, gtk::pango::Weight::Semibold => 600, gtk::pango::Weight::Medium => 500, _ => 400 };
        let mut o = json_file(&app_file()); o["bar_font"] = serde_json::json!(fam); o["bar_font_size"] = serde_json::json!(px); o["bar_font_weight"] = serde_json::json!(wt);
        let _ = std::fs::write(app_file(), serde_json::to_string_pretty(&o).unwrap_or_default()); bar_theme_write(); toast("Changed · press Apply to keep"); });
    let font_row = ar("Bar font", Some("Family, size and weight of the text on the bar")); font_row.add_suffix(&fb);
    let font_reset = action_row("Use the default bar font", None, "Reset", || { let mut o = json_file(&app_file()); if let Some(m) = o.as_object_mut() { m.remove("bar_font"); m.remove("bar_font_size"); m.remove("bar_font_weight"); } let _ = std::fs::write(app_file(), serde_json::to_string_pretty(&o).unwrap_or_default()); bar_theme_write(); toast("Bar font reset"); });
    vec![group("Edit mode", None, &[&w(&edit)]), group("Bar text", None, &[&w(&font_row), &w(&font_reset)]), icon_group(), tray_group(), group("Style", Some("Light and dark follow Appearance"), &[&w(&style)]), group("Widget options", None, &[&w(&clock), &w(&cpu), &w(&mem), &w(&batt), &w(&dsz)]), group("Click actions", Some("What each widget opens when you click it"), &rows.iter().collect::<Vec<_>>())]
}

pub fn bar_page() -> gtk::Widget {
    let cfg0 = rd(&bar_cfg()); let h0 = bar_height() as f64;
    let look = group("Bar", Some("Transparency and blur are under Glass"), &[
        &w(&spin_row("Bar height", Some("In pixels"), 20.0, 48.0, 1.0, 0, h0, |v| { write_file(&bar_cfg(), &rep(&rd(&bar_cfg()), &re(r#"("height": )\d+"#), |m| format!("{}{}", &m[1], v as i64))); restart_bar(); toast("Changed · press Apply to keep"); })),
        &w(&switch_row("24-hour clock", Some("Off shows 12-hour time with AM/PM"), !cfg0.contains("%I:%M %p"), |on| { let t = rd(&bar_cfg()); write_file(&bar_cfg(), &if on { t.replace("%I:%M %p", "%H:%M") } else { t.replace("%H:%M", "%I:%M %p") }); restart_bar(); toast("Changed · press Apply to keep"); }))]);
    // padding / margin: four spin rows each, edited together
    let pad = Rc::new(RefCell::new(pad_read())); let mar = Rc::new(RefCell::new(margin_read())); let names = ["Top", "Right", "Bottom", "Left"];
    let mut prow: Vec<gtk::Widget> = vec![]; let mut mrow: Vec<gtk::Widget> = vec![];
    for i in 0..4 {
        let p = pad.clone(); prow.push(w(&spin_row(&format!("{} padding", names[i]), if i == 0 { Some("Space inside the bar, around the widgets, in pixels") } else { None }, 0.0, 60.0, 1.0, 0, pad.borrow()[i] as f64, move |v| { p.borrow_mut()[i] = v as i64; pad_write(*p.borrow()); })));
        let m = mar.clone(); mrow.push(w(&spin_row(&format!("{} margin", names[i]), if i == 0 { Some("Space between the bar and the screen edge (makes it float)") } else { None }, 0.0, 60.0, 1.0, 0, mar.borrow()[i] as f64, move |v| { m.borrow_mut()[i] = v as i64; margin_write(*m.borrow()); })));
    }
    let g_pad = group("Padding", None, &prow.iter().collect::<Vec<_>>()); let g_mar = group("Margin", Some("Works in every bar engine"), &mrow.iter().collect::<Vec<_>>());
    // workspace dots
    let d = Rc::new(RefCell::new(ws_read()));
    let upd = { let d = d.clone(); move |f: Box<dyn Fn(&mut Ws)>| { if !ready() { return; } f(&mut d.borrow_mut()); let d = d.clone(); later("ws", 500, move || ws_write(&d.borrow())); } }; let upd = Rc::new(upd);
    let styles = ["dots", "pill", "numbers", "lines", "apps"]; let anims = ["none", "smooth", "bouncy"];
    let st = { let u = upd.clone(); combo_row("Style", Some("Dots, a stretching pill, numbers, an underline, or the icons of the apps on each workspace"), &["Dots", "Pill", "Numbers", "Lines", "App icons"], styles.iter().position(|s| *s == d.borrow().style).unwrap_or(0) as u32, move |i| u(Box::new(move |d| d.style = styles[i as usize].into()))) };
    let an = { let u = upd.clone(); combo_row("Animation", Some("How the active workspace moves"), &["None", "Smooth", "Bouncy"], anims.iter().position(|s| *s == d.borrow().anim).unwrap_or(1) as u32, move |i| u(Box::new(move |d| d.anim = anims[i as usize].into()))) };
    let col = { let u = upd.clone(); let c = color_button(&d.borrow().color, move |c| u(Box::new(move |d| d.color = c.clone()))); let r = ar("Active colour", None); r.add_suffix(&c); r };
    let sz = { let u = upd.clone(); adw_spin("Inactive size", "Dot size of the other workspaces, in pixels", 4.0, 20.0, d.borrow().size as f64, move |v| u(Box::new(move |d| d.size = v as i64))) };
    let sa = { let u = upd.clone(); adw_spin("Active size", "Size of the current workspace, in pixels", 4.0, 30.0, d.borrow().sa as f64, move |v| u(Box::new(move |d| d.sa = v as i64))) };
    let marks: [(&str, &str); 8] = [("●  Dot", "25cf"), ("○  Ring", "25cb"), ("◆  Diamond", "25c6"), ("◇  Hollow diamond", "25c7"), ("■  Square", "25a0"), ("□  Hollow square", "25a1"), ("★  Star", "2605"), ("☆  Hollow star", "2606")];
    let ia = { let u = upd.clone(); combo_row("Active icon", Some("Dots style only"), &marks.map(|m| m.0), marks.iter().position(|m| m.1 == d.borrow().ia).unwrap_or(0) as u32, move |i| u(Box::new(move |d| d.ia = marks[i as usize].1.into()))) };
    let ib = { let u = upd.clone(); combo_row("Inactive icon", Some("Dots style only"), &marks.map(|m| m.0), marks.iter().position(|m| m.1 == d.borrow().ib).unwrap_or(1) as u32, move |i| u(Box::new(move |d| d.ib = marks[i as usize].1.into()))) };
    let gp = { let u = upd.clone(); adw_spin("Spacing", "Space between dots, in pixels", 0.0, 30.0, d.borrow().gap as f64, move |v| u(Box::new(move |d| d.gap = v as i64))) };
    let dots = group("Workspace dots", Some("Applies instantly"), &[&w(&st), &w(&sz), &w(&sa), &w(&ia), &w(&ib), &w(&gp), &w(&an), &w(&col)]);
    // widgets
    let root = gtk::Box::builder().spacing(12).homogeneous(true).margin_top(4).build(); let ed = Rc::new(Editor { lay: RefCell::new(bar_layout()), root: root.clone() }); ed.rebuild();
    let wg = adw::PreferencesGroup::builder().title("Widgets").description("Drag a widget to move it or change its order. Use Add for more widgets, spacers and separators, and × to remove one.").build(); wg.add(&root);
    let restart = group("Bar", None, &[&w(&action_row("Restart bar", Some("Use this if the bar looks wrong"), "Restart", || { restart_bar(); toast("Bar restarted"); }))]);
    let mut groups = option_groups(); groups.extend([look, g_pad, g_mar, dots, wg, restart]); page(&groups)
}
fn adw_spin(title: &str, sub: &str, lo: f64, hi: f64, v: f64, f: impl Fn(f64) + 'static) -> adw::SpinRow {
    let r = adw::SpinRow::with_range(lo, hi, 1.0); r.set_title(title); r.set_subtitle(sub); r.set_value(v); r.connect_value_notify(move |x| f(x.value())); r
}
