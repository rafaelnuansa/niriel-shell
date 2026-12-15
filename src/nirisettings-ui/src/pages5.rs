//! Date & time + language, icons & cursor, lock screen & idle.
use crate::util::*;
use adw::prelude::*;
use gtk::prelude::*;
use gtk4 as gtk;
use libadwaita as adw;

fn gset(schema: &str, key: &str, v: &str) { run(&["gsettings", "set", schema, key, v]); }
fn gget(key: &str) -> String { run(&["gsettings", "get", "org.gnome.desktop.interface", key]).trim_matches('\'').to_string() }
fn changed() { toast("Saved"); }

// ---------- Date, time & language ----------
pub fn datetime_page() -> gtk::Widget {
    let cur_tz = run(&["timedatectl", "show", "-p", "Timezone", "--value"]);
    let tz = adw::EntryRow::builder().title("Time zone, e.g. Asia/Jakarta").text(&cur_tz).show_apply_button(true).build();
    tz.connect_apply(|e| { let v = e.text().to_string(); let ok = run(&["timedatectl", "list-timezones"]).lines().any(|l| l == v);
        if !ok { toast("Unknown time zone. Format: Region/City"); return; } toast(if run_ok(&["timedatectl", "set-timezone", &v]) { "Time zone changed" } else { "Not allowed: authentication was cancelled" }); });
    let ntp = switch_row("Set the time automatically", Some("Keep the clock in sync over the internet"), run(&["timedatectl", "show", "-p", "NTP", "--value"]) == "yes", |on| { if !run_ok(&["timedatectl", "set-ntp", if on { "true" } else { "false" }]) { toast("Not allowed: authentication was cancelled"); } });
    let now = run(&["date", "+%A, %d %B %Y · %H:%M"]);
    let clock_note = ar("Bar clock format", Some("Dates and 24-hour time are in Modules → Widget options")); 
    // language: generated locales; a few common ones can be generated on demand
    let cur = run(&["sh", "-c", "localectl status | sed -n 's/.*LANG=\\([^ ]*\\).*/\\1/p' | head -1"]);
    let have: Vec<String> = run(&["locale", "-a"]).lines().filter(|l| l.contains("utf8") && !l.starts_with("C")).map(String::from).collect();
    let labels: Vec<&str> = have.iter().map(|s| s.as_str()).collect();
    let lang = combo_row("Language", Some("Applies after you log in again"), &labels, have.iter().position(|l| *l == cur.replace("UTF-8", "utf8")).unwrap_or(0) as u32, {
        let have = have.clone(); move |i| { let l = have[i as usize].replace("utf8", "UTF-8"); toast(if run_ok(&["localectl", "set-locale", &format!("LANG={l}")]) { "Language set · log in again to use it" } else { "Not allowed: authentication was cancelled" }); } });
    let add = |title: &'static str, loc: &'static str| w(&action_row(title, Some(&format!("{loc} UTF-8 · needs administrator rights")), "Add", move || {
        let cmd = format!("grep -q '^{loc}.UTF-8' /etc/locale.gen || sed -i 's/^#\\s*{loc}.UTF-8/{loc}.UTF-8/' /etc/locale.gen; locale-gen");
        toast("Generating, please wait…"); spawn(&["pkexec", "sh", "-c", &cmd]); }));
    let cal_get = |k: &str| json_file(&app_file())["calendar"][k].clone();
    let cal_set = |k: &'static str, v: serde_json::Value| { let mut o = json_file(&app_file()); if !o["calendar"].is_object() { o["calendar"] = serde_json::json!({}); } o["calendar"][k] = v; let _ = std::fs::write(app_file(), serde_json::to_string_pretty(&o).unwrap_or_default()); changed(); };
    let sizes = ["small", "medium", "large", "xl", "xxl"]; let csz = cal_get("size"); let csz = csz.as_str().unwrap_or("large").to_string();
    let c1 = crate::previews::style_picker("Calendar size", &["Small", "Medium", "Large", "Extra large", "Huge"], sizes.iter().position(|x| *x == csz).unwrap_or(2), crate::previews::cal_size, move |i| cal_set("size", serde_json::json!(sizes[i])));
    let styles = ["round", "square", "outline", "line", "card"]; let cst = cal_get("style"); let cst = cst.as_str().unwrap_or("round").to_string();
    let c0 = crate::previews::style_picker("Calendar style", &["Round", "Square", "Outline", "Underline", "Cards"], styles.iter().position(|x| *x == cst).unwrap_or(0), crate::previews::cal_style, move |i| cal_set("style", serde_json::json!(styles[i])));
    let ws0 = cal_get("week_start"); let c2 = combo_row("Week starts on", None, &["Monday", "Sunday"], if ws0.as_str() == Some("sun") { 1 } else { 0 }, move |i| cal_set("week_start", serde_json::json!(if i == 1 { "sun" } else { "mon" })));
    let c3 = switch_row("Show week numbers", None, cal_get("week_numbers").as_bool().unwrap_or(false), move |on| cal_set("week_numbers", serde_json::json!(on)));
    page(&[group("Date and time", Some(&now), &[&w(&tz), &w(&ntp), &w(&clock_note)]), group("Calendar", Some("Opens when you click the clock"), &[&c1, &c0, &w(&c2), &w(&c3)]), group("Language and region", None, &[&w(&lang)]),
        group("Add a language", Some("Generates the locale, then pick it above (reopen this page)"), &[&add("Indonesian", "id_ID"), &add("English (UK)", "en_GB"), &add("Japanese", "ja_JP"), &add("German", "de_DE"), &add("Arabic", "ar_SA")])])
}

// ---------- Icons & cursor ----------
fn themes(cursor: bool) -> Vec<String> {
    let h = home(); let mut v: Vec<String> = vec![];
    for d in ["/usr/share/icons".to_string(), format!("{h}/.local/share/icons"), format!("{h}/.icons")] { if let Ok(rd) = std::fs::read_dir(d) { for e in rd.flatten() { let p = e.path();
        let ok = if cursor { p.join("cursors").is_dir() } else { p.join("index.theme").exists() && !p.join("cursors").is_dir() || p.join("index.theme").exists() && p.join("16x16").exists() || p.join("scalable").exists() || p.join("symbolic").exists() };
        if ok { if let Some(n) = p.file_name().and_then(|n| n.to_str()) { if !["hicolor", "locolor", "default"].contains(&n) && !v.contains(&n.to_string()) { v.push(n.to_string()); } } } } } }
    v.sort_by_key(|s| s.to_lowercase()); v
}
pub fn icons_page() -> gtk::Widget {
    let (icons, curs) = (themes(false), themes(true));
    let (ci, cc) = (gget("icon-theme"), gget("cursor-theme"));
    let ic = { let l: Vec<&str> = icons.iter().map(|s| s.as_str()).collect(); let ic2 = icons.clone();
        combo_row("Icon theme", Some("Icons in apps, the launcher and file manager"), &l, icons.iter().position(|x| *x == ci).unwrap_or(0) as u32, move |i| { gset("org.gnome.desktop.interface", "icon-theme", &format!("'{}'", ic2[i as usize])); changed(); }) };
    let cu = { let l: Vec<&str> = curs.iter().map(|s| s.as_str()).collect(); let c2 = curs.clone();
        combo_row("Cursor theme", Some("Takes effect in apps you open afterwards"), &l, curs.iter().position(|x| *x == cc).unwrap_or(0) as u32, move |i| { let n = &c2[i as usize]; gset("org.gnome.desktop.interface", "cursor-theme", &format!("'{n}'")); line_set(&["cursor"], "xcursor-theme", Some(&format!("\"{n}\"")), true); changed(); }) };
    let sz = spin_row("Cursor size", None, 16.0, 64.0, 2.0, 0, gget("cursor-size").parse().unwrap_or(24.0), |v| { gset("org.gnome.desktop.interface", "cursor-size", &(v as i64).to_string()); line_set(&["cursor"], "xcursor-size", Some(&(v as i64).to_string()), true); changed(); });
    let tip = action_row("More icon themes", Some("Downloads MacTahoe (latest macOS), WhiteSur, Tela, Colloid and Fluent into your home folder (a few hundred MB). A notification tells you when it is done; reopen this page to see them"), "Install", || { toast("Installing in the background…"); spawn(&["niriel-icons", "all"]); });
    let styles = ["nerd", "material", "material-outlined", "material-sharp", "material-filled", "material-bold", "theme"]; let cur_style = json_file(&app_file())["bar_icons"].as_str().unwrap_or("nerd").to_string();
    let style = {
        let glyph = |i: usize| -> gtk::Widget { let b = gtk::Box::builder().spacing(14).halign(gtk::Align::Center).valign(gtk::Align::Center).height_request(76).build();
            for k in 0..3 { match i {
                0 => { let l = gtk::Label::new(Some(["\u{F05A9}", "\u{F057E}", "\u{F0079}"][k])); l.set_markup(&format!("<span font_family='Symbols Nerd Font, JetBrainsMono Nerd Font' size='20000'>{}</span>", ["\u{F05A9}", "\u{F057E}", "\u{F0079}"][k])); b.append(&l); }
                1..=5 => { let l = gtk::Label::new(None); let face = ["Material Symbols Rounded", "Material Symbols Outlined", "Material Symbols Sharp", "Material Symbols Rounded @FILL=1", "Material Symbols Rounded @wght=700"][i - 1];
                    l.set_markup(&format!("<span font_desc='{}' size='20000'>{}</span>", face, ["wifi", "volume_up", "battery_full"][k])); b.append(&l); }
                _ => { let im = gtk::Image::from_icon_name(["network-wireless-symbolic", "audio-volume-high-symbolic", "battery-symbolic"][k]); im.set_pixel_size(20); b.append(&im); } } }
            b.upcast() };
        crate::previews::style_picker_with("Bar and control center icons", &["Nerd Font glyphs", "Material rounded", "Material outlined", "Material sharp", "Material filled", "Material bold", "Current icon theme"], styles.iter().position(|x| *x == cur_style).unwrap_or(0), glyph, move |i| {
            json_set(&app_file(), "bar_icons", serde_json::json!(styles[i])); crate::pages3::restart_bar(); run(&["pkill", "-x", "rsnotify"]); spawn(&["rsnotify"]); changed(); }) };
    page(&[group("Style", Some("Material Symbols = Material 3 font. Current icon theme = the symbolic icons of the theme chosen below"), &[&style]), group("Icons", None, &[&w(&ic), &w(&tip)]), group("Cursor", None, &[&w(&cu), &w(&sz)])])
}

// ---------- Lock screen & idle ----------
pub fn wallpaper() -> String { re(r#"spawn-at-startup "swaybg" "-i" "([^"]+)""#).captures(&read()).map(|m| m[1].to_string()).unwrap_or_default() }
/// hyprlock follows the theme and mirrors the SDDM login: blurred wallpaper, date + big clock, avatar, name, pill password field.
/// settings shared by the lock screen (hyprlock) and the login screen (SDDM)
pub struct Lc { pub style: String, pub time: usize, pub date: usize, pub size: i64, pub avatar: String, pub field: String, pub blur: i64, pub dim: f64, pub font: String }
/// (key, strftime for hyprlock, Qt format for SDDM)
pub const TIMES: [(&str, &str, &str); 3] = [("24", "%H:%M", "hh:mm"), ("12", "%I:%M %p", "hh:mm AP"), ("24s", "%H:%M:%S", "hh:mm:ss")];
pub const DATES: [(&str, &str, &str); 5] = [("long", "%A, %-d %B", "dddd, d MMMM"), ("medium", "%a, %-d %b", "ddd, d MMM"), ("short", "%-d %b %Y", "d MMM yyyy"), ("numeric", "%d/%m/%Y", "dd/MM/yyyy"), ("none", "", "")];
pub fn lc() -> Lc {
    let s = json_file(&app_file()); let g = |k: &str, d: &str| s[k].as_str().unwrap_or(d).to_string(); let (t, d) = (g("lock_time", "24"), g("lock_date", "long"));
    Lc { style: g("lock_style", "centered"), time: TIMES.iter().position(|x| x.0 == t).unwrap_or(0), date: DATES.iter().position(|x| x.0 == d).unwrap_or(0), size: s["lock_clock_size"].as_i64().unwrap_or(120), avatar: g("lock_avatar", "circle"), field: g("lock_field", "pill"),
        blur: s["lock_blur"].as_i64().unwrap_or(3), dim: s["lock_dim"].as_f64().unwrap_or(if s["scheme"].as_str() == Some("light") { 0.9 } else { 0.65 }), font: g("lock_font", "SF Pro Display") }
}
/// hyprlock follows the theme and mirrors the SDDM login: layout style, clock and date format, avatar and field shape all come from lc().
pub fn lock_write() {
    let st = json_file(&app_file()); let light = st["scheme"].as_str() == Some("light"); let c = lc();
    let (bg, fg) = if light { ("fef7ff", "1d1b20") } else { ("141218", "e6e0e9") };
    let img = if st["lock_wallpaper"].as_bool().unwrap_or(true) && !wallpaper().is_empty() { format!("path = {}\n    ", wallpaper()) } else { String::new() };
    let (tf, df, sz) = (TIMES[c.time].1, DATES[c.date].1, c.size as f64); let tfont = if c.font == "SF Pro Display" { "SF Pro Display Semibold".to_string() } else { c.font.clone() };
    let label = |text: String, size: i64, alpha: &str, font: &str, x: i64, y: i64, h: &str, v: &str| format!("label {{\n    text = {text}\n    color = rgba({fg}{alpha})\n    font_size = {size}\n    font_family = {font}\n    position = {x}, {y}\n    halign = {h}\n    valign = {v}\n}}\n");
    let time_l = |x: i64, y: i64, h: &str, v: &str| label(format!("cmd[update:1000] date +\"{tf}\""), c.size, "ff", &tfont, x, y, h, v);
    let date_l = |x: i64, y: i64, h: &str, v: &str| if df.is_empty() { String::new() } else { label(format!("cmd[update:60000] date +\"{df}\""), 24, "d9", &c.font, x, y, h, v) };
    let avatar = |x: i64, y: i64, h: &str, v: &str| if c.avatar == "none" { String::new() } else { format!("image {{\n    path = {}/.face\n    size = 88\n    rounding = {}\n    border_size = 0\n    position = {x}, {y}\n    halign = {h}\n    valign = {v}\n}}\n", home(), if c.avatar == "rounded" { 22 } else { 44 }) };
    let name = |x: i64, y: i64, h: &str, v: &str| label("$USER".into(), 20, "ff", &c.font, x, y, h, v);
    let field = |x: i64, y: i64, h: &str, v: &str| format!("input-field {{\n    size = 240, 36\n    rounding = {}\n    outline_thickness = 1\n    outer_color = rgba({fg}24)\n    inner_color = rgba({fg}29)\n    font_color = rgba({fg}ff)\n    font_family = {}\n    check_color = rgba({fg}4d)\n    fail_color = rgba(ff8a80ff)\n    placeholder_text = Enter Password\n    fail_text = Incorrect password\n    dots_size = 0.25\n    dots_spacing = 0.3\n    fade_on_empty = false\n    position = {x}, {y}\n    halign = {h}\n    valign = {v}\n}}\n", match c.field.as_str() { "rounded" => 12, "square" => 3, _ => -1 }, c.font);
    let top = (70.0 + sz / 2.0) as i64; let dy = (top as f64 - 0.36 * sz - 26.0) as i64; // the date sits just above the digits
    let body = match c.style.as_str() {
        "left" => format!("{}{}{}{}{}", time_l(80, -top, "left", "top"), date_l(80, -dy, "left", "top"), avatar(80, 190, "left", "bottom"), name(80, 120, "left", "bottom"), field(80, 70, "left", "bottom")),
        "card" => format!("shape {{\n    size = 340, 256\n    color = rgba({bg}c8)\n    rounding = 26\n    border_size = 1\n    border_color = rgba({fg}24)\n    position = 0, -40\n    halign = center\n    valign = center\n}}\n{}{}{}{}{}", time_l(0, -top, "center", "top"), date_l(0, -dy, "center", "top"), avatar(0, 30, "center", "center"), name(0, -45, "center", "center"), field(0, -100, "center", "center")),
        "minimal" => format!("{}{}{}", time_l(0, 40, "center", "center"), date_l(0, 40 - (0.36 * sz) as i64 - 34, "center", "center"), field(0, 40 - (0.36 * sz) as i64 - 110, "center", "center")),
        _ => format!("{}{}{}{}{}", date_l(0, -dy, "center", "top"), time_l(0, -top, "center", "top"), avatar(0, -20, "center", "center"), name(0, -90, "center", "center"), field(0, -140, "center", "center")),
    };
    let t = format!("general {{ hide_cursor = true }}\nbackground {{\n    {img}color = rgba({bg}ff)\n    blur_passes = {}\n    blur_size = 8\n    brightness = {}\n}}\n{body}", c.blur, c.dim);
    let dir = format!("{}/.config/hypr", home()); let _ = std::fs::create_dir_all(&dir); write_file(&format!("{dir}/hyprlock.conf"), &t);
}
fn idle_get(k: &str, d: f64) -> f64 { json_file(&app_file())["idle"][k].as_f64().unwrap_or(d) }
fn idle_set(k: &'static str, v: f64) { let mut j = json_file(&app_file()); j["idle"][k] = serde_json::json!(v as i64); json_set(&app_file(), "idle", j["idle"].clone()); }
fn restart_idle() { run(&["pkill", "-x", "swayidle"]); spawn(&["niri-idle"]); }
// ---------- Login screen (SDDM) ----------
/// writes the login theme (QML + colours + wallpaper copy) into the cache and returns that folder
fn sddm_prepare() -> String {
    let (st, dir) = (json_file(&app_file()), format!("{}/.cache/niri-rust/sddm/niri-rust", home())); let _ = std::fs::create_dir_all(&dir);
    let light = st["scheme"].as_str() == Some("light"); let acc = st["accent"].as_str().unwrap_or("#6750a4").to_string(); let wp = wallpaper(); let has_bg = !wp.is_empty() && std::fs::copy(&wp, format!("{dir}/bg.jpg")).is_ok();
    let radius = ini_get(&format!("{}/.config/fuzzel/fuzzel.ini", home()), "border", "radius", "18");
    let (bg, fg) = if light { ("#fef7ff", "#1d1b20") } else { ("#141218", "#e6e0e9") };
    let _ = std::fs::write(format!("{dir}/Main.qml"), include_str!("../../../sddm/niri-rust/Main.qml")); let _ = std::fs::write(format!("{dir}/metadata.desktop"), include_str!("../../../sddm/niri-rust/metadata.desktop"));
    let _ = std::fs::write(format!("{dir}/theme.conf"), { let c = lc(); format!("[General]\nbg={bg}\nfg={fg}\naccent={acc}\nradius={radius}\nscrim={}\ncardAlpha=0.78\nbackground={}\nstyle={}\ntimeFmt={}\ndateFmt={}\nclockSize={}\navatar={}\nfield={}\nblur={:.2}\nfont={}\n", (1.0 - c.dim).clamp(0.0, 0.7) * 0.8, if has_bg { "bg.jpg" } else { "" }, c.style, TIMES[c.time].2, DATES[c.date].2, c.size, c.avatar, c.field, (c.blur as f64 / 8.0).min(1.0), c.font) });
    dir
}
fn sddm_install() {
    let dir = sddm_prepare();
    // runs as root through polkit: asks for the administrator password in the system dialog
    let cmd = format!("rm -rf /usr/share/sddm/themes/niri-rust && mkdir -p /usr/share/sddm/themes /etc/sddm.conf.d && cp -r '{dir}' /usr/share/sddm/themes/niri-rust && printf '[Theme]\\nCurrent=niri-rust\\n' > /etc/sddm.conf.d/zz-niri-rust.conf");
    spawn(&["pkexec", "sh", "-c", &cmd]); toast("Waiting for administrator approval…");
}
fn rgba(h: &str) -> (f64, f64, f64) { let c = gtk::gdk::RGBA::parse(h).unwrap_or(gtk::gdk::RGBA::BLACK); (c.red() as f64, c.green() as f64, c.blue() as f64) }
/// 16:9 rounded frame around a preview
fn row_of(c: &impl IsA<gtk::Widget>) -> gtk::Widget { adw::PreferencesRow::builder().child(c).activatable(false).selectable(false).build().upcast() }
fn frame(child: &impl IsA<gtk::Widget>) -> gtk::Widget {
    let f = gtk::Box::builder().halign(gtk::Align::Start).width_request(480).height_request(270).margin_top(10).margin_bottom(10).margin_start(12).overflow(gtk::Overflow::Hidden).css_classes(["card"]).build();
    child.set_hexpand(true); child.set_vexpand(true); f.append(child); row_of(&f)
}
thread_local! { static LOCK_MOCK: std::cell::RefCell<Vec<gtk::DrawingArea>> = std::cell::RefCell::new(vec![]); }
/// redraw the lock screen mock after a setting changed
fn lock_changed() { lock_write(); LOCK_MOCK.with(|m| for a in m.borrow().iter() { a.queue_draw(); }); changed(); }
/// mock of the lock screen, drawn from the same colours lock_write() hands to hyprlock
fn lock_preview() -> (gtk::Widget, gtk::Picture) {
    let st = json_file(&app_file()); let light = st["scheme"].as_str() == Some("light"); let acc = st["accent"].as_str().unwrap_or("#6750a4").to_string(); let accl = if light { acc.clone() } else { mix(&acc, "#ffffff", 0.6) };
    let bgc = if light { "#fef7ff" } else { "#141218" }; let wp = wallpaper();
    let pic = gtk::Picture::new(); pic.set_content_fit(gtk::ContentFit::Cover); if !wp.is_empty() { pic.set_paintable(thumb(&wp, 960).as_ref()); } pic.set_visible(st["lock_wallpaper"].as_bool().unwrap_or(true) && !wp.is_empty());
    let area = gtk::DrawingArea::new(); area.set_content_width(10); area.set_content_height(10);
    let fgc = if light { "#1d1b20" } else { "#e6e0e9" }; let _ = accl;
    area.set_draw_func(move |_, cr, w, h| {
        let (w, h) = (w as f64, h as f64); let (r, g, b) = rgba(bgc); let fgrgb = rgba(fgc); let c = lc(); let now = gtk::glib::DateTime::now_local().ok();
        cr.set_source_rgba(r, g, b, 1.0 - c.dim.clamp(0.0, 1.0) * 0.6); let _ = cr.paint();
        let f = |fmt: &str| if fmt.is_empty() { String::new() } else { now.as_ref().and_then(|d| d.format(fmt).ok()).map(|s| s.to_string()).unwrap_or_default() };
        crate::previews::lock_mock(cr, w, h, &c.style, &f(TIMES[c.time].1), &f(DATES[c.date].1), &c.avatar, &c.field, fgrgb, c.size as f64);
    });
    LOCK_MOCK.with(|m| m.borrow_mut().push(area.clone()));
    let ov = gtk::Overlay::new(); let base = gtk::Box::new(gtk::Orientation::Vertical, 0); base.set_hexpand(true); base.set_vexpand(true);
    let (r, g, b) = rgba(bgc); let css = gtk::CssProvider::new(); css.load_from_data(&format!(".lockbase {{ background: rgb({},{},{}); }}", (r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)); base.add_css_class("lockbase");
    gtk::style_context_add_provider_for_display(&gtk::gdk::Display::default().unwrap(), &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    ov.set_child(Some(&base)); ov.add_overlay(&pic); ov.add_overlay(&area); (frame(&ov), pic)
}
/// the real login greeter, run in SDDM's test mode and grabbed with grim (the screen is covered for a few seconds)
fn login_capture(pic: gtk::Picture, status: gtk::Label) {
    let dir = sddm_prepare(); let out = format!("{}/.cache/niri-rust/sddm-preview.png", home()); status.set_text("Capturing… the screen shows the login for a few seconds");
    let out2 = out.clone();
    crate::pages4::bg(move || {
        let name = serde_json::from_str::<serde_json::Value>(&run(&["niri", "msg", "--json", "focused-output"])).ok().and_then(|v| v["name"].as_str().map(String::from)).unwrap_or_default();
        let Ok(mut c) = std::process::Command::new("sddm-greeter-qt6").args(["--test-mode", "--theme", &dir]).env("QT_QPA_PLATFORM", "wayland").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() else { return false };
        std::thread::sleep(std::time::Duration::from_secs(4));
        let ok = std::process::Command::new("grim").args(if name.is_empty() { vec!["-t", "png", &out] } else { vec!["-o", &name, "-t", "png", &out] }).status().map(|s| s.success()).unwrap_or(false);
        let _ = c.kill(); let _ = c.wait(); ok
    }, move |ok| { if ok { pic.set_paintable(thumb(&out2, 960).as_ref()); pic.set_visible(true); status.set_text("Captured just now"); } else { status.set_text("Could not capture (needs sddm-greeter-qt6 and grim)"); } });
}
pub fn lock_page() -> gtk::Widget {
    let mins = |title: &'static str, sub: &'static str, key: &'static str, d: f64| w(&spin_row(title, Some(sub), 0.0, 120.0, 1.0, 0, idle_get(key, d), move |v| { idle_set(key, v); restart_idle(); changed(); }));
    let (lock_pv, lock_pic) = lock_preview(); let has_wp = !wallpaper().is_empty();
    let wall = switch_row("Show the wallpaper", Some("Off = plain theme colour"), json_file(&app_file())["lock_wallpaper"].as_bool().unwrap_or(true), move |on| { json_set(&app_file(), "lock_wallpaper", serde_json::json!(on)); lock_write(); lock_pic.set_visible(on && has_wp); changed(); });
    let login_pic = gtk::Picture::new(); login_pic.set_content_fit(gtk::ContentFit::Cover); let shot = format!("{}/.cache/niri-rust/sddm-preview.png", home()); let have = std::path::Path::new(&shot).exists(); if have { login_pic.set_paintable(thumb(&shot, 960).as_ref()); }
    let status = gtk::Label::builder().label(if have { "Last capture" } else { "No capture yet, press Capture" }).xalign(0.0).margin_start(12).margin_bottom(8).css_classes(["dim-label"]).build();
    let login_pv = frame(&login_pic); let (lp, st2) = (login_pic.clone(), status.clone());
    lock_write();
    let sv = |k: &'static str, v: serde_json::Value| { json_set(&app_file(), k, v); lock_changed(); };
    let c = lc(); let (sty, avs, fls) = (["centered", "left", "card", "minimal"], ["circle", "rounded", "none"], ["pill", "rounded", "square"]);
    let layout = crate::previews::style_picker("Layout", &["Centered", "Left", "Card", "Minimal"], sty.iter().position(|x| *x == c.style).unwrap_or(0), crate::previews::lock_layout, move |i| sv("lock_style", serde_json::json!(sty[i])));
    let now = gtk::glib::DateTime::now_local().ok(); let fmt = move |f: &str| now.as_ref().and_then(|d| d.format(f).ok()).map(|s| s.to_string()).unwrap_or_default();
    let tl: Vec<String> = TIMES.iter().map(|t| fmt(t.1)).collect(); let tls: Vec<&str> = tl.iter().map(|x| x.as_str()).collect();
    let dl: Vec<String> = DATES.iter().map(|d| if d.1.is_empty() { "No date".to_string() } else { fmt(d.1) }).collect(); let dls: Vec<&str> = dl.iter().map(|x| x.as_str()).collect();
    let (tl2, dl2) = (tl.clone(), dl.clone());
    let time = crate::previews::style_picker_with("Time format", &tls, c.time, move |i| { let l = gtk::Label::new(None); l.set_markup(&format!("<span size='20000' weight='600'>{}</span>", gtk::glib::markup_escape_text(&tl2[i]))); l.set_height_request(76); l.upcast() }, move |i| sv("lock_time", serde_json::json!(TIMES[i].0)));
    let date = crate::previews::style_picker_with("Date format", &dls, c.date, move |i| { let l = gtk::Label::new(None); l.set_markup(&format!("<span size='13000'>{}</span>", gtk::glib::markup_escape_text(&dl2[i]))); l.set_height_request(76); l.set_wrap(true); l.set_justify(gtk::Justification::Center); l.upcast() }, move |i| sv("lock_date", serde_json::json!(DATES[i].0)));
    let size = spin_row("Clock size", Some("Height of the digits"), 60.0, 200.0, 10.0, 0, c.size as f64, move |v| sv("lock_clock_size", serde_json::json!(v as i64)));
    let fb = gtk::FontDialogButton::new(Some(gtk::FontDialog::new())); fb.set_valign(gtk::Align::Center); fb.set_level(gtk::FontLevel::Family); fb.set_font_desc(&gtk::pango::FontDescription::from_string(&c.font));
    fb.connect_font_desc_notify(move |b| { if !ready() { return; } if let Some(f) = b.font_desc().and_then(|d| d.family().map(|f| f.to_string())) { sv("lock_font", serde_json::json!(f)); } });
    let font_row = ar("Font", Some("For the clock, date, name and password field")); font_row.add_suffix(&fb);
    let avatar = crate::previews::style_picker("Avatar", &["Circle", "Rounded", "None"], avs.iter().position(|x| *x == c.avatar).unwrap_or(0), crate::previews::lock_avatar, move |i| sv("lock_avatar", serde_json::json!(avs[i])));
    let fieldp = crate::previews::style_picker("Password field", &["Pill", "Rounded", "Square"], fls.iter().position(|x| *x == c.field).unwrap_or(0), crate::previews::lock_field, move |i| sv("lock_field", serde_json::json!(fls[i])));
    let blur = scale_row("Background blur", Some("0 = sharp wallpaper"), 0.0, 8.0, 1.0, c.blur as f64, move |v| sv("lock_blur", serde_json::json!(v as i64)));
    let dim = scale_row("Background brightness", None, 30.0, 100.0, 5.0, (c.dim * 100.0).round(), move |v| sv("lock_dim", serde_json::json!(v / 100.0)));
    page(&[group("When idle", Some("Minutes of no activity, 0 = never"), &[&mins("Lock the screen", "Ask for your password", "lock", 5.0), &mins("Turn the screen off", "Saves battery, wakes on any key", "screen_off", 10.0), &mins("Suspend", "Sleep the whole computer", "suspend", 0.0)]),
        group("Lock screen", Some("Colours follow the theme and accent"), &[&lock_pv, &w(&wall), &w(&action_row("Lock now", Some("See how it looks"), "Lock", || spawn(&["hyprlock"])))]),
        group("Style", Some("Applies to the lock screen right away, and to the login screen after you press Install below"), &[&layout]),
        group("Clock and date", None, &[&time, &date, &w(&size), &w(&font_row)]),
        group("Details", None, &[&avatar, &fieldp, &w(&blur), &w(&dim)]),
        group("Login screen", Some("SDDM, the screen you see after boot. Uses your scheme, accent and wallpaper."), &[
            &login_pv, &row_of(&status), &w(&action_row("Capture the login screen", Some("Runs the real login screen for a few seconds and takes a screenshot"), "Capture", move || login_capture(lp.clone(), st2.clone()))),
            &w(&action_row("Install or update the login theme", Some("Asks for your administrator password"), "Install", sddm_install)),
            &w(&action_row("Go back to the previous login theme", None, "Restore", || { spawn(&["pkexec", "rm", "-f", "/etc/sddm.conf.d/zz-niri-rust.conf"]); toast("Waiting for administrator approval…"); }))]),
        group("Idle service", None, &[&w(&action_row("Restart idle service", Some("If locking or sleeping does not trigger"), "Restart", || { restart_idle(); toast("Idle service restarted"); }))])])
}
