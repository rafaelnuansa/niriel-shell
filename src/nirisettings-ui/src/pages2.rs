use crate::util::*;
use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use adw::prelude::*;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

// ---------- Wallpaper ----------
const IMG: [&str; 6] = [".png", ".jpg", ".jpeg", ".webp", ".bmp", ".gif"]; const FILL: [&str; 5] = ["fill", "fit", "stretch", "center", "tile"];
struct Wall { dir: RefCell<String>, cur: RefCell<String>, token: Cell<u32>, buttons: RefCell<HashMap<String, (gtk::Button, gtk::Picture)>>, files: RefCell<Vec<String>>, shown: Cell<usize>, flow: gtk::FlowBox, folder: gtk::Label, fit: gtk::DropDown, root: gtk::Box }
impl Wall {
    fn load_dir(self: &Rc<Self>) {
        self.token.set(self.token.get() + 1); self.buttons.borrow_mut().clear(); while let Some(c) = self.flow.first_child() { self.flow.remove(&c); }
        let dir = self.dir.borrow().clone(); let mut files: Vec<String> = std::fs::read_dir(&dir).map(|d| d.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|f| IMG.iter().any(|x| f.to_lowercase().ends_with(x))).collect()).unwrap_or_default(); files.sort();
        *self.files.borrow_mut() = files.into_iter().map(|f| format!("{dir}/{f}")).collect(); self.shown.set(0); self.more();
    }
    /// add the next batch of thumbnails; called again when the list is scrolled to its end ("infinite" load more)
    fn more(self: &Rc<Self>) {
        let (a, files) = (self.shown.get(), self.files.borrow().clone()); let batch: Vec<String> = files.iter().skip(a).take(30).cloned().collect(); if batch.is_empty() { return; } self.shown.set(a + batch.len());
        let mut queue = VecDeque::new();
        for path in batch {
            let f = path.rsplit('/').next().unwrap_or("").to_string(); let pic = gtk::Picture::new(); pic.set_content_fit(gtk::ContentFit::Cover); pic.set_can_shrink(true); pic.set_size_request(200, 112); pic.set_overflow(gtk::Overflow::Hidden);
            let b = gtk::Button::builder().child(&pic).tooltip_text(&f).build(); b.add_css_class("thumb"); if path == *self.cur.borrow() { b.add_css_class("current"); }
            let (me, p2) = (self.clone(), path.clone()); b.connect_clicked(move |_| me.apply(&p2)); self.flow.append(&b); self.buttons.borrow_mut().insert(path.clone(), (b, pic.clone())); queue.push_back((path, pic));
        }
        // thumbnails are decoded one per idle tick so the window stays responsive and only one image is in memory at a time
        let (token, me) = (self.token.get(), self.clone()); let q = Rc::new(RefCell::new(queue));
        gtk::glib::idle_add_local(move || {
            if token != me.token.get() { return gtk::glib::ControlFlow::Break; }
            let Some((p, pic)) = q.borrow_mut().pop_front() else { return gtk::glib::ControlFlow::Break };
            if let Ok(pb) = gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(&p, 260, 146, true) { pic.set_paintable(Some(&gtk::gdk::Texture::for_pixbuf(&pb))); }
            gtk::glib::ControlFlow::Continue
        });
    }
    fn apply(self: &Rc<Self>, path: &str) {
        if path.is_empty() { return; } let mode = FILL[self.fit.selected() as usize]; let p = path.to_string();
        let ok = edit(|t| { let t = rep(t, &re(r#"(spawn-at-startup "swaybg" "-i" ")[^"]*"#), |m| format!("{}{}", &m[1], p)); rep(&t, &re(r#"(spawn-at-startup "swaybg"[^\n]*"-m" ")[^"]*"#), |m| format!("{}{}", &m[1], mode)) });
        if !ok { return; }
        run(&["pkill", "-x", "swaybg"]); spawn(&["swaybg", "-i", path, "-m", mode]);
        if json_file(&app_file())["theme_wall"].as_bool().unwrap_or(false) { spawn(&["nirisettings", "--apply-theme"]); } // follow the wallpaper
        if let Some((b, _)) = self.buttons.borrow().get(&*self.cur.borrow()) { b.remove_css_class("current"); } if let Some((b, _)) = self.buttons.borrow().get(path) { b.add_css_class("current"); } *self.cur.borrow_mut() = path.to_string();
    }
}
pub fn wallpaper_page() -> gtk::Widget {
    let t = read(); let dir = json_file(&app_file())["wall_dir"].as_str().map(String::from).unwrap_or(format!("{}/Pictures/Wallpapers", home()));
    let cur = re(r#"spawn-at-startup "swaybg" "-i" "([^"]*)""#).captures(&t).map(|m| m[1].to_string()).unwrap_or_default();
    let mode = re(r#"spawn-at-startup "swaybg"[^\n]*"-m" "([^"]*)""#).captures(&t).map(|m| m[1].to_string()).unwrap_or("fill".into());
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0); let bar = gtk::Box::builder().spacing(8).margin_top(12).margin_start(16).margin_end(16).build(); root.append(&bar);
    let b1 = gtk::Button::with_label("Browse for a picture…"); b1.add_css_class("suggested-action"); let b2 = gtk::Button::with_label("Choose folder…");
    let folder = gtk::Label::builder().label(&dir).xalign(0.0).hexpand(true).ellipsize(gtk::pango::EllipsizeMode::Start).build(); folder.add_css_class("dim-label");
    let fit = gtk::DropDown::from_strings(&["Fill", "Fit", "Stretch", "Center", "Tile"]); fit.set_tooltip_text(Some("How the picture fits the screen")); fit.set_selected(FILL.iter().position(|m| *m == mode).unwrap_or(0) as u32);
    let b3 = gtk::Button::with_label("Quick picker"); b3.set_tooltip_text(Some("Bottom sheet to switch wallpaper from anywhere: Super+Shift+W")); b3.connect_clicked(|_| spawn(&["wbpanel", "wallpaper"]));
    for x in [b1.upcast_ref::<gtk::Widget>(), b2.upcast_ref(), b3.upcast_ref(), folder.upcast_ref(), fit.upcast_ref()] { bar.append(x); }
    let flow = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).homogeneous(true).min_children_per_line(2).max_children_per_line(6).row_spacing(10).column_spacing(10).margin_top(12).margin_bottom(12).margin_start(16).margin_end(16).valign(gtk::Align::Start).build();
    let sw = gtk::ScrolledWindow::builder().vexpand(true).child(&flow).build(); root.append(&sw);
    let me = Rc::new(Wall { dir: RefCell::new(dir), cur: RefCell::new(cur), token: Cell::new(0), buttons: RefCell::new(HashMap::new()), files: RefCell::new(vec![]), shown: Cell::new(0), flow, folder, fit: fit.clone(), root: root.clone() });
    { let m = me.clone(); sw.connect_edge_reached(move |_, p| if p == gtk::PositionType::Bottom { m.more(); }); }
    { let m = me.clone(); fit.connect_selected_notify(move |_| if ready() { let c = m.cur.borrow().clone(); m.apply(&c) }); }
    { let m = me.clone(); b1.connect_clicked(move |_| { let f = gtk::FileFilter::new(); f.set_name(Some("Pictures")); for x in IMG { f.add_suffix(&x[1..]); } let l = gtk::gio::ListStore::new::<gtk::FileFilter>(); l.append(&f);
        let d = gtk::FileDialog::builder().title("Choose a wallpaper").filters(&l).build(); let m2 = m.clone(); let win = m.root.root().and_downcast::<gtk::Window>(); d.open(win.as_ref(), gtk::gio::Cancellable::NONE, move |r| { if let Ok(f) = r { if let Some(p) = f.path() { m2.apply(&p.to_string_lossy()); } } }); }); }
    { let m = me.clone(); b2.connect_clicked(move |_| { let d = gtk::FileDialog::builder().title("Choose a folder of pictures").build(); let m2 = m.clone(); let win = m.root.root().and_downcast::<gtk::Window>();
        d.select_folder(win.as_ref(), gtk::gio::Cancellable::NONE, move |r| { if let Ok(f) = r { if let Some(p) = f.path() { let p = p.to_string_lossy().to_string(); json_set(&app_file(), "wall_dir", Value::String(p.clone())); m2.folder.set_label(&p); *m2.dir.borrow_mut() = p; m2.load_dir(); } } }); }); }
    me.load_dir(); std::mem::forget(me); root.upcast()
}

// ---------- Display ----------
pub fn snap_rects(rects: &HashMap<String, [i64; 4]>, name: &str) -> [i64; 4] {
    let [x, y, w, h] = rects[name]; let mut best: Option<(i64, i64, i64)> = None;
    for (n, [ox, oy, ow, oh]) in rects { if n == name { continue; }
        for nx in [ox + ow, ox - w, *ox, ox + ow - w] { for ny in [*oy, oy + oh - h, oy + (oh - h) / 2, oy + oh, oy - h] {
            let touch = ((nx == ox + ow || nx == ox - w) && ny < oy + oh && ny + h > *oy) || ((ny == oy + oh || ny == oy - h) && nx < ox + ow && nx + w > *ox); if !touch { continue; }
            let d = (nx - x).abs() + (ny - y).abs(); if best.map(|b| d < b.0).unwrap_or(true) { best = Some((d, nx, ny)); } } } }
    best.map(|b| [b.1, b.2, w, h]).unwrap_or([x, y, w, h])
}
pub fn auto_arrange(rects: &HashMap<String, [i64; 4]>, vertical: bool) -> HashMap<String, [i64; 4]> {
    let mut names: Vec<&String> = rects.keys().collect(); names.sort_by_key(|n| rects[*n][if vertical { 1 } else { 0 }]);
    let big = rects.values().map(|r| if vertical { r[2] } else { r[3] }).max().unwrap_or(0); let mut pos = 0; let mut out = HashMap::new();
    for n in names { let [_, _, w, h] = rects[n]; out.insert(n.clone(), if vertical { [(big - w) / 2, pos, w, h] } else { [pos, (big - h) / 2, w, h] }); pos += if vertical { h } else { w }; }
    out
}
fn layout_group(outs: &Value) -> Option<adw::PreferencesGroup> {
    let mut order: Vec<String> = vec![]; let mut m = HashMap::new();
    for (n, o) in outs.as_object()? { if let Some(l) = o["logical"].as_object() { let g = |k: &str| l[k].as_i64().unwrap_or(0); m.insert(n.clone(), [g("x"), g("y"), g("width"), g("height")]); order.push(n.clone()); } }
    if m.is_empty() { return None; } order.sort();
    let m_len = m.len(); let rects = Rc::new(RefCell::new(m)); let drag: Rc<RefCell<Option<(String, [i64; 4])>>> = Rc::new(RefCell::new(None));
    let area = gtk::DrawingArea::builder().content_height(230).hexpand(true).build();
    let view = |r: &HashMap<String, [i64; 4]>, w: f64, h: f64| { let x0 = r.values().map(|a| a[0]).min().unwrap() as f64; let y0 = r.values().map(|a| a[1]).min().unwrap() as f64; let x1 = r.values().map(|a| a[0] + a[2]).max().unwrap() as f64; let y1 = r.values().map(|a| a[1] + a[3]).max().unwrap() as f64;
        let (mx, my) = ((x1 - x0) * 0.5 + 200.0, (y1 - y0) * 0.5 + 200.0); let sc = (w / (x1 - x0 + 2.0 * mx)).min(h / (y1 - y0 + 2.0 * my)); (sc, x0 - mx, y0 - my) };
    { let (rects, drag, order) = (rects.clone(), drag.clone(), order.clone()); area.set_draw_func(move |_, cr, w, h| { let r = rects.borrow(); let (sc, ox, oy) = view(&r, w as f64, h as f64); cr.select_font_face("Maple Mono", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Normal);
        for (i, n) in order.iter().enumerate() { let [x, y, rw, rh] = r[n]; let (px, py, pw, ph) = ((x as f64 - ox) * sc, (y as f64 - oy) * sc, rw as f64 * sc, rh as f64 * sc); let active = drag.borrow().as_ref().map(|d| &d.0 == n).unwrap_or(false);
            cr.rectangle(px, py, pw, ph); cr.set_source_rgba(0.82, 0.74, 1.0, if active { 0.95 } else { 0.7 }); let _ = cr.fill_preserve(); cr.set_source_rgba(0.31, 0.22, 0.55, 1.0); cr.set_line_width(2.0); let _ = cr.stroke();
            cr.set_source_rgba(0.1, 0.08, 0.16, 1.0); cr.set_font_size(13.0); cr.move_to(px + 10.0, py + 22.0); let _ = cr.show_text(&format!("{}  {n}", i + 1)); cr.set_font_size(11.0); cr.move_to(px + 10.0, py + 40.0); let _ = cr.show_text(&format!("{rw}×{rh}  ({x}, {y})")); } }); }
    let apply = { let (rects, area) = (rects.clone(), area.clone()); move |names: Vec<String>| { for n in names { let r = rects.borrow()[&n]; run(&["niri", "msg", "output", &n, "position", "set", &r[0].to_string(), &r[1].to_string()]); line_set(&[&format!("output \"{n}\"")], "position", Some(&format!("x={} y={}", r[0], r[1])), true); } area.queue_draw(); toast("Screen layout saved"); } };
    let g = gtk::GestureDrag::new(); area.add_controller(g.clone());
    { let (rects, drag, area) = (rects.clone(), drag.clone(), area.clone()); g.connect_drag_begin(move |_, px, py| { let r = rects.borrow(); let (sc, ox, oy) = view(&r, area.width() as f64, area.height() as f64);
        *drag.borrow_mut() = r.iter().find(|(_, [x, y, w, h])| (*x as f64 - ox) * sc <= px && px <= ((*x + *w) as f64 - ox) * sc && (*y as f64 - oy) * sc <= py && py <= ((*y + *h) as f64 - oy) * sc).map(|(n, v)| (n.clone(), *v)); }); }
    { let (rects, drag, area) = (rects.clone(), drag.clone(), area.clone()); g.connect_drag_update(move |_, dx, dy| { let Some((n, o)) = drag.borrow().clone() else { return }; let sc = view(&rects.borrow(), area.width() as f64, area.height() as f64).0;
        rects.borrow_mut().insert(n, [o[0] + (dx / sc).round() as i64, o[1] + (dy / sc).round() as i64, o[2], o[3]]); area.queue_draw(); }); }
    { let (rects, drag, apply) = (rects.clone(), drag.clone(), apply.clone()); g.connect_drag_end(move |_, _, _| { let Some((n, _)) = drag.borrow_mut().take() else { return }; let s = snap_rects(&rects.borrow(), &n); rects.borrow_mut().insert(n.clone(), s); apply(vec![n]); }); }
    let frame = gtk::Frame::builder().child(&area).margin_top(6).margin_bottom(6).margin_start(6).margin_end(6).build(); let row = adw::PreferencesRow::new(); row.set_activatable(false); row.set_child(Some(&frame));
    let arrange = |vertical: bool| { let (rects, apply) = (rects.clone(), apply.clone()); move || { let n = auto_arrange(&rects.borrow(), vertical); let names: Vec<String> = n.keys().cloned().collect(); *rects.borrow_mut() = n; apply(names); } };
    Some(group("Screen layout", Some(if m_len > 1 { "Drag a screen to move it. It snaps to the edge of the others." } else { "Drag screens to arrange them. Plug in a second screen and it shows up here." }), &[&w(&row), &w(&action_row("Auto arrange", Some("Line the screens up side by side, in their current order"), "Arrange", arrange(false))), &w(&action_row("Stack vertically", Some("Put the screens on top of each other instead"), "Stack", arrange(true)))]))
}
/// macOS-style "Larger Text ... More Space" picker: each card shows what the screen's logical size becomes.
fn scale_picker(name: &str, path: &str, o: &Value) -> gtk::Widget {
    let m = &o["modes"][o["current_mode"].as_u64().unwrap_or(0) as usize]; let (pw, ph) = (m["width"].as_f64().unwrap_or(1920.0), m["height"].as_f64().unwrap_or(1080.0));
    let cur = o["logical"]["scale"].as_f64().unwrap_or(1.0); let scales = [2.0, 1.5, 1.25, 1.0, 0.8];
    let row = gtk::Box::builder().spacing(8).homogeneous(true).margin_top(12).margin_start(12).margin_end(12).build(); let mut first: Option<gtk::ToggleButton> = None;
    for sc in scales {
        let b = gtk::ToggleButton::new(); b.add_css_class("scale-card"); let v = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).build();
        let aa = gtk::Label::new(None); aa.set_markup(&format!("<span size='{}'>Aa</span>", ((9.0 + 10.0 / sc) * 1024.0) as i64)); v.append(&aa);
        let l = gtk::Label::new(Some(&format!("{}×{}", (pw / sc).round(), (ph / sc).round()))); l.add_css_class("caption"); v.append(&l); b.set_child(Some(&v));
        if let Some(f) = &first { b.set_group(Some(f)); } else { first = Some(b.clone()); } b.set_active((cur - sc).abs() < 0.02);
        let (n, p) = (name.to_string(), path.to_string()); b.connect_toggled(move |b| { if !b.is_active() || !ready() { return; } run(&["niri", "msg", "output", &n, "scale", &format!("{sc:.2}")]); line_set(&[&p], "scale", Some(&format!("{sc:.2}")), true); toast("Saved"); });
        row.append(&b);
    }
    let cap = gtk::Box::builder().spacing(8).homogeneous(true).margin_start(12).margin_end(12).margin_bottom(12).build();
    for t in ["Larger Text", "", "", "Default", "More Space"] { let l = gtk::Label::new(Some(t)); l.add_css_class("dim-label"); l.add_css_class("caption"); cap.append(&l); }
    let col = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build(); let t = gtk::Label::builder().label("Resolution").xalign(0.0).margin_start(14).margin_top(12).build(); t.add_css_class("heading"); col.append(&t); col.append(&row); col.append(&cap);
    let r = adw::PreferencesRow::new(); r.set_activatable(false); r.set_child(Some(&col)); w(&r)
}
pub fn display_page() -> gtk::Widget {
    let outs = niri_json(&["outputs"]); let mut groups = vec![];
    let active = || niri_json(&["outputs"]).as_object().map(|o| o.values().filter(|v| v["logical"].is_object()).count()).unwrap_or(0);
    let (mx, now) = (run(&["brightnessctl", "-c", "backlight", "max"]).parse::<f64>(), run(&["brightnessctl", "-c", "backlight", "get"]).parse::<f64>());
    if let (Ok(mx), Ok(now)) = (mx, now) { let r = scale_row("Brightness", Some("Built-in screen"), 5.0, 100.0, 1.0, (now * 100.0 / mx).round(), |v| { spawn(&["brightnessctl", "-c", "backlight", "set", &format!("{}%", v.round())]); }); groups.push(group("Brightness", None, &[&w(&r)])); }
    if let Some(g) = layout_group(&outs) { groups.push(g); }
    let Some(map) = outs.as_object() else { return page(&groups) }; let multi = map.len() > 1;
    for (name, o) in map {
        let on = o["logical"].is_object(); let lg = o["logical"].clone(); let path = format!("output \"{name}\""); let mut rows: Vec<gtk::Widget> = vec![];
        let modes: Vec<String> = o["modes"].as_array().map(|a| a.iter().map(|m| format!("{}x{}@{:.3}", m["width"], m["height"], m["refresh_rate"].as_f64().unwrap_or(0.0) / 1000.0)).collect()).unwrap_or_default();
        { let (n, p) = (name.clone(), path.clone()); rows.push(w(&switch_row("Turn on this screen", Some("Switch a screen off without unplugging it"), on, move |on| { if !ready() { return; }
            if !on && active() <= 1 { toast("You can't turn off your only screen"); return; } run(&["niri", "msg", "output", &n, if on { "on" } else { "off" }]); line_set(&[&p], "off", None, !on); }))); }
        rows.push(scale_picker(name, &path, o));
        { let (n, p, ms) = (name.clone(), path.clone(), modes.clone()); let labels: Vec<&str> = modes.iter().map(|s| s.as_str()).collect(); rows.push(w(&combo_row("Display mode", Some("Exact resolution and refresh rate (advanced)"), &labels, o["current_mode"].as_u64().unwrap_or(0) as u32, move |i| { let m = ms[i as usize].clone(); run(&["niri", "msg", "output", &n, "mode", &m]); line_set(&[&p], "mode", Some(&format!("\"{m}\"")), true); }))); }
        let tf = ["normal", "90", "180", "270", "flipped", "flipped-90", "flipped-180", "flipped-270"];
        let cur_t = lg["transform"].as_str().unwrap_or("Normal").to_lowercase().replace("flipped90", "flipped-90").replace("flipped180", "flipped-180").replace("flipped270", "flipped-270").replace('_', "-");
        { let (n, p) = (name.clone(), path.clone()); rows.push(w(&combo_row("Rotation", Some("Turn the picture, or mirror it"), &["Normal", "90°", "180°", "270°", "Flipped", "Flipped 90°", "Flipped 180°", "Flipped 270°"], tf.iter().position(|x| *x == cur_t).unwrap_or(0) as u32, move |i| { let v = tf[i as usize]; run(&["niri", "msg", "output", &n, "transform", v]); line_set(&[&p], "transform", Some(&format!("\"{v}\"")), true); }))); }
        if o["vrr_supported"].as_bool().unwrap_or(false) { let (n, p) = (name.clone(), path.clone()); rows.push(w(&switch_row("Variable refresh rate", Some("Smoother games and video on supported screens"), o["vrr_enabled"].as_bool().unwrap_or(false), move |v| { run(&["niri", "msg", "output", &n, "vrr", if v { "on" } else { "off" }]); line_set(&[&p], "variable-refresh-rate", None, v); }))); }
        if multi && on {
            let (px, py) = (adw::SpinRow::with_range(-8000.0, 8000.0, 10.0), adw::SpinRow::with_range(-8000.0, 8000.0, 10.0)); px.set_title("Position X"); px.set_subtitle("Where this screen sits next to the others"); py.set_title("Position Y");
            px.set_value(lg["x"].as_f64().unwrap_or(0.0)); py.set_value(lg["y"].as_f64().unwrap_or(0.0));
            let send = { let (n, p, px, py) = (name.clone(), path.clone(), px.clone(), py.clone()); move || { if !ready() { return; } let (n, p, x, y) = (n.clone(), p.clone(), px.value() as i64, py.value() as i64); later(&format!("pos{n}"), 700, move || { run(&["niri", "msg", "output", &n, "position", "set", &x.to_string(), &y.to_string()]); line_set(&[&p], "position", Some(&format!("x={x} y={y}")), true); }); } };
            let s2 = send.clone(); px.connect_value_notify(move |_| send()); py.connect_value_notify(move |_| s2()); rows.push(w(&px)); rows.push(w(&py));
        }
        let info = if on { format!("{}×{} logical", lg["width"], lg["height"]) } else { "off".into() };
        let phys = o["physical_size"].as_array().map(|p| format!("{}×{} mm · {info}", p[0], p[1])).unwrap_or(info);
        groups.push(group(&format!("{name} · {} {}", o["make"].as_str().unwrap_or(""), o["model"].as_str().unwrap_or("")), Some(&phys), &rows.iter().collect::<Vec<_>>()));
    }
    let mut acts: Vec<gtk::Widget> = [("Only laptop", "Turn external screens off", "laptop"), ("Duplicate", "Show the same picture on both screens", "mirror"), ("Extend", "Use the external screen as extra space", "extend"), ("Only external", "Turn the laptop screen off", "external")]
        .iter().map(|(t, d, m)| { let m = m.to_string(); w(&action_row(t, Some(d), "Apply", move || spawn(&["displaymode", "apply", &m]))) }).collect();
    acts.push(w(&action_row("Open the Win+P panel", Some("Quick switcher"), "Open", || spawn(&["displaymode", "menu"]))));
    groups.push(group("Multiple screens", Some("Plugged-in screens are detected automatically."), &acts.iter().collect::<Vec<_>>())); page(&groups)
}
