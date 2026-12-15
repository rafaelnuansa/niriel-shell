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
        // the new swaybg surface lands above the desktop widgets (same background layer); rsdesktop restarts so it is mapped after it, and re-reads the wallpaper for its glass
        spawn(&["sh", "-c", "sleep 0.7; pkill -f '^python3 .*rsdesktop'; sleep 0.3; exec setsid rsdesktop"]);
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
// ---- screen layout: smooth drag with a ghost, live snap target, guides, and one-click presets ----
type Rf = [f64; 4];
fn hex_rgb(h: &str) -> (f64, f64, f64) { let h = h.trim_start_matches('#'); let g = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128) as f64 / 255.0; (g(0), g(2), g(4)) }
fn rrect(cr: &gtk::cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0); cr.new_sub_path(); cr.arc(x + w - r, y + r, r, -std::f64::consts::FRAC_PI_2, 0.0); cr.arc(x + w - r, y + h - r, r, 0.0, std::f64::consts::FRAC_PI_2);
    cr.arc(x + r, y + h - r, r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI); cr.arc(x + r, y + r, r, std::f64::consts::PI, 1.5 * std::f64::consts::PI); cr.close_path();
}
/// screens in a row or column; `align` 0 start, 1 centre, 2 end across the row; positions start at 0,0
fn arrange(sizes: &[(String, i64, i64)], vertical: bool, align: u8) -> HashMap<String, [i64; 4]> {
    let big = sizes.iter().map(|s| if vertical { s.1 } else { s.2 }).max().unwrap_or(0); let mut pos = 0; let mut out = HashMap::new();
    for (n, w, h) in sizes { let cross = if vertical { *w } else { *h }; let off = match align { 0 => 0, 1 => (big - cross) / 2, _ => big - cross };
        out.insert(n.clone(), if vertical { [off, pos, *w, *h] } else { [pos, off, *w, *h] }); pos += if vertical { *h } else { *w }; }
    out
}
fn layout_group(outs: &Value) -> Option<adw::PreferencesGroup> {
    let mut order: Vec<String> = vec![]; let mut m = HashMap::new();
    for (n, o) in outs.as_object()? { if let Some(l) = o["logical"].as_object() { let g = |k: &str| l[k].as_i64().unwrap_or(0); m.insert(n.clone(), [g("x"), g("y"), g("width"), g("height")]); order.push(n.clone()); } }
    if m.is_empty() { return None; } order.sort();
    let m_len = m.len(); let (ar, ag, ab) = hex_rgb(&accent());
    let disp: Rc<RefCell<HashMap<String, Rf>>> = Rc::new(RefCell::new(m.iter().map(|(k, v)| (k.clone(), v.map(|x| x as f64))).collect()));
    let rects = Rc::new(RefCell::new(m)); let drag: Rc<RefCell<Option<(String, [i64; 4])>>> = Rc::new(RefCell::new(None)); let raw: Rc<Cell<Option<Rf>>> = Rc::new(Cell::new(None));
    let frozen: Rc<Cell<Option<(f64, f64, f64)>>> = Rc::new(Cell::new(None)); // view is frozen while dragging so the canvas never zooms under the pointer
    let area = gtk::DrawingArea::builder().content_height(300).hexpand(true).build();
    let view = |r: &HashMap<String, [i64; 4]>, w: f64, h: f64| { let x0 = r.values().map(|a| a[0]).min().unwrap() as f64; let y0 = r.values().map(|a| a[1]).min().unwrap() as f64; let x1 = r.values().map(|a| a[0] + a[2]).max().unwrap() as f64; let y1 = r.values().map(|a| a[1] + a[3]).max().unwrap() as f64;
        let (mx, my) = ((x1 - x0) * 0.35 + 120.0, (y1 - y0) * 0.2 + 100.0); let sc = (w / (x1 - x0 + 2.0 * mx)).min(h / (y1 - y0 + 2.0 * my)); let cx = (x0 + x1) / 2.0 - w / sc / 2.0; let cy = (y0 + y1) / 2.0 - h / sc / 2.0; (sc, cx, cy) };
    // easing: shown positions glide to their targets; the frame clock only runs while something moves
    let running = Rc::new(Cell::new(false));
    let animate: Rc<dyn Fn()> = { let (rects, disp, area, running, drag) = (rects.clone(), disp.clone(), area.clone(), running.clone(), drag.clone());
        Rc::new(move || { if running.get() { return; } running.set(true); let (rects, disp, running, drag) = (rects.clone(), disp.clone(), running.clone(), drag.clone());
            area.add_tick_callback(move |a, _| { let mut moving = false; { let t = rects.borrow(); let mut d = disp.borrow_mut();
                    for (n, tg) in t.iter() { let cur = d.entry(n.clone()).or_insert(tg.map(|x| x as f64)); for k in 0..4 { let dl = tg[k] as f64 - cur[k]; if dl.abs() > 0.5 { cur[k] += dl * 0.3; moving = true; } else { cur[k] = tg[k] as f64; } } } }
                a.queue_draw(); if moving || drag.borrow().is_some() { gtk::glib::ControlFlow::Continue } else { running.set(false); gtk::glib::ControlFlow::Break } }); }) };
    { let (rects, disp, drag, raw, order, frozen) = (rects.clone(), disp.clone(), drag.clone(), raw.clone(), order.clone(), frozen.clone());
      area.set_draw_func(move |a, cr, w, h| { let r = rects.borrow(); let d = disp.borrow(); let (sc, ox, oy) = frozen.get().unwrap_or_else(|| view(&r, w as f64, h as f64)); let fg = a.color(); let (fr, fgc, fb) = (fg.red() as f64, fg.green() as f64, fg.blue() as f64);
        let tp = |x: f64, y: f64| ((x - ox) * sc, (y - oy) * sc);
        // dotted canvas
        cr.set_source_rgba(fr, fgc, fb, 0.10); let mut gx = 10.0; while gx < w as f64 { let mut gy = 10.0; while gy < h as f64 { cr.rectangle(gx, gy, 1.5, 1.5); gy += 20.0; } gx += 20.0; } let _ = cr.fill();
        let dragging = drag.borrow().as_ref().map(|d| d.0.clone());
        // alignment guides between the dragged screen's snapped spot and the others
        if let Some(n) = &dragging { let [x, y, rw, rh] = r[n]; cr.set_source_rgba(ar, ag, ab, 0.9); cr.set_line_width(1.0); cr.set_dash(&[4.0, 4.0], 0.0);
            for (on, [ox2, oy2, ow, oh]) in r.iter() { if on == n { continue; }
                for (a1, b1) in [(x, *ox2), (x + rw, ox2 + ow), (x, ox2 + ow), (x + rw, *ox2), (x + rw / 2, ox2 + ow / 2)] { if a1 == b1 { let (px, _) = tp(a1 as f64, 0.0); cr.move_to(px, 6.0); cr.line_to(px, h as f64 - 6.0); let _ = cr.stroke(); } }
                for (a1, b1) in [(y, *oy2), (y + rh, oy2 + oh), (y, oy2 + oh), (y + rh, *oy2), (y + rh / 2, oy2 + oh / 2)] { if a1 == b1 { let (_, py) = tp(0.0, a1 as f64); cr.move_to(6.0, py); cr.line_to(w as f64 - 6.0, py); let _ = cr.stroke(); } } }
            cr.set_dash(&[], 0.0); }
        let mut seq: Vec<(usize, &String)> = order.iter().enumerate().collect(); seq.sort_by_key(|(_, n)| Some(*n) == dragging.as_ref());
        for (i, n) in seq { let lifted = Some(n) == dragging.as_ref(); let [x, y, rw, rh] = if lifted { raw.get().unwrap_or(d[n]) } else { d[n] }; let (px, py) = tp(x, y); let (pw, ph) = (rw * sc, rh * sc);
            if lifted { // where it will land
                let [tx, ty, tw, th] = r[n]; let (qx, qy) = tp(tx as f64, ty as f64); rrect(cr, qx, qy, tw as f64 * sc, th as f64 * sc, 10.0); cr.set_source_rgba(ar, ag, ab, 0.18); let _ = cr.fill_preserve(); cr.set_source_rgba(ar, ag, ab, 0.9); cr.set_dash(&[6.0, 4.0], 0.0); cr.set_line_width(1.5); let _ = cr.stroke(); cr.set_dash(&[], 0.0); }
            for (k, al) in [(6.0, 0.05), (4.0, 0.07), (2.0, 0.10)] { rrect(cr, px - k, py - k + 3.0, pw + 2.0 * k, ph + 2.0 * k, 12.0); cr.set_source_rgba(0.0, 0.0, 0.0, al * if lifted { 1.8 } else { 1.0 }); let _ = cr.fill(); }
            rrect(cr, px, py, pw, ph, 10.0); let gr = gtk::cairo::LinearGradient::new(px, py, px, py + ph); let k = if lifted { 1.0 } else { 0.85 };
            gr.add_color_stop_rgba(0.0, ar * 0.9 * k + 0.1, ag * 0.9 * k + 0.1, ab * 0.9 * k + 0.1, 1.0); gr.add_color_stop_rgba(1.0, ar * 0.55 * k, ag * 0.55 * k, ab * 0.55 * k, 1.0); let _ = cr.set_source(&gr); let _ = cr.fill_preserve();
            cr.set_source_rgba(1.0, 1.0, 1.0, if lifted { 0.9 } else { 0.35 }); cr.set_line_width(if lifted { 2.0 } else { 1.2 }); let _ = cr.stroke();
            let _ = cr.save(); rrect(cr, px, py, pw, ph, 10.0); cr.clip(); cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Bold);
            let fs = (pw / 11.0).clamp(11.0, 17.0); let bx = px + 10.0 + fs * 0.9; let by = py + 10.0 + fs * 0.9; cr.arc(bx, by, fs * 0.9, 0.0, 6.2832); cr.set_source_rgba(1.0, 1.0, 1.0, 0.95); let _ = cr.fill();
            cr.set_source_rgba(0.1, 0.08, 0.16, 1.0); cr.set_font_size(fs); cr.move_to(bx - fs * 0.3, by + fs * 0.35); let _ = cr.show_text(&format!("{}", i + 1));
            cr.set_source_rgba(1.0, 1.0, 1.0, 1.0); cr.set_font_size(fs); cr.move_to(bx + fs * 1.3, by + fs * 0.35); let _ = cr.show_text(n);
            cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Normal); cr.set_source_rgba(1.0, 1.0, 1.0, 0.85); cr.set_font_size(fs - 2.0); cr.move_to(px + 12.0, py + ph - 12.0 - (fs - 1.0)); let _ = cr.show_text(&format!("{}×{}", rw as i64, rh as i64));
            cr.move_to(px + 12.0, py + ph - 10.0); cr.set_source_rgba(1.0, 1.0, 1.0, 0.6); let _ = cr.show_text(&format!("{}, {}", r[n][0], r[n][1])); let _ = cr.restore(); } }); }
    let apply = { let (rects, area) = (rects.clone(), area.clone()); move |names: Vec<String>| { for n in names { let r = rects.borrow()[&n]; run(&["niri", "msg", "output", &n, "position", "set", &r[0].to_string(), &r[1].to_string()]); line_set(&[&format!("output \"{n}\"")], "position", Some(&format!("x={} y={}", r[0], r[1])), true); } area.queue_draw(); toast("Screen layout saved"); } };
    let g = gtk::GestureDrag::new(); area.add_controller(g.clone());
    { let (rects, disp, drag, raw, area, frozen) = (rects.clone(), disp.clone(), drag.clone(), raw.clone(), area.clone(), frozen.clone()); g.connect_drag_begin(move |_, px, py| { let r = rects.borrow(); let v = view(&r, area.width() as f64, area.height() as f64); let (sc, ox, oy) = v;
        let hit = r.iter().find(|(_, [x, y, w, h])| (*x as f64 - ox) * sc <= px && px <= ((*x + *w) as f64 - ox) * sc && (*y as f64 - oy) * sc <= py && py <= ((*y + *h) as f64 - oy) * sc).map(|(n, v)| (n.clone(), *v));
        if let Some((n, o)) = &hit { frozen.set(Some(v)); raw.set(Some(o.map(|x| x as f64))); disp.borrow_mut().insert(n.clone(), o.map(|x| x as f64)); area.set_cursor_from_name(Some("grabbing")); } *drag.borrow_mut() = hit; }); }
    { let (rects, drag, raw, area, frozen, animate) = (rects.clone(), drag.clone(), raw.clone(), area.clone(), frozen.clone(), animate.clone()); g.connect_drag_update(move |_, dx, dy| { let Some((n, o)) = drag.borrow().clone() else { return }; let Some((sc, ..)) = frozen.get() else { return };
        // the ghost follows the pointer exactly; the dashed outline shows the snapped spot it will settle on
        let rw = [o[0] as f64 + dx / sc, o[1] as f64 + dy / sc, o[2] as f64, o[3] as f64]; raw.set(Some(rw)); let mut r = rects.borrow_mut(); r.insert(n.clone(), [rw[0].round() as i64, rw[1].round() as i64, o[2], o[3]]); let s = snap_rects(&r, &n); r.insert(n, s); drop(r); animate(); area.queue_draw(); }); }
    { let (drag, raw, disp, apply, frozen, area, animate) = (drag.clone(), raw.clone(), disp.clone(), apply.clone(), frozen.clone(), area.clone(), animate.clone()); g.connect_drag_end(move |_, _, _| { frozen.set(None); area.set_cursor_from_name(Some("grab")); let Some((n, _)) = drag.borrow_mut().take() else { return };
        if let Some(rw) = raw.take() { disp.borrow_mut().insert(n.clone(), rw); } animate(); apply(vec![n]); }); }
    { let (rects, drag, a2, frozen) = (rects.clone(), drag.clone(), area.clone(), frozen.clone()); let mc = gtk::EventControllerMotion::new(); mc.connect_motion(move |_, px, py| { if drag.borrow().is_some() { return; } let r = rects.borrow(); let (sc, ox, oy) = frozen.get().unwrap_or_else(|| view(&r, a2.width() as f64, a2.height() as f64));
        let over = r.values().any(|[x, y, w, h]| (*x as f64 - ox) * sc <= px && px <= ((*x + *w) as f64 - ox) * sc && (*y as f64 - oy) * sc <= py && py <= ((*y + *h) as f64 - oy) * sc); a2.set_cursor_from_name(Some(if over { "grab" } else { "default" })); }); area.add_controller(mc); }
    let frame = gtk::Frame::builder().child(&area).margin_top(6).margin_bottom(6).margin_start(6).margin_end(6).build(); let row = adw::PreferencesRow::new(); row.set_activatable(false); row.set_child(Some(&frame));
    // presets: little previews of the arrangement they produce
    let apply_layout = { let (rects, apply, animate, area) = (rects.clone(), apply.clone(), animate.clone(), area.clone()); Rc::new(move |n: HashMap<String, [i64; 4]>| { let names: Vec<String> = n.keys().cloned().collect(); *rects.borrow_mut() = n; animate(); area.queue_draw(); apply(names); }) };
    let sizes: Vec<(String, i64, i64)> = { let r = rects.borrow(); let mut v: Vec<_> = r.iter().map(|(n, a)| (n.clone(), a[0], a[1], a[2], a[3])).collect(); v.sort_by_key(|t| (t.1, t.2)); v.into_iter().map(|t| (t.0, t.3, t.4)).collect() };
    let mut rev = sizes.clone(); rev.reverse();
    // alignment presets only differ when the screens differ in size, so they only appear then (two equal screens would give identical thumbnails)
    let (same_h, same_w) = (sizes.iter().all(|t| t.2 == sizes[0].2), sizes.iter().all(|t| t.1 == sizes[0].1));
    let mut presets: Vec<(&str, HashMap<String, [i64; 4]>)> = vec![("Side by side", arrange(&sizes, false, 1))];
    if !same_h { presets.push(("Top aligned", arrange(&sizes, false, 0))); presets.push(("Bottom aligned", arrange(&sizes, false, 2))); }
    presets.push(("Flip order", arrange(&rev, false, 1))); presets.push(("Stacked", arrange(&sizes, true, 1)));
    if !same_w { presets.push(("Left aligned", arrange(&sizes, true, 0))); presets.push(("Right aligned", arrange(&sizes, true, 2))); }
    presets.push(("Stacked, flipped", arrange(&rev, true, 1)));
    let nums: HashMap<String, usize> = order.iter().enumerate().map(|(i, n)| (n.clone(), i + 1)).collect();   // same numbers as the badges above
    let flow = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).max_children_per_line(8).min_children_per_line(2).row_spacing(8).column_spacing(8).homogeneous(true).margin_top(8).margin_bottom(10).margin_start(8).margin_end(8).build();
    for (name, lay) in presets {
        let pv = gtk::DrawingArea::builder().content_width(84).content_height(50).build(); let l2 = lay.clone(); let nums = nums.clone();
        pv.set_draw_func(move |a, cr, w, h| { let fg = a.color(); let x1 = l2.values().map(|r| r[0] + r[2]).max().unwrap_or(1) as f64; let y1 = l2.values().map(|r| r[1] + r[3]).max().unwrap_or(1) as f64; let sc = ((w as f64 - 8.0) / x1).min((h as f64 - 8.0) / y1);
            let (ox, oy) = ((w as f64 - x1 * sc) / 2.0, (h as f64 - y1 * sc) / 2.0); for (n, r) in l2.iter() { let (rx, ry, rw, rh) = (ox + r[0] as f64 * sc, oy + r[1] as f64 * sc, r[2] as f64 * sc - 1.5, r[3] as f64 * sc - 1.5); rrect(cr, rx, ry, rw, rh, 3.0); cr.set_source_rgba(ar, ag, ab, 0.9); let _ = cr.fill_preserve(); cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, 0.35); cr.set_line_width(1.0); let _ = cr.stroke();
                let t = nums.get(n).copied().unwrap_or(0).to_string(); cr.select_font_face("Sans", gtk::cairo::FontSlant::Normal, gtk::cairo::FontWeight::Bold); cr.set_font_size((rh * 0.6).clamp(8.0, 14.0)); if let Ok(e) = cr.text_extents(&t) { cr.set_source_rgba(1.0, 1.0, 1.0, 0.95); cr.move_to(rx + (rw - e.width()) / 2.0 - e.x_bearing(), ry + (rh - e.height()) / 2.0 - e.y_bearing()); let _ = cr.show_text(&t); } } });
        let lbl = gtk::Label::builder().label(name).css_classes(["caption"]).build(); let col = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(4).margin_top(6).margin_bottom(4).margin_start(4).margin_end(4).build(); col.append(&pv); col.append(&lbl);
        let b = gtk::Button::builder().child(&col).css_classes(["flat"]).build(); { let al = apply_layout.clone(); b.connect_clicked(move |_| al(lay.clone())); } flow.append(&b); }
    let prow = adw::PreferencesRow::new(); prow.set_activatable(false); prow.set_child(Some(&flow));
    let mut rows: Vec<gtk::Widget> = vec![w(&row)]; if m_len > 1 { rows.push(w(&prow)); }
    Some(group("Screen layout", Some(if m_len > 1 { "Drag a screen to move it: the outline shows where it lands and it snaps to the edges of the others. Or pick a preset below." } else { "Drag screens to arrange them. Plug in a second screen and it shows up here." }), &rows.iter().collect::<Vec<_>>()))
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
