//! Overview (dashboard) and Niriel's own interface settings.
use crate::util::*;
use gtk4 as gtk;
use gtk::prelude::*;
use libadwaita as adw;
use adw::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

// ---------- interface settings (settings.json "ui") ----------
fn ui() -> serde_json::Value { json_file(&app_file())["ui"].clone() }
fn ui_set(k: &str, v: serde_json::Value) { let mut u = ui(); if !u.is_object() { u = serde_json::json!({}); } u[k] = v; json_set(&app_file(), "ui", u); crate::apply_scheme(is_light()); }
pub fn start_page() -> String { let u = json_file(&app_file()); if u["ui"]["start"].as_str() == Some("last") { u["last_page"].as_str().unwrap_or("overview").to_string() } else { "overview".into() } }
/// extra CSS for this app's own look, appended to the palette by apply_scheme()
pub fn ui_css() -> String {
    let u = ui(); let mut c = String::new(); let ts = u["text_size"].as_f64().unwrap_or(11.0);
    if ts != 11.0 { c += &format!("window {{ font-size: {ts}pt; }}\n"); }
    if u["compact"].as_bool().unwrap_or(false) { c += "list.boxed-list > row > box.header { min-height: 34px; } list.boxed-list > row { min-height: 0; }\n"; }
    if !u["color_icons"].as_bool().unwrap_or(true) { c += ".sidebar-list .tile-icon { background: #8e8e93; }\n"; }
    let r = u["radius"].as_f64().unwrap_or(10.0); c += &format!(".boxed-list, list.boxed-list {{ border-radius: {r}px; }} .card {{ border-radius: {}px; }} .ov-card {{ border-radius: {}px; }}\n", r + 4.0, r + 8.0);
    c
}
pub fn niriel_page() -> gtk::Widget {
    let u = ui(); let b = |k: &str, d: bool| u[k].as_bool().unwrap_or(d);
    page(&[
        group("Startup", Some("Changes here are saved as you make them"), &[&w(&combo_row("Open on", Some("The page this app shows first"), &["Overview", "The last page I used"], (u["start"].as_str() == Some("last")) as u32, |i| ui_set("start", serde_json::json!(if i == 1 { "last" } else { "overview" }))))]),
        group("Text", None, &[&w(&spin_row("Text size", Some("In points, 11 follows the system"), 9.0, 18.0, 1.0, 0, u["text_size"].as_f64().unwrap_or(11.0), |v| ui_set("text_size", serde_json::json!(v))))]),
        group("Look", None, &[
            &w(&switch_row("Compact rows", Some("Less padding, more settings on screen"), b("compact", false), |on| ui_set("compact", serde_json::json!(on)))),
            &w(&switch_row("Coloured sidebar icons", Some("Off = every icon is grey"), b("color_icons", true), |on| ui_set("color_icons", serde_json::json!(on)))),
            &w(&spin_row("Corner roundness", Some("Of lists and cards, in pixels"), 0.0, 24.0, 1.0, 0, u["radius"].as_f64().unwrap_or(10.0), |v| ui_set("radius", serde_json::json!(v))))])])
}

// ---------- profile ----------
fn face() -> String { format!("{}/.face", home()) }
/// name shown in the greeting: the one set in Profile, else the login name capitalised
pub fn display_name() -> String {
    match json_file(&app_file())["profile_name"].as_str() { Some(n) if !n.is_empty() => n.to_string(),
        _ => { let u = std::env::var("USER").unwrap_or_default(); let mut c = u.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() } }
}
/// centre-crop to a square and store as ~/.face (also the lock screen picture)
fn save_face(src: &std::path::Path) -> bool {
    let Ok(pb) = gtk::gdk_pixbuf::Pixbuf::from_file(src) else { return false }; let pb = pb.apply_embedded_orientation().unwrap_or(pb);
    let s = pb.width().min(pb.height()); pb.new_subpixbuf((pb.width() - s) / 2, (pb.height() - s) / 2, s, s).scale_simple(256, 256, gtk::gdk_pixbuf::InterpType::Bilinear).map(|p| p.savev(face(), "png", &[]).is_ok()).unwrap_or(false)
}
/// tell AccountsService (login screen, GNOME/KDE, other apps) about the photo; "" removes it
fn sync_accounts(path: &str) { spawn(&["busctl", "--system", "call", "org.freedesktop.Accounts", &format!("/org/freedesktop/Accounts/User{}", run(&["id", "-u"])), "org.freedesktop.Accounts.User", "SetIconFile", "s", path]); }
/// ask for a picture, store it as the profile photo, then run `done`
fn choose_photo(done: impl Fn() + 'static) {
    let f = gtk::FileFilter::new(); f.add_mime_type("image/*"); let d = gtk::FileDialog::builder().title("Choose a profile photo").default_filter(&f).build();
    d.open(None::<&gtk::Window>, None::<&gtk::gio::Cancellable>, move |r| { if let Some(p) = r.ok().and_then(|f| f.path()) { if save_face(&p) { sync_accounts(&face()); done(); toast("Photo saved"); } else { toast("Could not read that image"); } } });
}
fn remove_photo() { let _ = std::fs::remove_file(face()); sync_accounts(""); toast("Photo removed"); }
pub fn profile_page() -> gtk::Widget {
    let av = adw::Avatar::new(112, Some(&display_name()), true); av.set_custom_image(thumb(&face(), 224).as_ref());
    let pick = gtk::Button::builder().label("Choose photo…").build(); let del = gtk::Button::builder().label("Remove").build();
    { let av = av.clone(); pick.connect_clicked(move |_| { let av = av.clone(); choose_photo(move || av.set_custom_image(thumb(&face(), 224).as_ref())); }); }
    { let av = av.clone(); del.connect_clicked(move |_| { remove_photo(); av.set_custom_image(gtk::gdk::Texture::NONE); }); }
    let btns = gtk::Box::builder().spacing(8).halign(gtk::Align::Center).build(); btns.append(&pick); btns.append(&del);
    let photo = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(14).margin_top(8).margin_bottom(8).build(); photo.append(&av); photo.append(&btns);
    let name = adw::EntryRow::builder().title("Display name").build(); name.set_text(&display_name());
    { let av = av.clone(); name.connect_changed(move |e| { let t = e.text().to_string(); av.set_text(Some(&t)); later("pname", 450, move || { json_set(&app_file(), "profile_name", serde_json::json!(t.trim())); toast("Saved"); }); }); }
    let sel = |t: &str, v: String| { let r = ar(t, None); let l = gtk::Label::builder().label(v).css_classes(["dim-label"]).selectable(true).build(); r.add_suffix(&l); w(&r) };
    page(&[group("Photo", Some("Also used on the lock screen and shared with the system (login screen, other apps)"), &[&photo.upcast()]), group("Name", Some("Shown in the greeting on Overview"), &[&w(&name)]),
        group("Account", None, &[&sel("Username", std::env::var("USER").unwrap_or_default()), &sel("Computer", rd("/etc/hostname").trim().to_string()), &sel("Home folder", home())])])
}

// ---------- overview ----------
struct Gauge { root: gtk::Widget, frac: Rc<Cell<f64>>, area: gtk::DrawingArea, pct: gtk::Label, detail: gtk::Label }
impl Gauge {
    fn set(&self, f: f64, pct: &str, detail: &str) { self.frac.set(f.clamp(0.0, 1.0)); self.pct.set_label(pct); self.detail.set_label(detail); self.area.queue_draw(); }
}
fn gauge(title: &str) -> Gauge {
    let frac = Rc::new(Cell::new(0.0)); let area = gtk::DrawingArea::builder().content_width(96).content_height(96).halign(gtk::Align::Center).build();
    let f = frac.clone();
    area.set_draw_func(move |a, cr, w, h| {
        let sc = a.style_context(); let fg = sc.color(); let ac = sc.lookup_color("accent_color").unwrap_or(fg);
        let (cx, cy, r) = (w as f64 / 2.0, h as f64 / 2.0, (w.min(h) as f64) / 2.0 - 7.0); cr.set_line_width(9.0); cr.set_line_cap(gtk::cairo::LineCap::Round);
        cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, 0.12); cr.arc(cx, cy, r, 0.0, std::f64::consts::TAU); let _ = cr.stroke();
        if f.get() > 0.003 { cr.set_source_rgba(ac.red() as f64, ac.green() as f64, ac.blue() as f64, 1.0); let s = -std::f64::consts::FRAC_PI_2; cr.arc(cx, cy, r, s, s + std::f64::consts::TAU * f.get()); let _ = cr.stroke(); }
    });
    let pct = gtk::Label::new(None); pct.add_css_class("gauge-pct");
    let ov = gtk::Overlay::new(); ov.set_child(Some(&area)); ov.add_overlay(&pct); pct.set_halign(gtk::Align::Center); pct.set_valign(gtk::Align::Center);
    let t = gtk::Label::builder().label(title).css_classes(["heading"]).margin_top(8).build(); let detail = gtk::Label::builder().css_classes(["dim-label", "caption"]).build();
    let card = gtk::Box::builder().orientation(gtk::Orientation::Vertical).hexpand(true).build(); card.add_css_class("ov-card"); card.append(&ov); card.append(&t); card.append(&detail);
    Gauge { root: card.upcast(), frac, area, pct, detail }
}
fn num(path: &str) -> f64 { rd(path).trim().parse().unwrap_or(0.0) }
fn cpu_times() -> (f64, f64) {
    let t = rd("/proc/stat"); let v: Vec<f64> = t.lines().next().unwrap_or("").split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
    (v.iter().sum(), v.get(3).copied().unwrap_or(0.0) + v.get(4).copied().unwrap_or(0.0))
}
fn meminfo(k: &str) -> f64 { rd("/proc/meminfo").lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok()).unwrap_or(0.0) * 1024.0 }
fn gib(b: f64) -> String { format!("{:.1} GB", b / 1073741824.0) }
fn uptime() -> String { let s = rd("/proc/uptime").split_whitespace().next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) as u64; if s >= 86400 { format!("{}d {}h", s / 86400, s % 86400 / 3600) } else { format!("{}h {}m", s / 3600, s % 3600 / 60) } }
fn battery() -> Option<(f64, bool)> {
    let d = std::fs::read_dir("/sys/class/power_supply").ok()?.flatten().map(|e| e.path()).find(|p| p.join("capacity").exists() && rd(&p.join("type").to_string_lossy()).trim() == "Battery")?;
    Some((num(&d.join("capacity").to_string_lossy()), rd(&d.join("status").to_string_lossy()).trim() == "Charging"))
}
fn stat_row(title: &str) -> (adw::ActionRow, gtk::Label) { let r = ar(title, None); let l = gtk::Label::builder().css_classes(["dim-label"]).selectable(true).build(); r.add_suffix(&l); (r, l) }

pub fn overview_page() -> gtk::Widget {
    let page_box = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(18).margin_top(12).margin_bottom(28).margin_start(24).margin_end(24).build();
    // hero: wallpaper (or an accent gradient) with a greeting
    let hero = gtk::Overlay::builder().height_request(190).overflow(gtk::Overflow::Hidden).build(); hero.add_css_class("ov-hero");
    let base = gtk::Box::new(gtk::Orientation::Vertical, 0); base.add_css_class("ov-hero-base"); hero.set_child(Some(&base));
    let wp = crate::pages5::wallpaper(); if !wp.is_empty() { let pic = gtk::Picture::new(); pic.set_paintable(thumb(&wp, 1100).as_ref()); pic.set_content_fit(gtk::ContentFit::Cover); hero.add_overlay(&pic); }
    let scrim = gtk::Box::new(gtk::Orientation::Vertical, 0); scrim.add_css_class("ov-scrim"); hero.add_overlay(&scrim);
    let row = gtk::Box::builder().spacing(18).margin_start(28).margin_end(28).valign(gtk::Align::Center).build();
    let face = face();
    let av = if std::path::Path::new(&face).exists() { gtk::Image::from_file(&face) } else { gtk::Image::from_icon_name("avatar-default-symbolic") }; av.set_pixel_size(72); av.set_valign(gtk::Align::Center); av.add_css_class("avatar"); av.set_overflow(gtk::Overflow::Hidden); av.set_tooltip_text(Some("Click to change your photo")); av.set_cursor_from_name(Some("pointer"));
    { let click = gtk::GestureClick::new(); let av2 = av.clone(); click.connect_released(move |_, _, _, _| { let av3 = av2.clone(); choose_photo(move || av3.set_from_file(Some(&self::face()))); }); av.add_controller(click); }
    let col = gtk::Box::builder().orientation(gtk::Orientation::Vertical).spacing(2).valign(gtk::Align::Center).build();
    let hour = gtk::glib::DateTime::now_local().map(|d| d.hour()).unwrap_or(12); let name = display_name();
    let greet = gtk::Label::builder().label(format!("{}, {name}", match hour { 5..=11 => "Good morning", 12..=16 => "Good afternoon", 17..=21 => "Good evening", _ => "Good night" })).xalign(0.0).build(); greet.add_css_class("ov-greet");
    let when = gtk::Label::builder().xalign(0.0).build(); when.add_css_class("ov-sub");
    let ver = run(&["niri", "--version"]); let sub = gtk::Label::builder().xalign(0.0).label(format!("Niriel on {}", ver.lines().next().unwrap_or("niri"))).build(); sub.add_css_class("ov-sub");
    col.append(&greet); col.append(&when); col.append(&sub); row.append(&av); row.append(&col); hero.add_overlay(&row);
    let wpb = gtk::Button::builder().label("Change wallpaper").halign(gtk::Align::End).valign(gtk::Align::End).margin_end(16).margin_bottom(16).build(); wpb.add_css_class("osd"); wpb.connect_clicked(|_| goto("wallpaper")); hero.add_overlay(&wpb);
    page_box.append(&hero);
    // gauges
    let (cpu, mem, disk, vol) = (gauge("CPU"), gauge("Memory"), gauge("Disk"), gauge("Volume")); let bat = battery().map(|_| gauge("Battery"));
    let gauges = gtk::Box::builder().spacing(14).homogeneous(true).build(); for g in [&cpu, &mem, &disk, &vol] { gauges.append(&g.root); } if let Some(b) = &bat { gauges.append(&b.root); }
    page_box.append(&gauges);
    // two columns: desktop facts, quick actions
    let (r_win, l_win) = stat_row("Open windows"); let (r_ws, l_ws) = stat_row("Workspaces"); let (r_mon, l_mon) = stat_row("Monitors"); let (r_up, l_up) = stat_row("Uptime");
    let (r_os, l_os) = stat_row("System"); l_os.set_label(&rd("/etc/os-release").lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("Linux").trim_matches('"').to_string());
    let (r_k, l_k) = stat_row("Kernel"); l_k.set_label(rd("/proc/sys/kernel/osrelease").trim());
    let theme = ar("Theme", Some(if is_light() { "Light" } else { "Dark" })); let chip = gtk::Box::builder().width_request(22).height_request(22).valign(gtk::Align::Center).build(); chip.add_css_class("swatch");
    let cp = gtk::CssProvider::new(); cp.load_from_data(&format!("box {{ background: {}; min-width: 22px; min-height: 22px; border-radius: 999px; }}", accent())); chip.style_context().add_provider(&cp, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION); theme.add_suffix(&chip);
    let cols = gtk::Box::builder().spacing(18).homogeneous(true).build();
    cols.append(&group("Desktop", None, &[&w(&r_win), &w(&r_ws), &w(&r_mon), &w(&theme), &w(&r_os), &w(&r_k), &w(&r_up)]));
    cols.append(&group("Quick actions", None, &[
        &w(&switch_row("Dark mode", Some("Turn off for light mode"), !is_light(), |on| { json_set(&app_file(), "scheme", serde_json::json!(if on { "dark" } else { "light" })); crate::pages1::apply_theme(); })),
        &w(&action_row("Lock the screen", None, "Lock", || spawn(&["hyprlock"]))),
        &w(&action_row("Restart the top bar", None, "Restart", crate::pages3::restart_bar)),
        &w(&action_row("Reload the niri config", Some("Checks it first, nothing happens if it is invalid"), "Reload", || { if run_ok(&["niri", "validate", "-c", &cfg()]) { toast("Config is valid, niri reloads it by itself"); } else { toast("The niri config has an error"); } }))]));
    page_box.append(&cols);
    // live numbers
    let prev = Rc::new(Cell::new(cpu_times())); let n = Rc::new(Cell::new(0u32));
    let tick = { let (greet_when, hero2) = (when.clone(), page_box.clone()); move || {
        let (t, i) = cpu_times(); let (pt, pi) = prev.replace((t, i)); let busy = if t > pt { 1.0 - (i - pi) / (t - pt) } else { 0.0 };
        cpu.set(busy, &format!("{:.0}%", busy * 100.0), &format!("load {}", rd("/proc/loadavg").split_whitespace().next().unwrap_or("0")));
        let (mt, ma) = (meminfo("MemTotal"), meminfo("MemAvailable")); mem.set(1.0 - ma / mt.max(1.0), &format!("{:.0}%", (1.0 - ma / mt.max(1.0)) * 100.0), &format!("{} of {}", gib(mt - ma), gib(mt)));
        if n.get() % 5 == 0 { let d = run(&["df", "-B1", "--output=used,size", "/"]); let v: Vec<f64> = d.lines().last().unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
            if v.len() == 2 { disk.set(v[0] / v[1], &format!("{:.0}%", v[0] / v[1] * 100.0), &format!("{} of {}", gib(v[0]), gib(v[1]))); } }
        let hv = run(&["pamixer", "--get-volume-human"]); let muted = hv == "muted"; let vv = if muted { run(&["pamixer", "--get-volume"]) } else { hv }.trim_end_matches('%').parse::<f64>().unwrap_or(0.0); vol.set(vv / 100.0, &format!("{vv:.0}%"), if muted { "muted" } else { "output" });
        if let (Some(g), Some((c, ch))) = (&bat, battery()) { g.set(c / 100.0, &format!("{c:.0}%"), if ch { "charging" } else { "on battery" }); }
        l_up.set_label(&uptime());
        if let Some(d) = gtk::glib::DateTime::now_local().ok().and_then(|d| d.format("%A, %-d %B  ·  %H:%M").ok()) { greet_when.set_label(&d); }
        if hero2.is_mapped() { let wins = niri_json(&["windows"]); l_win.set_label(&wins.as_array().map(|a| a.len()).unwrap_or(0).to_string());
            l_ws.set_label(&niri_json(&["workspaces"]).as_array().map(|a| a.len()).unwrap_or(0).to_string()); l_mon.set_label(&niri_json(&["outputs"]).as_object().map(|o| o.len()).unwrap_or(0).to_string()); }
        n.set(n.get() + 1); } };
    tick();
    let weak = page_box.downgrade(); gtk::glib::timeout_add_local(std::time::Duration::from_secs(3), move || { match weak.upgrade() { Some(b) => { if b.is_mapped() { tick(); } gtk::glib::ControlFlow::Continue } None => gtk::glib::ControlFlow::Break } });
    let c = adw::Clamp::builder().maximum_size(1400).tightening_threshold(1000).child(&page_box).build();
    gtk::ScrolledWindow::builder().child(&c).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build().upcast()
}
