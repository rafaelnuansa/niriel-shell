//! Native Rust app launcher (GTK3 + layer-shell). Reads the fuzzel look settings (rows, radius, glass) so niri settings drives it too.
//! usage: rslauncher | rslauncher dmenu (lines on stdin, prints the chosen one)
use gio::prelude::*;
use gtk::prelude::*;
use gtk_layer_shell::LayerShell;
use std::cell::RefCell;
use std::rc::Rc;

fn home() -> String { std::env::var("HOME").unwrap_or_default() }
fn ini(path: &str, section: &str, key: &str, default: &str) -> String {
    let mut sec = "main".to_string();
    for ln in std::fs::read_to_string(path).unwrap_or_default().lines() {
        let t = ln.trim();
        if t.starts_with('[') && t.ends_with(']') { sec = t[1..t.len() - 1].to_string(); continue; }
        if sec == section { if let Some((k, v)) = t.split_once('=') { if k.trim() == key { return v.trim().to_string(); } } }
    }
    default.to_string()
}
fn rgba(h: &str) -> String {
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255);
    format!("rgba({},{},{},{:.2})", p(0), p(2), p(4), p(6) as f32 / 255.0)
}

struct Entry { name: String, sub: String, key: String, icon: Option<gio::Icon>, app: Option<gio::AppInfo> }

fn score(q: &str, t: &str) -> Option<u8> {
    let t = t.to_lowercase();
    if t.starts_with(q) { return Some(0); }
    if t.contains(q) { return Some(1); }
    let mut it = t.chars(); if q.chars().all(|c| it.any(|x| x == c)) { Some(2) } else { None }
}

fn main() {
    gtk::init().expect("gtk");
    let dmenu = std::env::args().nth(1).as_deref() == Some("dmenu");
    let (fz, th) = (format!("{}/.config/fuzzel/fuzzel.ini", home()), format!("{}/.config/fuzzel/fuzzel_theme.ini", home()));
    let font = ini(&fz, "main", "font", "Maple Mono:size=14"); let family = font.split(':').next().unwrap_or("Maple Mono").to_string();
    let size: i32 = font.split("size=").nth(1).and_then(|s| s.split(|c: char| !c.is_ascii_digit()).next()).and_then(|s| s.parse().ok()).unwrap_or(14);
    let lines: i32 = ini(&fz, "main", "lines", "7").parse().unwrap_or(7); let lh: i32 = ini(&fz, "main", "line-height", "34").parse().unwrap_or(34);
    let hp: i32 = ini(&fz, "main", "horizontal-pad", "20").parse().unwrap_or(20);
    let width = (ini(&fz, "main", "width", "46").parse::<f32>().unwrap_or(46.0) * size as f32 * 0.62) as i32 + 2 * hp;
    let radius: i32 = ini(&fz, "border", "radius", "18").parse().unwrap_or(18); let icons = ini(&fz, "main", "icons-enabled", "yes") != "no";
    let anchor = ini(&fz, "main", "anchor", "top"); let ymargin: i32 = ini(&fz, "main", "y-margin", "160").parse().unwrap_or(160);
    let bg = ini(&th, "colors", "background", "1e1e1ed9"); let sel = ini(&th, "colors", "selection", "0a84ffff");
    // shadcn/ui "command palette" look: zinc palette, hairline borders, soft selected row
    let alpha = u8::from_str_radix(bg.get(6..8).unwrap_or("ff"), 16).unwrap_or(255) as f32 / 255.0; let _ = &sel;
    let css = format!("* {{ font-family: \"{family}\"; font-size: {size}px; color: #fafafa; text-shadow: none; box-shadow: none; }} window {{ background: transparent; }} \
        #card {{ background: rgba(9,9,11,{alpha:.2}); border-radius: {radius}px; border: 1px solid #27272a; padding: 0; }} \
        #head {{ border-bottom: 1px solid #27272a; padding: 4px 14px; }} #head image {{ color: #f4f4f5; opacity: 1; }} \
        entry {{ background: transparent; border: none; padding: 10px 4px; font-size: {}px; min-height: 0; caret-color: #fafafa; }} entry placeholder {{ color: #c9c9d3; }} \
        #list {{ padding: 6px; }} list, row {{ background: transparent; }} .group {{ color: #a8a8b3; font-size: {}px; font-weight: 500; padding: 8px 10px 4px 10px; }} \
        row {{ border-radius: {}px; padding: 0 10px; min-height: {lh}px; }} row:selected {{ background: #27272a; }} row:selected label {{ color: #fafafa; }} .sub {{ color: #a8a8b3; font-size: {}px; }} \
        #foot {{ border-top: 1px solid #27272a; padding: 8px 14px; }} .hint {{ color: #a8a8b3; font-size: {}px; }} .kbd {{ background: #3f3f46; color: #e4e4e7; border-radius: 4px; padding: 0 5px; font-size: {}px; }}",
        size + 2, (size - 3).max(9), (radius - 8).max(4).min(8), (size - 3).max(9), (size - 3).max(9), (size - 4).max(8));
    // theme: scheme + accent come from niri settings (same file the control center reads)
    let st: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{}/.config/nirisettings/settings.json", home())).unwrap_or_default()).unwrap_or_default();
    let light = st["scheme"].as_str() == Some("light"); let acc = st["accent"].as_str().unwrap_or("#6750a4").to_string();
    let mixc = |a: &str, b: &str, t: f64| { let p = |h: &str| [1, 3, 5].map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64); let (x, y) = (p(a), p(b)); format!("#{:02x}{:02x}{:02x}", (x[0] + (y[0] - x[0]) * t) as u8, (x[1] + (y[1] - x[1]) * t) as u8, (x[2] + (y[2] - x[2]) * t) as u8) };
    let css = if light { css.replace("row:selected { background: #27272a; }", &format!("row:selected {{ background: {}; }}", mixc(&acc, "#ffffff", 0.82))).replace("#fafafa", "#1d1b20").replace("rgba(9,9,11,", &format!("rgba({},", st["surf"]["light"].as_str().unwrap_or("254,247,255"))).replace("#27272a", "rgba(0,0,0,.10)").replace("#a8a8b3", "#625b71").replace("#a1a1aa", "#49454f") }
        else { css.replace("row:selected { background: #27272a; }", &format!("row:selected {{ background: {}; }}", mixc(&acc, "#141218", 0.65))).replace("rgba(9,9,11,", &format!("rgba({},", st["surf"]["dark"].as_str().unwrap_or("9,9,11"))) };
    let grid = !dmenu && st["launcher_layout"].as_str() == Some("grid");
    let geti = |k: &str, d: i64| st[k].as_i64().unwrap_or(d); let getb = |k: &str| st[k].as_bool().unwrap_or(true);
    let (cols, grid_icon, grid_rows) = (geti("launcher_cols", 6).clamp(3, 10) as i32, geti("launcher_icon", 48).clamp(24, 96) as i32, geti("launcher_rows", 4).clamp(2, 8) as i32);
    let (names, descs, hints, list_icon) = (getb("launcher_names"), getb("launcher_desc"), getb("launcher_hints"), geti("launcher_list_icon", 0) as i32);
    let COLS = cols;
    let css = format!("{css} flowboxchild {{ border-radius: {}px; padding: 10px 4px; }} flowboxchild:selected {{ background: {}; }} .cell {{ font-size: {}px; }}", (radius - 6).max(6), if light { mixc(&acc, "#ffffff", 0.82) } else { mixc(&acc, "#141218", 0.65) }, (size - 1).max(9));
    let prov = gtk::CssProvider::new(); let _ = prov.load_from_data(css.as_bytes());
    gtk::StyleContext::add_provider_for_screen(&gdk::Screen::default().unwrap(), &prov, gtk::STYLE_PROVIDER_PRIORITY_USER);

    let mut entries: Vec<Entry> = vec![];
    if dmenu {
        let mut s = String::new(); let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut s);
        for l in s.lines().filter(|l| !l.trim().is_empty()) { entries.push(Entry { name: l.to_string(), sub: String::new(), key: l.to_lowercase(), icon: None, app: None }); }
    } else {
        for a in gio::AppInfo::all().into_iter().filter(|a| a.should_show()) {
            let name = a.display_name().to_string(); let sub = a.description().map(|d| d.to_string()).unwrap_or_default();
            entries.push(Entry { key: format!("{} {}", name, sub).to_lowercase(), name, sub, icon: a.icon(), app: Some(a) });
        }
        entries.sort_by_key(|e| e.name.to_lowercase());
    }
    let entries = Rc::new(entries);
    let mk = |ns: &str| { let w = gtk::Window::new(gtk::WindowType::Toplevel); w.init_layer_shell(); w.set_namespace(ns); w.set_layer(gtk_layer_shell::Layer::Overlay);
        if let Some(v) = gtk::prelude::WidgetExt::screen(&w).and_then(|s| s.rgba_visual()) { w.set_visual(Some(&v)); } w.set_app_paintable(true); w };
    let catcher = mk("launcher-catcher"); catcher.set_exclusive_zone(-1);
    for e in [gtk_layer_shell::Edge::Top, gtk_layer_shell::Edge::Bottom, gtk_layer_shell::Edge::Left, gtk_layer_shell::Edge::Right] { catcher.set_anchor(e, true); }
    catcher.add_events(gdk::EventMask::BUTTON_PRESS_MASK); catcher.show_all();
    glib::timeout_add_local_once(std::time::Duration::from_millis(600), { let c = catcher.clone(); move || { c.connect_button_press_event(|_, _| { gtk::main_quit(); glib::Propagation::Stop }); } });
    let win = mk("launcher"); win.set_keyboard_interactivity(true);
    if anchor != "center" { let e = if anchor == "bottom" { gtk_layer_shell::Edge::Bottom } else { gtk_layer_shell::Edge::Top }; win.set_anchor(e, true); win.set_layer_shell_margin(e, ymargin); }
    let entry = gtk::Entry::new(); entry.set_placeholder_text(Some(if dmenu { "Type to filter…" } else { "Search apps…" }));
    let list = gtk::ListBox::new(); let flow = gtk::FlowBox::new(); flow.set_homogeneous(true); flow.set_min_children_per_line(cols as u32); flow.set_max_children_per_line(cols as u32); flow.set_selection_mode(gtk::SelectionMode::Single); flow.set_activate_on_single_click(true);
    let vh = if grid { grid_rows * (grid_icon + size + 34) } else { lh * lines };
    let sw = gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).min_content_height(vh).max_content_height(vh).build(); if grid { sw.add(&flow) } else { sw.add(&list) }
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8); head.set_widget_name("head"); { let si = gtk::Image::from_icon_name(Some("system-search-symbolic"), gtk::IconSize::Button); si.set_pixel_size(20); head.pack_start(&si, false, false, 0); } head.pack_start(&entry, true, true, 0);
    let group = gtk::Label::new(Some(if dmenu { "Results" } else { "Applications" })); group.set_xalign(0.0); group.style_context().add_class("group");
    let lbox = gtk::Box::new(gtk::Orientation::Vertical, 0); lbox.set_widget_name("list"); lbox.pack_start(&group, false, false, 0); lbox.pack_start(&sw, true, true, 0);
    let foot = gtk::Box::new(gtk::Orientation::Horizontal, 6); foot.set_widget_name("foot");
    for (k, t) in [("↵", "Open"), ("↑↓", "Navigate"), ("esc", "Close")] { let kb = gtk::Label::new(Some(k)); kb.style_context().add_class("kbd"); let tx = gtk::Label::new(Some(t)); tx.style_context().add_class("hint"); foot.pack_start(&kb, false, false, 0); foot.pack_start(&tx, false, false, 8); }
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0); card.set_widget_name("card"); card.set_size_request(if grid { width.max(600).max(cols * (grid_icon + 44) + 40) } else { width.max(600) }, -1); card.pack_start(&head, false, false, 0); card.pack_start(&lbox, true, true, 0); if hints { card.pack_start(&foot, false, false, 0); } win.add(&card);
    let rows: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(vec![]));
    let code = Rc::new(RefCell::new(1));

    let fill = { let (list, flow, entries, rows) = (list.clone(), flow.clone(), entries.clone(), rows.clone()); move |q: &str| {
        for c in list.children() { list.remove(&c); } for c in flow.children() { flow.remove(&c); } rows.borrow_mut().clear();
        let q = q.to_lowercase(); let q = q.trim();
        let mut ranked: Vec<(u8, usize)> = entries.iter().enumerate().filter_map(|(i, e)| if q.is_empty() { Some((0, i)) } else { score(q, &e.key).map(|s| (s, i)) }).collect();
        if !q.is_empty() { ranked.sort_by_key(|r| r.0); }
        for (_, i) in ranked.into_iter().take(200) {
            let e = &entries[i];
            if grid { let v = gtk::Box::new(gtk::Orientation::Vertical, 6); if let Some(ic) = &e.icon { let img = gtk::Image::from_gicon(ic, gtk::IconSize::Dialog); img.set_pixel_size(grid_icon); v.pack_start(&img, false, false, 0); }
                if names { let l = gtk::Label::new(Some(&e.name)); l.style_context().add_class("cell"); l.set_ellipsize(gtk::pango::EllipsizeMode::End); l.set_max_width_chars(((grid_icon + 24) / 8).max(8)); l.set_justify(gtk::Justification::Center); v.pack_start(&l, false, false, 0); }
                v.set_tooltip_text(Some(&e.name)); flow.add(&v); rows.borrow_mut().push(i); continue; }
            let row = gtk::ListBoxRow::new(); let h = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            if icons { if let Some(ic) = &e.icon { let img = gtk::Image::from_gicon(ic, gtk::IconSize::LargeToolbar); img.set_pixel_size(if list_icon > 0 { list_icon } else { (lh - 10).max(16) }); h.pack_start(&img, false, false, 0); } }
            let l = gtk::Label::new(Some(&e.name)); l.set_xalign(0.0); h.pack_start(&l, false, false, 0);
            if descs && !e.sub.is_empty() { let s = gtk::Label::new(Some(&e.sub)); s.set_xalign(0.0); s.style_context().add_class("sub"); s.set_ellipsize(gtk::pango::EllipsizeMode::End); h.pack_start(&s, true, true, 0); }
            row.add(&h); list.add(&row); rows.borrow_mut().push(i);
        }
        list.show_all(); flow.show_all(); if let Some(r) = list.row_at_index(0) { list.select_row(Some(&r)); } if let Some(c) = flow.child_at_index(0) { flow.select_child(&c); }
    } };
    fill("");
    let launch = { let (entries, rows, code) = (entries.clone(), rows.clone(), code.clone()); move |idx: i32| {
        let Some(&i) = rows.borrow().get(idx as usize) else { return };
        if dmenu { println!("{}", entries[i].name); *code.borrow_mut() = 0; gtk::main_quit(); return; }
        if let Some(a) = &entries[i].app { let ctx = gdk::Display::default().and_then(|d| d.app_launch_context()); let _ = a.launch(&[], ctx.as_ref().map(|c| c.upcast_ref::<gio::AppLaunchContext>())); }
        glib::timeout_add_local_once(std::time::Duration::from_millis(200), gtk::main_quit);
    } };
    { let fill = fill.clone(); entry.connect_changed(move |e| fill(e.text().as_str())); }
    { let launch = launch.clone(); list.connect_row_activated(move |_, r| launch(r.index())); }
    { let launch = launch.clone(); flow.connect_child_activated(move |_, c| launch(c.index())); }
    { let (list, flow, launch, entry2) = (list.clone(), flow.clone(), launch.clone(), entry.clone()); win.connect_key_press_event(move |_, ev| {
        use gdk::keys::constants as k; let key = ev.keyval(); let cur = if grid { flow.selected_children().first().map(|c| c.index()).unwrap_or(-1) } else { list.selected_row().map(|r| r.index()).unwrap_or(-1) };
        if key == k::Escape { gtk::main_quit(); return glib::Propagation::Stop; }
        if grid && [k::Down, k::Up, k::Left, k::Right].contains(&key) {
            let d = if key == k::Down { COLS } else if key == k::Up { -COLS } else if key == k::Right { 1 } else { -1 };
            if let Some(n) = flow.child_at_index(cur + d) { flow.select_child(&n); n.grab_focus(); entry2.grab_focus_without_selecting(); } return glib::Propagation::Stop; }
        if key == k::Down || key == k::Up { if let Some(n) = list.row_at_index(cur + if key == k::Down { 1 } else { -1 }) { list.select_row(Some(&n)); } entry2.grab_focus_without_selecting(); return glib::Propagation::Stop; }
        if (key == k::Return || key == k::KP_Enter) && cur >= 0 { launch(cur); return glib::Propagation::Stop; }
        glib::Propagation::Proceed
    }); }
    win.show_all(); entry.grab_focus(); gtk::main();
    std::process::exit(*code.borrow());
}
